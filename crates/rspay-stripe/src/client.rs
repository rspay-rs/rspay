//! Stripe REST API client.

use std::collections::BTreeMap;
use std::time::Duration;

use async_trait::async_trait;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use chrono::{NaiveDate, TimeZone, Utc};
use rspay_core::{
  Amount, BillChannel, BillRequest, BillResponse, BillType, ChannelError, ClosePaymentRequest,
  CreatePaymentRequest, CreatePaymentResponse, Error, HttpClient, HttpRequest, NotifyAck, NotifyEvent,
  NotifyRequest, PaymentChannel, PaymentPayload, PaymentQueryResponse, PaymentScene, QueryPaymentRequest,
  QueryRefundRequest, RefundQueryResponse, RefundRequest, RefundResponse, RefundState, Result, TradeState,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::config::StripeConfig;
use crate::form::{FormField, encode_fields, flatten_value, merge_extra};
use crate::models::{
  Balance, BalanceTransaction, CheckoutSession, Customer, Event, ListResponse, PaymentIntent, Payout, Price,
  Product, Refund, ReportRun, ReportType, SetupIntent, StripeErrorResponse, WebhookEndpoint,
};
use crate::webhook::{DEFAULT_TOLERANCE_SECONDS, verify_webhook_signature};

/// Maximum number of report-run polls when waiting for a bill file.
const REPORT_RUN_POLL_ATTEMPTS: u32 = 20;
/// Delay between report-run polls.
const REPORT_RUN_POLL_INTERVAL: Duration = Duration::from_millis(100);

/// Stripe REST API client.
#[derive(Clone)]
pub struct StripeClient {
  config: StripeConfig,
  http: HttpClient,
}

impl std::fmt::Debug for StripeClient {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("StripeClient")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl StripeClient {
  /// Create a client from configuration.
  pub fn new(config: StripeConfig) -> Result<Self> {
    let http = HttpClient::new(config.timeout)?;
    Ok(Self { config, http })
  }

  /// Access the client configuration.
  pub fn config(&self) -> &StripeConfig {
    &self.config
  }

  /// Create a client with an explicit [`HttpClient`] (e.g. a custom proxy).
  #[must_use]
  pub fn with_http_client(mut self, http: HttpClient) -> Self {
    self.http = http;
    self
  }

  // ------------------------------------------------------------------
  // Request plumbing
  // ------------------------------------------------------------------

  fn auth_header(&self) -> String {
    let credentials = format!("{}:", self.config.secret_key);
    format!("Basic {}", BASE64.encode(credentials.as_bytes()))
  }

  fn base_url(&self) -> &str {
    self.config.base_url.trim_end_matches('/')
  }

  /// Send a request with Stripe authentication, API version header and
  /// automatic retries for network errors, HTTP 429 and HTTP 5xx.
  pub(crate) async fn send(
    &self,
    method: reqwest::Method,
    path: &str,
    body: Option<String>,
    idempotency_key: Option<&str>,
  ) -> Result<(u16, Vec<u8>)> {
    let content_type = body.as_ref().map(|_| "application/x-www-form-urlencoded");
    self
      .send_raw(
        method,
        path,
        body.map(String::into_bytes),
        content_type,
        idempotency_key,
      )
      .await
  }

  /// Send a raw request body with an explicit content type.
  pub(crate) async fn send_raw(
    &self,
    method: reqwest::Method,
    path: &str,
    body: Option<Vec<u8>>,
    content_type: Option<&str>,
    idempotency_key: Option<&str>,
  ) -> Result<(u16, Vec<u8>)> {
    let url = if path.starts_with("http://") || path.starts_with("https://") {
      path.to_string()
    } else {
      format!("{}{}", self.base_url(), path)
    };
    let mut attempt = 0u32;
    loop {
      let mut request = HttpRequest {
        method: method.clone(),
        url: url.clone(),
        headers: vec![
          ("authorization".to_string(), self.auth_header()),
          ("accept".to_string(), "application/json".to_string()),
          ("stripe-version".to_string(), self.config.api_version.clone()),
          (
            "user-agent".to_string(),
            format!("rspay-stripe/{}", env!("CARGO_PKG_VERSION")),
          ),
        ],
        body: body.clone(),
      };
      if let Some(content_type) = content_type {
        request
          .headers
          .push(("content-type".to_string(), content_type.to_string()));
      }
      if let Some(key) = idempotency_key.filter(|key| !key.trim().is_empty()) {
        request
          .headers
          .push(("idempotency-key".to_string(), key.to_string()));
      }
      let result = self.http.send(request).await;
      let retryable = match &result {
        Ok(response) => response.status == 429 || (500..600).contains(&response.status),
        Err(Error::Http(_)) => true,
        Err(_) => false,
      };
      match result {
        Ok(response) => {
          if retryable && attempt < self.config.max_network_retries {
            let backoff = Duration::from_millis(500u64.saturating_mul(1u64 << attempt.min(4)))
              .min(Duration::from_secs(8));
            tracing::warn!(
              "stripe request {method} {path} returned HTTP {}; retrying in {:?} ({}/{})",
              response.status,
              backoff,
              attempt + 1,
              self.config.max_network_retries
            );
            tokio::time::sleep(backoff).await;
            attempt += 1;
            continue;
          }
          return Ok((response.status, response.body));
        }
        Err(err) => {
          if retryable && attempt < self.config.max_network_retries {
            let backoff = Duration::from_millis(500u64.saturating_mul(1u64 << attempt.min(4)))
              .min(Duration::from_secs(8));
            tracing::warn!(
              "stripe request {method} {path} failed: {err}; retrying in {:?} ({}/{})",
              backoff,
              attempt + 1,
              self.config.max_network_retries
            );
            tokio::time::sleep(backoff).await;
            attempt += 1;
            continue;
          }
          return Err(err);
        }
      }
    }
  }

  pub(crate) async fn post_form<T: DeserializeOwned>(
    &self,
    path: &str,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<T> {
    let fields = flatten_value(params)?;
    let body = encode_fields(&fields);
    let (status, response) = self
      .send(reqwest::Method::POST, path, Some(body), idempotency_key)
      .await?;
    parse_json(status, &response)
  }

  pub(crate) async fn get_query<T: DeserializeOwned>(
    &self,
    path: &str,
    query: &[(&str, String)],
  ) -> Result<T> {
    let url = with_query(path, query);
    let (status, response) = self.send(reqwest::Method::GET, &url, None, None).await?;
    parse_json(status, &response)
  }

  pub(crate) async fn delete_query<T: DeserializeOwned>(
    &self,
    path: &str,
    query: &[(&str, String)],
  ) -> Result<T> {
    let url = with_query(path, query);
    let (status, response) = self.send(reqwest::Method::DELETE, &url, None, None).await?;
    parse_json(status, &response)
  }

  // ------------------------------------------------------------------
  // PaymentIntents
  // ------------------------------------------------------------------

  /// `POST /v1/payment_intents` — create a PaymentIntent.
  pub async fn create_payment_intent(&self, params: &Value) -> Result<PaymentIntent> {
    self.create_payment_intent_with_key(params, None).await
  }

  /// `POST /v1/payment_intents` with an optional `Idempotency-Key` header.
  pub async fn create_payment_intent_with_key(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<PaymentIntent> {
    self
      .post_form("/v1/payment_intents", params, idempotency_key)
      .await
  }

  /// `GET /v1/payment_intents/{id}` — retrieve a PaymentIntent.
  pub async fn retrieve_payment_intent(&self, id: &str) -> Result<PaymentIntent> {
    require_non_empty(id, "payment_intent id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/payment_intents/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/payment_intents/{id}/confirm` — confirm a PaymentIntent.
  pub async fn confirm_payment_intent(&self, id: &str, params: &Value) -> Result<PaymentIntent> {
    require_non_empty(id, "payment_intent id")?;
    self
      .post_form(
        &format!("/v1/payment_intents/{}/confirm", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `POST /v1/payment_intents/{id}/capture` — capture a PaymentIntent created
  /// with `capture_method=manual`.
  pub async fn capture_payment_intent(&self, id: &str, params: &Value) -> Result<PaymentIntent> {
    require_non_empty(id, "payment_intent id")?;
    self
      .post_form(
        &format!("/v1/payment_intents/{}/capture", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `POST /v1/payment_intents/{id}/cancel` — cancel a PaymentIntent.
  pub async fn cancel_payment_intent(&self, id: &str, params: &Value) -> Result<PaymentIntent> {
    require_non_empty(id, "payment_intent id")?;
    self
      .post_form(
        &format!("/v1/payment_intents/{}/cancel", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/payment_intents/search` — search PaymentIntents with Stripe's
  /// search query syntax (e.g. `metadata['out_trade_no']:'ORDER_1'`).
  pub async fn search_payment_intents(
    &self,
    query: &str,
    limit: Option<i64>,
  ) -> Result<ListResponse<PaymentIntent>> {
    require_non_empty(query, "query")?;
    let mut params = vec![("query", query.to_string())];
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/payment_intents/search", &params).await
  }

  /// `GET /v1/payment_intents` — list PaymentIntents.
  pub async fn list_payment_intents(
    &self,
    customer: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<PaymentIntent>> {
    let mut params = Vec::new();
    if let Some(customer) = customer {
      params.push(("customer", customer.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/payment_intents", &params).await
  }

  // ------------------------------------------------------------------
  // Refunds
  // ------------------------------------------------------------------

  /// `POST /v1/refunds` — create a refund.
  ///
  /// Required fields: `payment_intent` (or `charge`) and `amount` (optional
  /// for full refunds). Pass `idempotency_key` to make retries safe.
  pub async fn create_refund(&self, params: &Value, idempotency_key: Option<&str>) -> Result<Refund> {
    self.post_form("/v1/refunds", params, idempotency_key).await
  }

  /// `GET /v1/refunds/{id}` — retrieve a refund.
  pub async fn retrieve_refund(&self, id: &str) -> Result<Refund> {
    require_non_empty(id, "refund id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/refunds/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/refunds` — list refunds (optionally filtered by PaymentIntent or
  /// charge).
  pub async fn list_refunds(
    &self,
    payment_intent: Option<&str>,
    charge: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<Refund>> {
    let mut params = Vec::new();
    if let Some(payment_intent) = payment_intent {
      params.push(("payment_intent", payment_intent.to_string()));
    }
    if let Some(charge) = charge {
      params.push(("charge", charge.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/refunds", &params).await
  }

  /// `POST /v1/refunds/{id}/cancel` — cancel a pending refund.
  pub async fn cancel_refund(&self, id: &str) -> Result<Refund> {
    require_non_empty(id, "refund id")?;
    let (status, response) = self
      .send(
        reqwest::Method::POST,
        &format!("/v1/refunds/{}/cancel", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  // ------------------------------------------------------------------
  // Checkout Sessions
  // ------------------------------------------------------------------

  /// `POST /v1/checkout/sessions` — create a Checkout Session.
  pub async fn create_checkout_session(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<CheckoutSession> {
    self
      .post_form("/v1/checkout/sessions", params, idempotency_key)
      .await
  }

  /// `GET /v1/checkout/sessions/{id}` — retrieve a Checkout Session.
  pub async fn retrieve_checkout_session(&self, id: &str) -> Result<CheckoutSession> {
    require_non_empty(id, "checkout session id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/checkout/sessions/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/checkout/sessions/{id}/expire` — expire an open Checkout
  /// Session.
  pub async fn expire_checkout_session(&self, id: &str) -> Result<CheckoutSession> {
    require_non_empty(id, "checkout session id")?;
    let (status, response) = self
      .send(
        reqwest::Method::POST,
        &format!("/v1/checkout/sessions/{}/expire", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/checkout/sessions` — list Checkout Sessions.
  pub async fn list_checkout_sessions(
    &self,
    payment_intent: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<CheckoutSession>> {
    let mut params = Vec::new();
    if let Some(payment_intent) = payment_intent {
      params.push(("payment_intent", payment_intent.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/checkout/sessions", &params).await
  }

  /// `GET /v1/checkout/sessions/{id}/line_items` — list a session's line
  /// items.
  pub async fn list_checkout_session_line_items(
    &self,
    session_id: &str,
    limit: Option<i64>,
  ) -> Result<ListResponse<Value>> {
    require_non_empty(session_id, "checkout session id")?;
    let mut params = Vec::new();
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self
      .get_query(
        &format!(
          "/v1/checkout/sessions/{}/line_items",
          urlencoding_encode(session_id)
        ),
        &params,
      )
      .await
  }

  // ------------------------------------------------------------------
  // SetupIntents
  // ------------------------------------------------------------------

  /// `POST /v1/setup_intents` — create a SetupIntent for saving a payment
  /// method.
  pub async fn create_setup_intent(&self, params: &Value) -> Result<SetupIntent> {
    self.post_form("/v1/setup_intents", params, None).await
  }

  /// `GET /v1/setup_intents/{id}` — retrieve a SetupIntent.
  pub async fn retrieve_setup_intent(&self, id: &str) -> Result<SetupIntent> {
    require_non_empty(id, "setup_intent id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/setup_intents/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/setup_intents/{id}/confirm` — confirm a SetupIntent.
  pub async fn confirm_setup_intent(&self, id: &str, params: &Value) -> Result<SetupIntent> {
    require_non_empty(id, "setup_intent id")?;
    self
      .post_form(
        &format!("/v1/setup_intents/{}/confirm", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `POST /v1/setup_intents/{id}/cancel` — cancel a SetupIntent.
  pub async fn cancel_setup_intent(&self, id: &str) -> Result<SetupIntent> {
    require_non_empty(id, "setup_intent id")?;
    let (status, response) = self
      .send(
        reqwest::Method::POST,
        &format!("/v1/setup_intents/{}/cancel", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  // ------------------------------------------------------------------
  // Customers
  // ------------------------------------------------------------------

  /// `POST /v1/customers` — create a customer.
  pub async fn create_customer(&self, params: &Value) -> Result<Customer> {
    self.post_form("/v1/customers", params, None).await
  }

  /// `GET /v1/customers/{id}` — retrieve a customer.
  pub async fn retrieve_customer(&self, id: &str) -> Result<Customer> {
    require_non_empty(id, "customer id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/customers/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/customers/{id}` — update a customer.
  pub async fn update_customer(&self, id: &str, params: &Value) -> Result<Customer> {
    require_non_empty(id, "customer id")?;
    self
      .post_form(&format!("/v1/customers/{}", urlencoding_encode(id)), params, None)
      .await
  }

  /// `DELETE /v1/customers/{id}` — delete a customer.
  pub async fn delete_customer(&self, id: &str) -> Result<Customer> {
    require_non_empty(id, "customer id")?;
    self
      .delete_query(&format!("/v1/customers/{}", urlencoding_encode(id)), &[])
      .await
  }

  /// `GET /v1/customers` — list customers.
  pub async fn list_customers(
    &self,
    email: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<Customer>> {
    let mut params = Vec::new();
    if let Some(email) = email {
      params.push(("email", email.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/customers", &params).await
  }

  // ------------------------------------------------------------------
  // Events and webhook endpoints
  // ------------------------------------------------------------------

  /// `GET /v1/events/{id}` — retrieve an event.
  pub async fn retrieve_event(&self, id: &str) -> Result<Event> {
    require_non_empty(id, "event id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/events/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/events` — list events, optionally filtered by `type`.
  pub async fn list_events(
    &self,
    event_type: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<Event>> {
    let mut params = Vec::new();
    if let Some(event_type) = event_type {
      params.push(("type", event_type.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/events", &params).await
  }

  /// `POST /v1/webhook_endpoints` — create a webhook endpoint. The response
  /// includes the endpoint's signing `secret`.
  pub async fn create_webhook_endpoint(&self, params: &Value) -> Result<WebhookEndpoint> {
    self.post_form("/v1/webhook_endpoints", params, None).await
  }

  /// `GET /v1/webhook_endpoints` — list webhook endpoints.
  pub async fn list_webhook_endpoints(&self, limit: Option<i64>) -> Result<ListResponse<WebhookEndpoint>> {
    let mut params = Vec::new();
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/webhook_endpoints", &params).await
  }

  /// `GET /v1/webhook_endpoints/{id}` — retrieve a webhook endpoint.
  pub async fn retrieve_webhook_endpoint(&self, id: &str) -> Result<WebhookEndpoint> {
    require_non_empty(id, "webhook endpoint id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/webhook_endpoints/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/webhook_endpoints/{id}` — update a webhook endpoint.
  pub async fn update_webhook_endpoint(&self, id: &str, params: &Value) -> Result<WebhookEndpoint> {
    require_non_empty(id, "webhook endpoint id")?;
    self
      .post_form(
        &format!("/v1/webhook_endpoints/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `DELETE /v1/webhook_endpoints/{id}` — delete a webhook endpoint.
  pub async fn delete_webhook_endpoint(&self, id: &str) -> Result<WebhookEndpoint> {
    require_non_empty(id, "webhook endpoint id")?;
    self
      .delete_query(&format!("/v1/webhook_endpoints/{}", urlencoding_encode(id)), &[])
      .await
  }

  // ------------------------------------------------------------------
  // Payouts and balance
  // ------------------------------------------------------------------

  /// `POST /v1/payouts` — create a payout to a connected bank account or card.
  pub async fn create_payout(&self, params: &Value, idempotency_key: Option<&str>) -> Result<Payout> {
    self.post_form("/v1/payouts", params, idempotency_key).await
  }

  /// `GET /v1/payouts/{id}` — retrieve a payout.
  pub async fn retrieve_payout(&self, id: &str) -> Result<Payout> {
    require_non_empty(id, "payout id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/payouts/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/payouts` — list payouts.
  pub async fn list_payouts(&self, status: Option<&str>, limit: Option<i64>) -> Result<ListResponse<Payout>> {
    let mut params = Vec::new();
    if let Some(status) = status {
      params.push(("status", status.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/payouts", &params).await
  }

  /// `POST /v1/payouts/{id}/cancel` — cancel a payout.
  pub async fn cancel_payout(&self, id: &str) -> Result<Payout> {
    require_non_empty(id, "payout id")?;
    let (status, response) = self
      .send(
        reqwest::Method::POST,
        &format!("/v1/payouts/{}/cancel", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/balance` — retrieve the account balance.
  pub async fn retrieve_balance(&self) -> Result<Balance> {
    let (status, response) = self.send(reqwest::Method::GET, "/v1/balance", None, None).await?;
    parse_json(status, &response)
  }

  /// `GET /v1/balance_transactions` — list balance transactions.
  pub async fn list_balance_transactions(
    &self,
    payout: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<BalanceTransaction>> {
    let mut params = Vec::new();
    if let Some(payout) = payout {
      params.push(("payout", payout.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/balance_transactions", &params).await
  }

  // ------------------------------------------------------------------
  // Products and prices
  // ------------------------------------------------------------------

  /// `POST /v1/products` — create a product.
  pub async fn create_product(&self, params: &Value) -> Result<Product> {
    self.post_form("/v1/products", params, None).await
  }

  /// `GET /v1/products/{id}` — retrieve a product.
  pub async fn retrieve_product(&self, id: &str) -> Result<Product> {
    require_non_empty(id, "product id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/products/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/products/{id}` — update a product.
  pub async fn update_product(&self, id: &str, params: &Value) -> Result<Product> {
    require_non_empty(id, "product id")?;
    self
      .post_form(&format!("/v1/products/{}", urlencoding_encode(id)), params, None)
      .await
  }

  /// `GET /v1/products` — list products.
  pub async fn list_products(
    &self,
    active: Option<bool>,
    limit: Option<i64>,
  ) -> Result<ListResponse<Product>> {
    let mut params = Vec::new();
    if let Some(active) = active {
      params.push(("active", active.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/products", &params).await
  }

  /// `POST /v1/prices` — create a price.
  pub async fn create_price(&self, params: &Value) -> Result<Price> {
    self.post_form("/v1/prices", params, None).await
  }

  /// `GET /v1/prices/{id}` — retrieve a price.
  pub async fn retrieve_price(&self, id: &str) -> Result<Price> {
    require_non_empty(id, "price id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/prices/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/prices` — list prices.
  pub async fn list_prices(&self, product: Option<&str>, limit: Option<i64>) -> Result<ListResponse<Price>> {
    let mut params = Vec::new();
    if let Some(product) = product {
      params.push(("product", product.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/prices", &params).await
  }

  // ------------------------------------------------------------------
  // Reporting (bills)
  // ------------------------------------------------------------------

  /// `POST /v1/reporting/report_runs` — create a report run.
  ///
  /// `params` must include `report_type` and `parameters[interval_start]` /
  /// `parameters[interval_end]` (unix seconds).
  pub async fn create_report_run(&self, params: &Value) -> Result<ReportRun> {
    self.post_form("/v1/reporting/report_runs", params, None).await
  }

  /// `GET /v1/reporting/report_runs/{id}` — retrieve a report run.
  pub async fn retrieve_report_run(&self, id: &str) -> Result<ReportRun> {
    require_non_empty(id, "report run id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/reporting/report_runs/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/reporting/report_runs` — list report runs.
  pub async fn list_report_runs(&self, limit: Option<i64>) -> Result<ListResponse<ReportRun>> {
    let mut params = Vec::new();
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/reporting/report_runs", &params).await
  }

  /// `GET /v1/reporting/report_types` — list available report types.
  pub async fn list_report_types(&self) -> Result<ListResponse<ReportType>> {
    self.get_query("/v1/reporting/report_types", &[]).await
  }

  /// Download a Stripe file's contents.
  ///
  /// `file` may be a file id (`file_...`), a `stripe-file:` / `stripe-report-run:`
  /// reference produced by [`BillChannel::apply_bill`], or a Stripe file URL
  /// (`https://files.stripe.com/v1/files/.../contents`). The request is
  /// authenticated with the secret key.
  pub async fn download_file(&self, file: &str) -> Result<Vec<u8>> {
    let url = self.resolve_file_url(file).await?;
    let (status, body) = self.send(reqwest::Method::GET, &url, None, None).await?;
    if !(200..300).contains(&status) {
      let text = String::from_utf8_lossy(&body).into_owned();
      return Err(Error::Channel(stripe_error(&text, status)));
    }
    Ok(body)
  }

  /// Resolve a file id / reference / URL into a downloadable URL, polling
  /// report runs until they finish.
  async fn resolve_file_url(&self, file: &str) -> Result<String> {
    let file = file.trim();
    if file.is_empty() {
      return Err(Error::invalid_param("file must not be empty"));
    }
    if let Some(run_id) = file.strip_prefix("stripe-report-run:") {
      let run = self.wait_for_report_run(run_id).await?;
      return self.file_url_from_run(&run);
    }
    if let Some(file_id) = file.strip_prefix("stripe-file:") {
      return Ok(self.files_contents_url(file_id));
    }
    if file.starts_with("http://") || file.starts_with("https://") {
      return Ok(file.to_string());
    }
    if file.starts_with("file_") {
      return Ok(self.files_contents_url(file));
    }
    // Treat any other identifier as a file id.
    Ok(self.files_contents_url(file))
  }

  fn files_contents_url(&self, file_id: &str) -> String {
    let base = self.config.files_base_url.trim_end_matches('/');
    format!("{base}/v1/files/{}/contents", urlencoding_encode(file_id))
  }

  fn file_url_from_run(&self, run: &ReportRun) -> Result<String> {
    let file = run
      .result
      .as_ref()
      .ok_or_else(|| Error::UnexpectedResponse("Stripe report run has no result file".to_string()))?;
    if let Some(url) = file.url.as_deref().filter(|url| !url.is_empty()) {
      // When the configured base URL is a mock server, keep downloads on that
      // host instead of the production files host.
      if self.config.base_url != crate::config::PROD_BASE_URL && url.starts_with("https://files.stripe.com") {
        return Ok(self.files_contents_url(&file.id));
      }
      return Ok(url.to_string());
    }
    Ok(self.files_contents_url(&file.id))
  }

  async fn wait_for_report_run(&self, run_id: &str) -> Result<ReportRun> {
    let mut last: Option<ReportRun> = None;
    for attempt in 0..REPORT_RUN_POLL_ATTEMPTS {
      let run = self.retrieve_report_run(run_id).await?;
      match run.status.as_str() {
        "succeeded" => return Ok(run),
        "failed" => {
          return Err(Error::Channel(ChannelError::new(
            "report_run_failed",
            run
              .error
              .clone()
              .unwrap_or_else(|| "Stripe report run failed".to_string()),
          )));
        }
        _ => {
          last = Some(run);
          if attempt + 1 < REPORT_RUN_POLL_ATTEMPTS {
            tokio::time::sleep(REPORT_RUN_POLL_INTERVAL).await;
          }
        }
      }
    }
    let id = last.map_or_else(|| run_id.to_string(), |run| run.id);
    Err(Error::UnexpectedResponse(format!(
      "Stripe report run {id} did not finish in time"
    )))
  }

  // ------------------------------------------------------------------
  // Webhooks
  // ------------------------------------------------------------------

  /// Verify a Stripe webhook request and return the decoded [`Event`].
  ///
  /// Uses [`StripeConfig::webhook_secret`] and the default 5-minute timestamp
  /// tolerance. Use [`Self::parse_webhook_with_tolerance`] to customize the
  /// tolerance.
  pub fn parse_webhook(&self, request: &NotifyRequest) -> Result<Event> {
    self.parse_webhook_with_tolerance(request, DEFAULT_TOLERANCE_SECONDS)
  }

  /// Verify a Stripe webhook request with an explicit timestamp tolerance
  /// (pass `0` to disable the freshness check).
  pub fn parse_webhook_with_tolerance(
    &self,
    request: &NotifyRequest,
    tolerance_seconds: i64,
  ) -> Result<Event> {
    let secret = self
      .config
      .webhook_secret
      .as_deref()
      .filter(|secret| !secret.trim().is_empty())
      .ok_or_else(|| Error::config("Stripe webhook_secret is required for webhook verification"))?;
    let header = request
      .header("Stripe-Signature")
      .ok_or_else(|| Error::signature("Stripe-Signature header is missing"))?;
    verify_webhook_signature(&request.body, header, secret, tolerance_seconds)?;
    let event: Event = serde_json::from_slice(&request.body)?;
    Ok(event)
  }
}

// ------------------------------------------------------------------
// PaymentChannel
// ------------------------------------------------------------------

#[async_trait]
impl PaymentChannel for StripeClient {
  fn name(&self) -> &'static str {
    "stripe"
  }

  async fn create_payment(&self, request: &CreatePaymentRequest) -> Result<CreatePaymentResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.subject.trim().is_empty() {
      return Err(Error::invalid_param("subject must not be empty"));
    }
    if request.amount.cents() <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }
    let currency = request_currency(request, &self.config.default_currency);
    let idempotency_key = format!("pay-{}", request.out_trade_no);

    match &request.scene {
      PaymentScene::Native | PaymentScene::Page | PaymentScene::H5 => {
        // Hosted Checkout Session; Native encodes the hosted URL as a QR code.
        let return_url = request
          .return_url
          .clone()
          .or_else(|| extra_string(request.extra.as_ref(), "success_url"))
          .ok_or_else(|| Error::invalid_param("return_url is required for Stripe Checkout sessions"))?;
        let mut fields: Vec<FormField> = vec![
          ("mode".to_string(), "payment".to_string()),
          ("client_reference_id".to_string(), request.out_trade_no.clone()),
          ("success_url".to_string(), return_url.clone()),
          (
            "cancel_url".to_string(),
            extra_string(request.extra.as_ref(), "cancel_url").unwrap_or_else(|| return_url.clone()),
          ),
          (
            "line_items[0][price_data][currency]".to_string(),
            currency.clone(),
          ),
          (
            "line_items[0][price_data][product_data][name]".to_string(),
            request.subject.clone(),
          ),
          (
            "line_items[0][price_data][unit_amount]".to_string(),
            request.amount.cents().to_string(),
          ),
          ("line_items[0][quantity]".to_string(), "1".to_string()),
          ("metadata[out_trade_no]".to_string(), request.out_trade_no.clone()),
        ];
        if let Some(body) = &request.body {
          fields.push((
            "line_items[0][price_data][product_data][description]".to_string(),
            body.clone(),
          ));
        }
        if let Some(attach) = &request.attach {
          fields.push(("metadata[attach]".to_string(), attach.clone()));
        }
        if let Some(notify_url) = request
          .notify_url
          .clone()
          .or_else(|| self.config.notify_url.clone())
        {
          fields.push(("metadata[notify_url]".to_string(), notify_url));
        }
        if let Some(minutes) = parse_timeout_minutes(request.timeout_express.as_deref()) {
          let expires_at = Utc::now().timestamp() + minutes * 60;
          fields.push(("expires_at".to_string(), expires_at.to_string()));
        }
        merge_extra(&mut fields, request.extra.as_ref(), false)?;
        let session: CheckoutSession = self
          .post_form(
            "/v1/checkout/sessions",
            &fields_to_value(&fields),
            Some(&idempotency_key),
          )
          .await?;
        let url = session.url.clone().filter(|url| !url.is_empty()).ok_or_else(|| {
          Error::UnexpectedResponse("Stripe Checkout Session response missing url".to_string())
        })?;
        let payload = match &request.scene {
          PaymentScene::Native => PaymentPayload::QrCode { code_url: url },
          _ => PaymentPayload::RedirectUrl { url },
        };
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload,
          raw: Some(serde_json::to_value(&session)?),
        })
      }
      PaymentScene::App | PaymentScene::Jsapi { .. } => {
        // PaymentIntent; the client confirms with the returned client_secret.
        let mut fields: Vec<FormField> = vec![
          ("amount".to_string(), request.amount.cents().to_string()),
          ("currency".to_string(), currency.clone()),
          ("description".to_string(), request.subject.clone()),
          ("metadata[out_trade_no]".to_string(), request.out_trade_no.clone()),
        ];
        if let Some(attach) = &request.attach {
          fields.push(("metadata[attach]".to_string(), attach.clone()));
        }
        if let PaymentScene::Jsapi { openid } = &request.scene {
          fields.push(("metadata[openid]".to_string(), openid.clone()));
        }
        if let Some(notify_url) = request
          .notify_url
          .clone()
          .or_else(|| self.config.notify_url.clone())
        {
          fields.push(("metadata[notify_url]".to_string(), notify_url));
        }
        if !has_field(&fields, "automatic_payment_methods[enabled]") {
          fields.push((
            "automatic_payment_methods[enabled]".to_string(),
            "true".to_string(),
          ));
        }
        merge_extra(&mut fields, request.extra.as_ref(), false)?;
        let intent: PaymentIntent = self
          .post_form(
            "/v1/payment_intents",
            &fields_to_value(&fields),
            Some(&idempotency_key),
          )
          .await?;
        let client_secret = intent
          .client_secret
          .clone()
          .filter(|secret| !secret.is_empty())
          .ok_or_else(|| {
            Error::UnexpectedResponse("Stripe PaymentIntent response missing client_secret".to_string())
          })?;
        let mut params = json!({
          "payment_intent_id": intent.id,
          "client_secret": client_secret,
          "amount": request.amount.cents(),
          "currency": currency,
        });
        if let Some(publishable_key) = self.config.publishable_key_value() {
          params["publishable_key"] = json!(publishable_key);
        }
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams { params },
          raw: Some(serde_json::to_value(&intent)?),
        })
      }
    }
  }

  async fn query_payment(&self, request: &QueryPaymentRequest) -> Result<PaymentQueryResponse> {
    let intent = if let Some(trade_no) = request.trade_no.as_deref().filter(|id| !id.trim().is_empty()) {
      self.retrieve_payment_intent(trade_no).await?
    } else if let Some(out_trade_no) = request.out_trade_no.as_deref().filter(|id| !id.trim().is_empty()) {
      self.find_payment_intent_by_order(out_trade_no).await?
    } else {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    };
    let state = map_payment_intent_state(&intent.status);
    let payer = intent.customer.clone();
    let paid_at = if intent.status == "succeeded" && intent.created > 0 {
      Utc
        .timestamp_opt(intent.created, 0)
        .single()
        .map(|time| time.to_rfc3339())
    } else {
      None
    };
    Ok(PaymentQueryResponse {
      out_trade_no: metadata_value(&intent.metadata, "out_trade_no").unwrap_or_else(|| intent.id.clone()),
      trade_no: Some(intent.id.clone()).filter(|id| !id.is_empty()),
      state,
      total_amount: Some(Amount::from_cents(intent.amount)),
      payer,
      paid_at,
      raw: Some(serde_json::to_value(&intent)?),
    })
  }

  async fn close_payment(&self, request: &ClosePaymentRequest) -> Result<()> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    let intent = if request.out_trade_no.starts_with("pi_") {
      self.retrieve_payment_intent(&request.out_trade_no).await?
    } else {
      self.find_payment_intent_by_order(&request.out_trade_no).await?
    };
    if intent.status == "canceled" {
      return Ok(());
    }
    self.cancel_payment_intent(&intent.id, &json!({})).await?;
    Ok(())
  }

  async fn refund(&self, request: &RefundRequest) -> Result<RefundResponse> {
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    if request.refund_amount.cents() <= 0 {
      return Err(Error::invalid_param("refund_amount must be positive"));
    }
    let mut fields: Vec<FormField> = Vec::new();
    if let Some(payment_intent) = extra_string(request.extra.as_ref(), "payment_intent") {
      fields.push(("payment_intent".to_string(), payment_intent));
    } else if let Some(charge) = extra_string(request.extra.as_ref(), "charge") {
      fields.push(("charge".to_string(), charge));
    } else {
      if request.out_trade_no.trim().is_empty() {
        return Err(Error::invalid_param("out_trade_no must not be empty"));
      }
      let intent = self.find_payment_intent_by_order(&request.out_trade_no).await?;
      fields.push(("payment_intent".to_string(), intent.id));
    }
    fields.push(("amount".to_string(), request.refund_amount.cents().to_string()));
    fields.push((
      "metadata[out_refund_no]".to_string(),
      request.out_refund_no.clone(),
    ));
    fields.push(("metadata[out_trade_no]".to_string(), request.out_trade_no.clone()));
    if let Some(reason) = request
      .reason
      .as_deref()
      .filter(|reason| !reason.trim().is_empty())
    {
      if matches!(reason, "duplicate" | "fraudulent" | "requested_by_customer") {
        fields.push(("reason".to_string(), reason.to_string()));
      } else {
        fields.push(("metadata[reason]".to_string(), reason.to_string()));
      }
    }
    merge_extra(&mut fields, request.extra.as_ref(), false)?;
    let refund: Refund = self
      .post_form(
        "/v1/refunds",
        &fields_to_value(&fields),
        Some(&format!("refund-{}", request.out_refund_no)),
      )
      .await?;
    Ok(refund_response(
      &request.out_trade_no,
      &request.out_refund_no,
      request.refund_amount,
      &refund,
    ))
  }

  async fn query_refund(&self, request: &QueryRefundRequest) -> Result<RefundQueryResponse> {
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    let refund = if request.out_refund_no.starts_with("re_") {
      self.retrieve_refund(&request.out_refund_no).await?
    } else {
      // Refund search is not available in Stripe; resolve the PaymentIntent
      // from the order and match the refund metadata.
      let intent = self.find_payment_intent_by_order(&request.out_trade_no).await?;
      let list = self.list_refunds(Some(&intent.id), None, Some(100)).await?;
      list
        .data
        .into_iter()
        .find(|refund| {
          metadata_value(&refund.metadata, "out_refund_no").as_deref() == Some(request.out_refund_no.as_str())
        })
        .ok_or_else(|| {
          Error::Channel(ChannelError::new(
            "resource_missing",
            format!(
              "no Stripe refund found for out_refund_no {}",
              request.out_refund_no
            ),
          ))
        })?
    };
    let state = map_refund_state(&refund.status);
    Ok(RefundQueryResponse {
      out_trade_no: metadata_value(&refund.metadata, "out_trade_no")
        .unwrap_or_else(|| request.out_trade_no.clone()),
      out_refund_no: metadata_value(&refund.metadata, "out_refund_no")
        .unwrap_or_else(|| request.out_refund_no.clone()),
      refund_id: Some(refund.id.clone()).filter(|id| !id.is_empty()),
      state,
      refund_amount: Some(Amount::from_cents(refund.amount)),
      raw: Some(serde_json::to_value(&refund)?),
    })
  }

  fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    let event = self.parse_webhook(request)?;
    let object = &event.data.object;
    let out_trade_no = extract_out_trade_no(object, &event);
    let trade_no = object
      .get("payment_intent")
      .and_then(Value::as_str)
      .filter(|id| !id.is_empty())
      .map(str::to_string)
      .or_else(|| object.get("id").and_then(Value::as_str).map(str::to_string));
    let state = map_event_state(&event.event_type, object);
    let amount_cents = object
      .get("amount_received")
      .and_then(Value::as_i64)
      .filter(|amount| *amount > 0)
      .or_else(|| {
        object
          .get("amount")
          .and_then(Value::as_i64)
          .filter(|amount| *amount > 0)
      })
      .or_else(|| {
        object
          .get("amount_total")
          .and_then(Value::as_i64)
          .filter(|amount| *amount > 0)
      })
      .or_else(|| {
        object
          .get("amount_paid")
          .and_then(Value::as_i64)
          .filter(|amount| *amount > 0)
      })
      .or_else(|| {
        object
          .get("amount_due")
          .and_then(Value::as_i64)
          .filter(|amount| *amount > 0)
      })
      .or_else(|| {
        object
          .get("total")
          .and_then(Value::as_i64)
          .filter(|amount| *amount > 0)
      })
      .or_else(|| object.get("amount_refunded").and_then(Value::as_i64));
    Ok(NotifyEvent {
      channel: "stripe".to_string(),
      event_type: event.event_type.clone(),
      out_trade_no,
      trade_no,
      state,
      total_amount: amount_cents.map(Amount::from_cents),
      notify_id: Some(event.id.clone()).filter(|id| !id.is_empty()),
      raw: serde_json::to_value(&event)?,
    })
  }

  fn notify_ack(&self) -> NotifyAck {
    NotifyAck::text(200, "OK")
  }

  fn notify_failure_ack(&self, reason: &str) -> NotifyAck {
    let _ = reason;
    NotifyAck::text(400, "FAIL")
  }
}

// ------------------------------------------------------------------
// BillChannel
// ------------------------------------------------------------------

#[async_trait]
impl BillChannel for StripeClient {
  fn name(&self) -> &'static str {
    "stripe"
  }

  async fn apply_bill(&self, request: &BillRequest) -> Result<BillResponse> {
    if request.bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    let date = NaiveDate::parse_from_str(request.bill_date.trim(), "%Y-%m-%d")
      .map_err(|_| Error::invalid_param("bill_date must be in YYYY-MM-DD format"))?;
    let start = date
      .and_hms_opt(0, 0, 0)
      .and_then(|time| Utc.from_local_datetime(&time).single())
      .ok_or_else(|| Error::invalid_param("invalid bill_date"))?;
    let interval_start = start.timestamp();
    let interval_end = interval_start + 86_400;
    let report_type = match &request.bill_type {
      BillType::Trade | BillType::FundFlow => "balance_change_from_activity.itemized.7",
      BillType::ProfitShare => "payouts.itemized.5",
      BillType::Other(custom) if !custom.trim().is_empty() => custom.trim(),
      BillType::Other(_) => {
        return Err(Error::invalid_param(
          "Stripe bill_type Other must contain a report type id",
        ));
      }
    };
    let mut params = vec![
      ("report_type".to_string(), report_type.to_string()),
      (
        "parameters[interval_start]".to_string(),
        interval_start.to_string(),
      ),
      ("parameters[interval_end]".to_string(), interval_end.to_string()),
    ];
    if let Some(currency) = request
      .account_type
      .as_deref()
      .map(str::trim)
      .filter(|value| value.len() == 3 && value.chars().all(|c| c.is_ascii_alphabetic()))
    {
      params.push(("parameters[currency]".to_string(), currency.to_ascii_lowercase()));
    }
    merge_extra(&mut params, request.extra.as_ref(), false)?;
    let run: ReportRun = self
      .post_form("/v1/reporting/report_runs", &fields_to_value(&params), None)
      .await?;
    // Poll briefly so synchronous mock / fast report runs return a direct URL.
    let run = if run.status == "succeeded" {
      run
    } else if run.status == "failed" {
      return Err(Error::Channel(ChannelError::new(
        "report_run_failed",
        run
          .error
          .clone()
          .unwrap_or_else(|| "Stripe report run failed".to_string()),
      )));
    } else {
      self.wait_for_report_run(&run.id).await?
    };
    let download_url = match self.file_url_from_run(&run) {
      Ok(url) => url,
      Err(_) => format!("stripe-report-run:{}", run.id),
    };
    Ok(BillResponse {
      download_url,
      hash_type: None,
      hash_value: None,
      raw: serde_json::to_value(&run).ok(),
    })
  }

  async fn download_bill(&self, download_url: &str) -> Result<Vec<u8>> {
    self.download_file(download_url).await
  }
}

// ------------------------------------------------------------------
// Helpers
// ------------------------------------------------------------------

impl StripeClient {
  async fn find_payment_intent_by_order(&self, out_trade_no: &str) -> Result<PaymentIntent> {
    let escaped = escape_search_value(out_trade_no);
    let query = format!("metadata['out_trade_no']:'{escaped}'");
    let list = self.search_payment_intents(&query, Some(1)).await?;
    list.data.into_iter().next().ok_or_else(|| {
      Error::Channel(ChannelError::new(
        "resource_missing",
        format!("no Stripe PaymentIntent found for out_trade_no {out_trade_no}"),
      ))
    })
  }
}

/// Parse a Stripe response body, mapping non-2xx responses to
/// [`Error::Channel`].
pub(crate) fn parse_json<T: DeserializeOwned>(status: u16, body: &[u8]) -> Result<T> {
  let text = String::from_utf8_lossy(body).into_owned();
  if !(200..300).contains(&status) {
    return Err(Error::Channel(stripe_error(&text, status)));
  }
  if text.trim().is_empty() {
    return Err(Error::UnexpectedResponse(format!(
      "stripe returned HTTP {status} with an empty body"
    )));
  }
  serde_json::from_str(&text).map_err(|e| {
    Error::UnexpectedResponse(format!(
      "invalid Stripe response JSON (HTTP {status}): {e}: {}",
      truncate(&text, 512)
    ))
  })
}

fn fields_to_value(fields: &[FormField]) -> Value {
  let mut map = serde_json::Map::new();
  for (key, value) in fields {
    map.insert(key.clone(), Value::String(value.clone()));
  }
  Value::Object(map)
}

/// Check whether a bracketed field is already present.
fn has_field(fields: &[FormField], key: &str) -> bool {
  fields.iter().any(|(existing, _)| existing == key)
}

fn extra_string(extra: Option<&Value>, key: &str) -> Option<String> {
  extra
    .and_then(|value| value.get(key))
    .and_then(Value::as_str)
    .map(str::trim)
    .filter(|value| !value.is_empty())
    .map(str::to_string)
}

fn request_currency(request: &CreatePaymentRequest, default: &str) -> String {
  extra_string(request.extra.as_ref(), "currency")
    .unwrap_or_else(|| default.to_string())
    .to_ascii_lowercase()
}

fn parse_timeout_minutes(timeout: Option<&str>) -> Option<i64> {
  let timeout = timeout?.trim();
  if timeout.is_empty() {
    return None;
  }
  let (number, unit) = timeout.split_at(timeout.len().saturating_sub(1));
  let value = number.parse::<i64>().ok()?;
  match unit {
    "m" => Some(value),
    "h" => Some(value * 60),
    "d" => Some(value * 60 * 24),
    _ => None,
  }
}

fn metadata_value(metadata: &BTreeMap<String, String>, key: &str) -> Option<String> {
  metadata
    .get(key)
    .map(|value| value.trim())
    .filter(|value| !value.is_empty())
    .map(str::to_string)
}

fn extract_out_trade_no(object: &Value, event: &Event) -> String {
  if let Some(value) = object.get("client_reference_id").and_then(Value::as_str)
    && !value.is_empty()
  {
    return value.to_string();
  }
  if let Some(metadata) = object.get("metadata").and_then(Value::as_object) {
    for key in ["out_trade_no", "order_id", "reference_id"] {
      if let Some(value) = metadata.get(key).and_then(Value::as_str)
        && !value.is_empty()
      {
        return value.to_string();
      }
    }
  }
  if let Some(value) = object.get("invoice_id").and_then(Value::as_str)
    && !value.is_empty()
  {
    return value.to_string();
  }
  if let Some(value) = object.get("id").and_then(Value::as_str)
    && !value.is_empty()
  {
    return value.to_string();
  }
  event.id.clone()
}

fn map_payment_intent_state(status: &str) -> TradeState {
  match status {
    "succeeded" => TradeState::Paid,
    "canceled" => TradeState::Closed,
    "processing"
    | "requires_payment_method"
    | "requires_confirmation"
    | "requires_action"
    | "requires_capture" => TradeState::Pending,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn map_refund_state(status: &str) -> RefundState {
  match status {
    "succeeded" => RefundState::Success,
    "pending" | "requires_action" => RefundState::Processing,
    "failed" | "canceled" => RefundState::Failed,
    other => RefundState::Unknown(other.to_string()),
  }
}

fn map_event_state(event_type: &str, object: &Value) -> TradeState {
  match event_type {
    "payment_intent.succeeded"
    | "charge.succeeded"
    | "checkout.session.completed"
    | "invoice.paid"
    | "invoice.payment_succeeded" => {
      if event_type == "checkout.session.completed" {
        let payment_status = object
          .get("payment_status")
          .and_then(Value::as_str)
          .unwrap_or("paid");
        if payment_status == "paid" || payment_status == "no_payment_required" {
          TradeState::Paid
        } else {
          TradeState::Pending
        }
      } else {
        TradeState::Paid
      }
    }
    "payment_intent.payment_failed"
    | "payment_intent.canceled"
    | "charge.failed"
    | "checkout.session.async_payment_failed"
    | "checkout.session.expired"
    | "invoice.payment_failed"
    | "invoice.voided"
    | "invoice.marked_uncollectible"
    | "customer.subscription.deleted" => TradeState::Closed,
    "charge.refunded" | "refund.created" | "refund.updated" => {
      let status = object
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("succeeded");
      if event_type == "refund.updated" && status != "succeeded" {
        TradeState::Unknown(format!("refund.{status}"))
      } else {
        TradeState::Refunded
      }
    }
    "payment_intent.processing"
    | "payment_intent.requires_action"
    | "payment_intent.requires_capture"
    | "payment_intent.created"
    | "checkout.session.async_payment_pending"
    | "invoice.created"
    | "invoice.finalized"
    | "invoice.updated"
    | "invoice.sent"
    | "invoice.payment_action_required"
    | "customer.subscription.created"
    | "customer.subscription.updated"
    | "customer.subscription.paused"
    | "customer.subscription.resumed" => TradeState::Pending,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn refund_response(
  out_trade_no: &str,
  out_refund_no: &str,
  requested_amount: Amount,
  refund: &Refund,
) -> RefundResponse {
  let state = map_refund_state(&refund.status);
  let refund_amount = if refund.amount > 0 {
    Amount::from_cents(refund.amount)
  } else {
    requested_amount
  };
  RefundResponse {
    out_trade_no: metadata_value(&refund.metadata, "out_trade_no")
      .unwrap_or_else(|| out_trade_no.to_string()),
    out_refund_no: metadata_value(&refund.metadata, "out_refund_no")
      .unwrap_or_else(|| out_refund_no.to_string()),
    refund_id: Some(refund.id.clone()).filter(|id| !id.is_empty()),
    state,
    refund_amount,
    raw: Some(serde_json::to_value(refund).unwrap_or(Value::Null)),
  }
}

pub(crate) fn stripe_error(text: &str, status: u16) -> ChannelError {
  if let Ok(parsed) = serde_json::from_str::<StripeErrorResponse>(text) {
    let detail = parsed.error;
    if !detail.message.is_empty() || detail.code.is_some() || !detail.error_type.is_empty() {
      let code = detail
        .code
        .clone()
        .filter(|code| !code.is_empty())
        .or_else(|| Some(detail.error_type.clone()).filter(|kind| !kind.is_empty()))
        .unwrap_or_else(|| status.to_string());
      let sub_code = detail.decline_code.clone().filter(|code| !code.is_empty());
      let sub_msg = detail.param.clone().filter(|param| !param.is_empty());
      return ChannelError::new(code, detail.message).with_sub(sub_code, sub_msg);
    }
  }
  ChannelError::new(status.to_string(), truncate(text, 256))
}

pub(crate) fn validate_required(params: &Value, fields: &[&str]) -> Result<()> {
  for field in fields {
    let present = params
      .get(*field)
      .is_some_and(|value| !value.is_null() && value.as_str() != Some(""));
    if !present {
      return Err(Error::invalid_param(format!(
        "missing required Stripe parameter `{field}`"
      )));
    }
  }
  Ok(())
}

pub(crate) fn require_non_empty(value: &str, name: &str) -> Result<()> {
  if value.trim().is_empty() {
    return Err(Error::invalid_param(format!("{name} must not be empty")));
  }
  Ok(())
}

fn escape_search_value(value: &str) -> String {
  value.replace('\\', "\\\\").replace('\'', "\\'")
}

pub(crate) fn with_query(path: &str, query: &[(&str, String)]) -> String {
  if query.is_empty() {
    return path.to_string();
  }
  let mut serializer = form_urlencoded::Serializer::new(String::new());
  for (key, value) in query {
    serializer.append_pair(key, value);
  }
  format!("{path}?{}", serializer.finish())
}

pub(crate) fn urlencoding_encode(value: &str) -> String {
  use std::fmt::Write as _;
  let mut out = String::with_capacity(value.len());
  for byte in value.bytes() {
    if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
      out.push(byte as char);
    } else {
      let _ = write!(out, "%{byte:02X}");
    }
  }
  out
}

fn truncate(s: &str, max: usize) -> String {
  if s.chars().count() <= max {
    s.to_string()
  } else {
    let prefix: String = s.chars().take(max).collect();
    format!("{prefix}...")
  }
}
