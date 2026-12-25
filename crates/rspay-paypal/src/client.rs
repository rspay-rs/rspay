//! PayPal REST API client.

use std::sync::{Arc, RwLock};

use async_trait::async_trait;
use chrono::Utc;
use rspay_core::{
  Amount, ChannelError, ClosePaymentRequest, CreatePaymentRequest, CreatePaymentResponse, Error, HttpClient,
  HttpRequest, HttpResponse, NotifyAck, NotifyEvent, NotifyRequest, PaymentChannel, PaymentPayload,
  PaymentQueryResponse, PaymentScene, QueryPaymentRequest, QueryRefundRequest, RefundQueryResponse,
  RefundRequest, RefundResponse, RefundState, Result, TradeState,
};
use serde_json::{Value, json};

use crate::config::PaypalConfig;
use crate::models::{
  AccessToken, AuthorizationDetail, BatchHeader, BatchPayout, CaptureDetail, Link, OrderDetail, Patch,
  PayoutBatchDetail, PayoutItemDetail, PaypalError, PurchaseUnit, RefundDetail, VerifyWebhookResponse,
  Webhook, WebhookEvent, WebhookEventType,
};

/// PayPal REST API client.
#[derive(Clone)]
pub struct PaypalClient {
  config: PaypalConfig,
  http: HttpClient,
  token: Arc<RwLock<Option<CachedToken>>>,
}

#[derive(Clone)]
struct CachedToken {
  access_token: String,
  expires_at: i64,
}

impl std::fmt::Debug for PaypalClient {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("PaypalClient")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl PaypalClient {
  /// Create a client from configuration and fetch the initial OAuth2 token.
  pub async fn new(config: PaypalConfig) -> Result<Self> {
    let http = HttpClient::new(config.timeout)?;
    let client = Self {
      config,
      http,
      token: Arc::new(RwLock::new(None)),
    };
    client.refresh_token().await?;
    if client.config.auto_refresh_token {
      client.spawn_auto_refresh();
    }
    Ok(client)
  }

  /// Create a client without fetching a token eagerly.
  pub fn new_lazy(config: PaypalConfig) -> Result<Self> {
    let http = HttpClient::new(config.timeout)?;
    Ok(Self {
      config,
      http,
      token: Arc::new(RwLock::new(None)),
    })
  }

  /// Access the client configuration.
  pub fn config(&self) -> &PaypalConfig {
    &self.config
  }

  // ------------------------------------------------------------------
  // OAuth2
  // ------------------------------------------------------------------

  /// Fetch a fresh access token via `POST /v1/oauth2/token` (client credentials).
  pub async fn refresh_token(&self) -> Result<AccessToken> {
    let basic = base64::Engine::encode(
      &base64::engine::general_purpose::STANDARD,
      format!("{}:{}", self.config.client_id, self.config.client_secret),
    );
    let request = HttpRequest::post(format!("{}/v1/oauth2/token", self.config.base_url))
      .header("authorization", format!("Basic {basic}"))
      .header("content-type", "application/x-www-form-urlencoded")
      .header("accept", "application/json")
      .body(b"grant_type=client_credentials".to_vec());
    let response = self.http.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "PayPal token endpoint returned HTTP {}: {}",
        response.status,
        truncate(&response.text(), 512)
      )));
    }
    let token: AccessToken = serde_json::from_str(&response.text())?;
    if token.access_token.is_empty() {
      return Err(Error::UnexpectedResponse(
        "PayPal token response missing access_token".to_string(),
      ));
    }
    let expires_at = Utc::now().timestamp() + token.expires_in.max(60);
    if let Ok(mut guard) = self.token.write() {
      *guard = Some(CachedToken {
        access_token: token.access_token.clone(),
        expires_at,
      });
    }
    Ok(token)
  }

  fn spawn_auto_refresh(&self) {
    let client = self.clone();
    let interval = std::time::Duration::from_secs(60 * 30);
    if tokio::runtime::Handle::try_current().is_err() {
      return;
    }
    tokio::spawn(async move {
      loop {
        tokio::time::sleep(interval).await;
        let should_refresh = client
          .token
          .read()
          .ok()
          .and_then(|guard| {
            guard
              .as_ref()
              .map(|token| token.expires_at - 120 < Utc::now().timestamp())
          })
          .unwrap_or(true);
        if should_refresh && let Err(err) = client.refresh_token().await {
          tracing::warn!("failed to refresh PayPal access token: {err}");
        }
      }
    });
  }

  async fn bearer_token(&self) -> Result<String> {
    if let Ok(guard) = self.token.read()
      && let Some(token) = guard.as_ref()
      && token.expires_at - 60 > Utc::now().timestamp()
    {
      return Ok(token.access_token.clone());
    }
    let token = self.refresh_token().await?;
    Ok(token.access_token)
  }

  // ------------------------------------------------------------------
  // Request plumbing
  // ------------------------------------------------------------------

  pub(crate) async fn send_raw(
    &self,
    method: reqwest::Method,
    path: &str,
    body: Option<Value>,
    extra_headers: &[(&str, &str)],
    expect: &[u16],
  ) -> Result<HttpResponse> {
    let token = self.bearer_token().await?;
    let mut headers = vec![
      ("authorization".to_string(), format!("Bearer {token}")),
      ("accept".to_string(), "application/json".to_string()),
      (
        "user-agent".to_string(),
        format!("rspay/{}", env!("CARGO_PKG_VERSION")),
      ),
    ];
    for (name, value) in extra_headers {
      headers.push(((*name).to_string(), (*value).to_string()));
    }
    let mut request = HttpRequest {
      method,
      url: format!("{}{path}", self.config.base_url),
      headers,
      body: None,
    };
    if let Some(body) = &body {
      request
        .headers
        .push(("content-type".to_string(), "application/json".to_string()));
      request.body = Some(serde_json::to_vec(body)?);
    }
    let response = self.http.send(request).await?;
    let status = response.status;
    if !response.is_success() && !expect.contains(&status) {
      return Err(Error::Channel(paypal_error(&response.text(), status)));
    }
    Ok(response)
  }

  pub(crate) async fn send(
    &self,
    method: reqwest::Method,
    path: &str,
    body: Option<Value>,
    extra_headers: &[(&str, &str)],
    expect: &[u16],
  ) -> Result<(u16, Value)> {
    let response = self.send_raw(method, path, body, extra_headers, expect).await?;
    let status = response.status;
    let text = response.text();
    if !response.is_success() {
      return Err(Error::Channel(paypal_error(&text, status)));
    }
    let value: Value = if text.trim().is_empty() {
      json!({})
    } else {
      serde_json::from_str(&text).map_err(|e| {
        Error::UnexpectedResponse(format!(
          "invalid PayPal response JSON (HTTP {status}): {e}: {}",
          truncate(&text, 512)
        ))
      })?
    };
    Ok((status, value))
  }

  pub(crate) async fn post_json(&self, path: &str, body: Value) -> Result<Value> {
    Ok(
      self
        .send(reqwest::Method::POST, path, Some(body), &[], &[200, 201])
        .await?
        .1,
    )
  }

  pub(crate) async fn put_json(&self, path: &str, body: Value) -> Result<Value> {
    Ok(
      self
        .send(reqwest::Method::PUT, path, Some(body), &[], &[200])
        .await?
        .1,
    )
  }

  pub(crate) async fn get_json(&self, path: &str) -> Result<Value> {
    Ok(self.send(reqwest::Method::GET, path, None, &[], &[200]).await?.1)
  }

  pub(crate) async fn post_no_content(&self, path: &str, body: Option<Value>) -> Result<()> {
    self
      .send_raw(reqwest::Method::POST, path, body, &[], &[204])
      .await?;
    Ok(())
  }

  pub(crate) async fn post_accepted(&self, path: &str, body: Value) -> Result<()> {
    self
      .send_raw(reqwest::Method::POST, path, Some(body), &[], &[202])
      .await?;
    Ok(())
  }

  pub(crate) async fn patch_no_content(&self, path: &str, patches: &[Patch]) -> Result<()> {
    let body = serde_json::to_value(patches)?;
    self
      .send_raw(reqwest::Method::PATCH, path, Some(body), &[], &[204])
      .await?;
    Ok(())
  }

  pub(crate) async fn delete_no_content(&self, path: &str) -> Result<()> {
    self
      .send_raw(reqwest::Method::DELETE, path, None, &[], &[204])
      .await?;
    Ok(())
  }

  // ------------------------------------------------------------------
  // Orders v2
  // ------------------------------------------------------------------

  /// `POST /v2/checkout/orders` — create an order.
  pub async fn create_order(&self, body: Value) -> Result<OrderDetail> {
    let value = self.post_json("/v2/checkout/orders", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v2/checkout/orders/{id}` — show order details.
  pub async fn order_detail(&self, order_id: &str) -> Result<OrderDetail> {
    if order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    let value = self.get_json(&format!("/v2/checkout/orders/{order_id}")).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `PATCH /v2/checkout/orders/{id}` — update an order with JSON Patch operations.
  pub async fn update_order(&self, order_id: &str, patches: &[Patch]) -> Result<()> {
    if order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    let body = serde_json::to_value(patches)?;
    self
      .send(
        reqwest::Method::PATCH,
        &format!("/v2/checkout/orders/{order_id}"),
        Some(body),
        &[],
        &[204],
      )
      .await?;
    Ok(())
  }

  /// `POST /v2/checkout/orders/{id}/authorize` — authorize a payment.
  pub async fn order_authorize(&self, order_id: &str, body: Option<Value>) -> Result<OrderDetail> {
    if order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    let value = self
      .post_json(
        &format!("/v2/checkout/orders/{order_id}/authorize"),
        body.unwrap_or_else(|| json!({})),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v2/checkout/orders/{id}/capture` — capture an authorized payment.
  pub async fn order_capture(&self, order_id: &str, body: Option<Value>) -> Result<OrderDetail> {
    if order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    let value = self
      .post_json(
        &format!("/v2/checkout/orders/{order_id}/capture"),
        body.unwrap_or_else(|| json!({})),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v2/checkout/orders/{id}/confirm-payment-source` — confirm a payment source.
  pub async fn order_confirm(&self, order_id: &str, body: Value) -> Result<OrderDetail> {
    if order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    let value = self
      .post_json(
        &format!("/v2/checkout/orders/{order_id}/confirm-payment-source"),
        body,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Payments v2
  // ------------------------------------------------------------------

  /// `GET /v2/payments/authorizations/{id}` — show authorization details.
  pub async fn authorization_detail(&self, authorization_id: &str) -> Result<AuthorizationDetail> {
    if authorization_id.trim().is_empty() {
      return Err(Error::invalid_param("authorization_id must not be empty"));
    }
    let value = self
      .get_json(&format!("/v2/payments/authorizations/{authorization_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v2/payments/authorizations/{id}/capture` — capture an authorization.
  pub async fn authorization_capture(
    &self,
    authorization_id: &str,
    body: Option<Value>,
  ) -> Result<CaptureDetail> {
    if authorization_id.trim().is_empty() {
      return Err(Error::invalid_param("authorization_id must not be empty"));
    }
    let value = self
      .post_json(
        &format!("/v2/payments/authorizations/{authorization_id}/capture"),
        body.unwrap_or_else(|| json!({})),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v2/payments/authorizations/{id}/reauthorize` — reauthorize a payment.
  pub async fn authorization_reauthorize(
    &self,
    authorization_id: &str,
    body: Option<Value>,
  ) -> Result<AuthorizationDetail> {
    if authorization_id.trim().is_empty() {
      return Err(Error::invalid_param("authorization_id must not be empty"));
    }
    let value = self
      .post_json(
        &format!("/v2/payments/authorizations/{authorization_id}/reauthorize"),
        body.unwrap_or_else(|| json!({})),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v2/payments/authorizations/{id}/void` — void an authorization.
  pub async fn authorization_void(&self, authorization_id: &str) -> Result<()> {
    if authorization_id.trim().is_empty() {
      return Err(Error::invalid_param("authorization_id must not be empty"));
    }
    self
      .send(
        reqwest::Method::POST,
        &format!("/v2/payments/authorizations/{authorization_id}/void"),
        Some(json!({})),
        &[],
        &[204],
      )
      .await?;
    Ok(())
  }

  /// `GET /v2/payments/captures/{id}` — show capture details.
  pub async fn capture_detail(&self, capture_id: &str) -> Result<CaptureDetail> {
    if capture_id.trim().is_empty() {
      return Err(Error::invalid_param("capture_id must not be empty"));
    }
    let value = self
      .get_json(&format!("/v2/payments/captures/{capture_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v2/payments/captures/{id}/refund` — refund a capture.
  pub async fn capture_refund(&self, capture_id: &str, body: Option<Value>) -> Result<RefundDetail> {
    if capture_id.trim().is_empty() {
      return Err(Error::invalid_param("capture_id must not be empty"));
    }
    let value = self
      .post_json(
        &format!("/v2/payments/captures/{capture_id}/refund"),
        body.unwrap_or_else(|| json!({})),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v2/payments/refunds/{id}` — show refund details.
  pub async fn refund_detail(&self, refund_id: &str) -> Result<RefundDetail> {
    if refund_id.trim().is_empty() {
      return Err(Error::invalid_param("refund_id must not be empty"));
    }
    let value = self
      .get_json(&format!("/v2/payments/refunds/{refund_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v2/payments/find-eligible-methods` — find eligible payment methods.
  pub async fn find_eligible_payment_methods(&self, body: Value) -> Result<Value> {
    self.post_json("/v2/payments/find-eligible-methods", body).await
  }

  // ------------------------------------------------------------------
  // Payouts
  // ------------------------------------------------------------------

  /// `POST /v1/payments/payouts` — create a batch payout.
  pub async fn create_batch_payout(&self, body: Value) -> Result<BatchPayout> {
    let value = self.post_json("/v1/payments/payouts", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v1/payments/payouts/{id}` — show payout batch details.
  pub async fn payout_batch_detail(&self, payout_batch_id: &str) -> Result<PayoutBatchDetail> {
    if payout_batch_id.trim().is_empty() {
      return Err(Error::invalid_param("payout_batch_id must not be empty"));
    }
    let value = self
      .get_json(&format!("/v1/payments/payouts/{payout_batch_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v1/payments/payouts-item/{id}` — show payout item details.
  pub async fn payout_item_detail(&self, payout_item_id: &str) -> Result<PayoutItemDetail> {
    if payout_item_id.trim().is_empty() {
      return Err(Error::invalid_param("payout_item_id must not be empty"));
    }
    let value = self
      .get_json(&format!("/v1/payments/payouts-item/{payout_item_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `POST /v1/payments/payouts-item/{id}/cancel` — cancel an unclaimed payout item.
  pub async fn cancel_unclaimed_payout_item(&self, payout_item_id: &str) -> Result<PayoutItemDetail> {
    if payout_item_id.trim().is_empty() {
      return Err(Error::invalid_param("payout_item_id must not be empty"));
    }
    let value = self
      .post_json(
        &format!("/v1/payments/payouts-item/{payout_item_id}/cancel"),
        json!({}),
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Webhooks
  // ------------------------------------------------------------------

  /// `POST /v1/notifications/webhooks` — create a webhook.
  pub async fn create_webhook(&self, url: &str, event_types: &[&str]) -> Result<Webhook> {
    if url.trim().is_empty() {
      return Err(Error::invalid_param("url must not be empty"));
    }
    if event_types.is_empty() {
      return Err(Error::invalid_param("event_types must not be empty"));
    }
    let events: Vec<WebhookEventType> = event_types
      .iter()
      .map(|name| WebhookEventType {
        name: (*name).to_string(),
        status: String::new(),
      })
      .collect();
    let body = json!({ "url": url, "event_types": events });
    let value = self.post_json("/v1/notifications/webhooks", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v1/notifications/webhooks` — list webhooks.
  pub async fn list_webhooks(&self) -> Result<Vec<Webhook>> {
    #[derive(serde::Deserialize)]
    struct Wrapper {
      #[serde(default)]
      webhooks: Vec<Webhook>,
    }
    let value = self.get_json("/v1/notifications/webhooks").await?;
    Ok(serde_json::from_value::<Wrapper>(value)?.webhooks)
  }

  /// `GET /v1/notifications/webhooks/{id}` — show a webhook.
  pub async fn show_webhook(&self, webhook_id: &str) -> Result<Webhook> {
    if webhook_id.trim().is_empty() {
      return Err(Error::invalid_param("webhook_id must not be empty"));
    }
    let value = self
      .get_json(&format!("/v1/notifications/webhooks/{webhook_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `PATCH /v1/notifications/webhooks/{id}` — update a webhook.
  pub async fn update_webhook(&self, webhook_id: &str, patches: &[Patch]) -> Result<Webhook> {
    if webhook_id.trim().is_empty() {
      return Err(Error::invalid_param("webhook_id must not be empty"));
    }
    let body = serde_json::to_value(patches)?;
    let (_, value) = self
      .send(
        reqwest::Method::PATCH,
        &format!("/v1/notifications/webhooks/{webhook_id}"),
        Some(body),
        &[],
        &[200],
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `DELETE /v1/notifications/webhooks/{id}` — delete a webhook.
  pub async fn delete_webhook(&self, webhook_id: &str) -> Result<()> {
    if webhook_id.trim().is_empty() {
      return Err(Error::invalid_param("webhook_id must not be empty"));
    }
    self
      .send(
        reqwest::Method::DELETE,
        &format!("/v1/notifications/webhooks/{webhook_id}"),
        None,
        &[],
        &[204],
      )
      .await?;
    Ok(())
  }

  /// `GET /v1/notifications/webhooks-events/{id}` — show a webhook event.
  pub async fn show_webhook_event(&self, event_id: &str) -> Result<WebhookEvent> {
    if event_id.trim().is_empty() {
      return Err(Error::invalid_param("event_id must not be empty"));
    }
    let value = self
      .get_json(&format!("/v1/notifications/webhooks-events/{event_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// Verify a webhook notification from raw [`NotifyRequest`] parts and parse
  /// it into a typed [`WebhookEvent`].
  ///
  /// This is the typed counterpart of [`PaymentChannel::verify_notify_async`]:
  /// it verifies the signature through PayPal's
  /// `POST /v1/notifications/verify-webhook-signature` API (using
  /// [`PaypalConfig::webhook_id`]) and returns the decoded event.
  pub async fn verify_webhook_notify(&self, request: &NotifyRequest) -> Result<WebhookEvent> {
    let event_value: Value = serde_json::from_slice(&request.body)?;
    let headers = WebhookHeaders::from_notify(request);
    let verified = self
      .verify_webhook_signature(None, &headers, &event_value)
      .await?;
    if verified.verification_status != "SUCCESS" {
      return Err(Error::signature(format!(
        "PayPal webhook verification failed: {}",
        verified.verification_status
      )));
    }
    Ok(serde_json::from_value(event_value)?)
  }

  /// Verify a webhook event signature through PayPal's
  /// `POST /v1/notifications/verify-webhook-signature` API.
  ///
  /// The `webhook_id` defaults to [`PaypalConfig::webhook_id`].
  pub async fn verify_webhook_signature(
    &self,
    webhook_id: Option<&str>,
    headers: &WebhookHeaders,
    event: &Value,
  ) -> Result<VerifyWebhookResponse> {
    let webhook_id = webhook_id
      .map(str::to_string)
      .or_else(|| self.config.webhook_id.clone())
      .filter(|id| !id.is_empty())
      .ok_or_else(|| Error::config("PayPal webhook_id is required for signature verification"))?;
    let body = json!({
      "auth_algo": headers.auth_algo,
      "cert_url": headers.cert_url,
      "transmission_id": headers.transmission_id,
      "transmission_sig": headers.transmission_sig,
      "transmission_time": headers.transmission_time,
      "webhook_id": webhook_id,
      "webhook_event": event,
    });
    let value = self
      .post_json("/v1/notifications/verify-webhook-signature", body)
      .await?;
    Ok(serde_json::from_value(value)?)
  }
}

/// PayPal webhook signature headers.
#[derive(Debug, Clone, Default)]
pub struct WebhookHeaders {
  /// `PAYPAL-AUTH-ALGO`
  pub auth_algo: String,
  /// `PAYPAL-CERT-URL`
  pub cert_url: String,
  /// `PAYPAL-TRANSMISSION-ID`
  pub transmission_id: String,
  /// `PAYPAL-TRANSMISSION-SIG`
  pub transmission_sig: String,
  /// `PAYPAL-TRANSMISSION-TIME`
  pub transmission_time: String,
}

impl WebhookHeaders {
  /// Extract PayPal signature headers from a [`NotifyRequest`].
  pub fn from_notify(request: &NotifyRequest) -> Self {
    Self {
      auth_algo: request.header("PAYPAL-AUTH-ALGO").unwrap_or_default().to_string(),
      cert_url: request.header("PAYPAL-CERT-URL").unwrap_or_default().to_string(),
      transmission_id: request
        .header("PAYPAL-TRANSMISSION-ID")
        .unwrap_or_default()
        .to_string(),
      transmission_sig: request
        .header("PAYPAL-TRANSMISSION-SIG")
        .unwrap_or_default()
        .to_string(),
      transmission_time: request
        .header("PAYPAL-TRANSMISSION-TIME")
        .unwrap_or_default()
        .to_string(),
    }
  }
}

/// Append URL-encoded query parameters to `path`.
pub(crate) fn with_query(path: &str, query: &[(&str, &str)]) -> String {
  if query.is_empty() {
    return path.to_string();
  }
  let mut serializer = form_urlencoded::Serializer::new(String::new());
  for (key, value) in query {
    serializer.append_pair(key, value);
  }
  format!("{path}?{}", serializer.finish())
}

fn paypal_error(text: &str, status: u16) -> ChannelError {
  match serde_json::from_str::<PaypalError>(text) {
    Ok(error) if !error.name.is_empty() || !error.message.is_empty() => {
      let code = if error.name.is_empty() {
        status.to_string()
      } else {
        error.name.clone()
      };
      let message = if error.details.is_empty() {
        error.message.clone()
      } else {
        format!(
          "{}: {}",
          error.message,
          error
            .details
            .iter()
            .map(|d| {
              if d.description.is_empty() {
                d.issue.clone()
              } else if d.issue.is_empty() {
                d.description.clone()
              } else {
                format!("{}: {}", d.issue, d.description)
              }
            })
            .collect::<Vec<_>>()
            .join("; ")
        )
      };
      ChannelError::new(code, message)
    }
    _ => ChannelError::new(status.to_string(), truncate(text, 256)),
  }
}

fn truncate(s: &str, max: usize) -> String {
  if s.chars().count() <= max {
    s.to_string()
  } else {
    let prefix: String = s.chars().take(max).collect();
    format!("{prefix}...")
  }
}

fn currency_or_default(currency: Option<&str>) -> String {
  currency.unwrap_or("USD").to_string()
}

fn amount_from_money(money: Option<&crate::models::Money>) -> Option<Amount> {
  money.and_then(|money| Amount::from_yuan_str(&money.value).ok())
}

/// Map a PayPal order status to the unified trade state.
fn map_order_status(status: &str) -> TradeState {
  match status {
    "COMPLETED" => TradeState::Paid,
    "CREATED" | "SAVED" | "APPROVED" | "PAYER_ACTION_REQUIRED" => TradeState::Pending,
    "VOIDED" => TradeState::Closed,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn map_capture_status(status: &str) -> TradeState {
  match status {
    "COMPLETED" => TradeState::Paid,
    "PENDING" => TradeState::Pending,
    "DECLINED" | "FAILED" => TradeState::Closed,
    "REFUNDED" | "PARTIALLY_REFUNDED" => TradeState::Refunded,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn map_refund_status(status: &str) -> RefundState {
  match status {
    "COMPLETED" => RefundState::Success,
    "PENDING" => RefundState::Processing,
    "CANCELLED" | "FAILED" => RefundState::Failed,
    other => RefundState::Unknown(other.to_string()),
  }
}

#[async_trait]
impl PaymentChannel for PaypalClient {
  fn name(&self) -> &'static str {
    "paypal"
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
    let currency = request
      .extra
      .as_ref()
      .and_then(|extra| extra.get("currency_code"))
      .and_then(Value::as_str)
      .map_or_else(|| currency_or_default(None), |c| currency_or_default(Some(c)));
    let intent = request
      .extra
      .as_ref()
      .and_then(|extra| extra.get("intent"))
      .and_then(Value::as_str)
      .unwrap_or("CAPTURE")
      .to_string();

    let unit = PurchaseUnit {
      id: None,
      reference_id: Some(request.out_trade_no.clone()),
      amount: Some(crate::models::Money {
        currency_code: currency,
        value: request.amount.to_yuan_string(),
      }),
      payee: None,
      description: Some(request.subject.clone()),
      custom_id: request.attach.clone(),
      invoice_id: Some(request.out_trade_no.clone()),
      items: None,
      payments: None,
      shipping: None,
    };
    let mut body = json!({
      "intent": intent,
      "purchase_units": [unit],
    });
    let mut context = serde_json::Map::new();
    if let Some(return_url) = &request.return_url {
      context.insert("return_url".to_string(), json!(return_url));
    }
    if let Some(notify_url) = &request.notify_url {
      context.insert("notify_url".to_string(), json!(notify_url));
    }
    if let Some(brand_name) = request
      .extra
      .as_ref()
      .and_then(|extra| extra.get("brand_name"))
      .and_then(Value::as_str)
    {
      context.insert("brand_name".to_string(), json!(brand_name));
    }
    if !context.is_empty() {
      body["application_context"] = Value::Object(context);
    }
    if let Some(map) = request.extra.as_ref().and_then(Value::as_object) {
      for (key, value) in map {
        if matches!(key.as_str(), "currency_code" | "intent" | "brand_name") {
          continue;
        }
        body[key] = value.clone();
      }
    }
    let order = self.create_order(body).await?;
    let payload = match &request.scene {
      PaymentScene::Native => {
        // PayPal has no QR payload in the API response; the payer action link
        // (`rel=payer-action` / `approve`) is the closest equivalent.
        let url = order
          .link("payer-action")
          .or_else(|| order.link("approve"))
          .map_or_else(|| order.id.clone(), |link| link.href.clone());
        PaymentPayload::QrCode { code_url: url }
      }
      PaymentScene::Jsapi { .. } | PaymentScene::App => {
        let url = order
          .link("approve")
          .or_else(|| order.link("payer-action"))
          .map_or_else(|| order.id.clone(), |link| link.href.clone());
        PaymentPayload::SdkParams {
          params: json!({
            "order_id": order.id,
            "approve_url": url,
          }),
        }
      }
      PaymentScene::H5 | PaymentScene::Page => {
        let url = order
          .link("payer-action")
          .or_else(|| order.link("approve"))
          .map_or_else(|| order.id.clone(), |link| link.href.clone());
        PaymentPayload::RedirectUrl { url }
      }
    };
    Ok(CreatePaymentResponse {
      out_trade_no: request.out_trade_no.clone(),
      payload,
      raw: serde_json::to_value(&order).ok(),
    })
  }

  async fn query_payment(&self, request: &QueryPaymentRequest) -> Result<PaymentQueryResponse> {
    // For PayPal the "trade_no" is the PayPal order id; out_trade_no maps to
    // the purchase unit reference id when available.
    let order_id = request
      .trade_no
      .clone()
      .or_else(|| request.out_trade_no.clone())
      .filter(|id| !id.trim().is_empty())
      .ok_or_else(|| Error::invalid_param("order id (trade_no) is required for PayPal queries"))?;
    let order = self.order_detail(&order_id).await?;
    let first_unit = order.purchase_units.first();
    let out_trade_no = first_unit
      .and_then(|unit| unit.reference_id.clone())
      .or_else(|| first_unit.and_then(|unit| unit.invoice_id.clone()))
      .unwrap_or_else(|| order.id.clone());
    let total_amount = first_unit.and_then(|unit| amount_from_money(unit.amount.as_ref()));
    let payer = order
      .payer
      .as_ref()
      .and_then(|payer| payer.get("email_address"))
      .and_then(Value::as_str)
      .map(str::to_string);
    Ok(PaymentQueryResponse {
      out_trade_no,
      trade_no: Some(order.id.clone()),
      state: map_order_status(&order.status),
      total_amount,
      payer,
      paid_at: None,
      raw: serde_json::to_value(&order).ok(),
    })
  }

  async fn close_payment(&self, request: &ClosePaymentRequest) -> Result<()> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    // PayPal orders cannot be closed directly; void the authorization if one
    // exists, otherwise report an explicit error.
    let order = self.order_detail(&request.out_trade_no).await?;
    let authorization_id = order
      .purchase_units
      .iter()
      .filter_map(|unit| unit.payments.as_ref())
      .filter_map(|payments| payments.get("authorizations"))
      .filter_map(Value::as_array)
      .flatten()
      .find_map(|auth| auth.get("id").and_then(Value::as_str))
      .map(str::to_string);
    if let Some(authorization_id) = authorization_id {
      self.authorization_void(&authorization_id).await?;
      return Ok(());
    }
    Err(Error::invalid_param(
      "PayPal orders without an authorization cannot be closed; void the authorization instead",
    ))
  }

  async fn refund(&self, request: &RefundRequest) -> Result<RefundResponse> {
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    if request.refund_amount.cents() <= 0 {
      return Err(Error::invalid_param("refund_amount must be positive"));
    }
    // `out_trade_no` carries the PayPal capture id for PayPal refunds.
    let capture_id = if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param(
        "capture id (out_trade_no) must not be empty",
      ));
    } else {
      request.out_trade_no.clone()
    };
    let mut body = json!({
      "amount": {
        "value": request.refund_amount.to_yuan_string(),
        "currency_code": currency_or_default(None),
      },
    });
    if let Some(note) = &request.reason {
      body["note_to_payer"] = json!(note);
    }
    if let Some(map) = request.extra.as_ref().and_then(Value::as_object) {
      for (key, value) in map {
        body[key] = value.clone();
      }
    }
    let refund = self.capture_refund(&capture_id, Some(body)).await?;
    let refund_amount = amount_from_money(refund.amount.as_ref()).unwrap_or(request.refund_amount);
    Ok(RefundResponse {
      out_trade_no: request.out_trade_no.clone(),
      out_refund_no: request.out_refund_no.clone(),
      refund_id: Some(refund.id.clone()).filter(|s| !s.is_empty()),
      state: map_refund_status(&refund.status),
      refund_amount,
      raw: serde_json::to_value(&refund).ok(),
    })
  }

  async fn query_refund(&self, request: &QueryRefundRequest) -> Result<RefundQueryResponse> {
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    let refund = self.refund_detail(&request.out_refund_no).await?;
    Ok(RefundQueryResponse {
      out_trade_no: request.out_trade_no.clone(),
      out_refund_no: request.out_refund_no.clone(),
      refund_id: Some(refund.id.clone()).filter(|s| !s.is_empty()),
      state: map_refund_status(&refund.status),
      refund_amount: amount_from_money(refund.amount.as_ref()),
      raw: serde_json::to_value(&refund).ok(),
    })
  }

  fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    // PayPal webhook verification requires an API call; use
    // `verify_notify_async` instead.
    let _ = request;
    Err(Error::invalid_param(
      "PayPal webhook verification requires an API call; use verify_notify_async",
    ))
  }

  async fn verify_notify_async(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    let event = self.verify_webhook_notify(request).await?;
    let (out_trade_no, trade_no, amount, state) = match event.event_type.as_str() {
      "CHECKOUT.ORDER.APPROVED" | "CHECKOUT.ORDER.COMPLETED" => {
        let out_trade_no = event
          .resource
          .get("purchase_units")
          .and_then(Value::as_array)
          .and_then(|units| units.first())
          .and_then(|unit| unit.get("reference_id").or_else(|| unit.get("invoice_id")))
          .and_then(Value::as_str)
          .unwrap_or_default()
          .to_string();
        let trade_no = event
          .resource
          .get("id")
          .and_then(Value::as_str)
          .map(str::to_string);
        let amount = event
          .resource
          .get("purchase_units")
          .and_then(Value::as_array)
          .and_then(|units| units.first())
          .and_then(|unit| unit.get("amount"))
          .and_then(|amount| amount.get("value"))
          .and_then(Value::as_str)
          .and_then(|value| Amount::from_yuan_str(value).ok());
        let state = if event.event_type == "CHECKOUT.ORDER.COMPLETED" {
          TradeState::Paid
        } else {
          TradeState::Pending
        };
        (out_trade_no, trade_no, amount, state)
      }
      "PAYMENT.CAPTURE.COMPLETED" | "PAYMENT.CAPTURE.DENIED" | "PAYMENT.CAPTURE.PENDING" => {
        let out_trade_no = event
          .resource
          .get("invoice_id")
          .or_else(|| event.resource.get("custom_id"))
          .and_then(Value::as_str)
          .unwrap_or_default()
          .to_string();
        let trade_no = event
          .resource
          .get("id")
          .and_then(Value::as_str)
          .map(str::to_string);
        let amount = event
          .resource
          .get("amount")
          .and_then(|amount| amount.get("value"))
          .and_then(Value::as_str)
          .and_then(|value| Amount::from_yuan_str(value).ok());
        let state = map_capture_status(
          event
            .resource
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        );
        (out_trade_no, trade_no, amount, state)
      }
      "PAYMENT.CAPTURE.REFUNDED" => {
        let out_trade_no = event
          .resource
          .get("invoice_id")
          .and_then(Value::as_str)
          .unwrap_or_default()
          .to_string();
        let trade_no = event
          .resource
          .get("id")
          .and_then(Value::as_str)
          .map(str::to_string);
        let amount = event
          .resource
          .get("amount")
          .and_then(|amount| amount.get("value"))
          .and_then(Value::as_str)
          .and_then(|value| Amount::from_yuan_str(value).ok());
        (out_trade_no, trade_no, amount, TradeState::Refunded)
      }
      _ => {
        let out_trade_no = event
          .resource
          .get("invoice_id")
          .or_else(|| event.resource.get("custom_id"))
          .and_then(Value::as_str)
          .unwrap_or_default()
          .to_string();
        let trade_no = event
          .resource
          .get("id")
          .and_then(Value::as_str)
          .map(str::to_string);
        (
          out_trade_no,
          trade_no,
          None,
          TradeState::Unknown(event.event_type.clone()),
        )
      }
    };
    Ok(NotifyEvent {
      channel: "paypal".to_string(),
      event_type: event.event_type.clone(),
      out_trade_no,
      trade_no,
      state,
      total_amount: amount,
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

/// Build a minimal order body for callers that prefer the helper types.
pub fn build_order_body(intent: &str, units: &[PurchaseUnit]) -> Value {
  json!({ "intent": intent, "purchase_units": units })
}

/// Find a link by relation in a slice.
pub fn find_link<'a>(links: &'a [Link], rel: &str) -> Option<&'a Link> {
  links.iter().find(|link| link.rel == rel)
}

/// Build a batch payout body.
pub fn build_batch_payout_body(sender_batch_id: &str, items: &[crate::models::PayoutItem]) -> Value {
  let header = BatchHeader {
    sender_batch_id: sender_batch_id.to_string(),
    email_subject: "You have a payout".to_string(),
    email_message: "You have received a payout".to_string(),
    items: Vec::new(),
    ..BatchHeader::default()
  };
  json!({ "sender_batch_header": header, "items": items })
}

#[allow(dead_code)]
fn _types_in_use(
  _: PayoutBatchDetail,
  _: PayoutItemDetail,
  _: RefundDetail,
  _: CaptureDetail,
  _: AuthorizationDetail,
) {
}
