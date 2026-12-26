//! Stripe Billing: subscriptions and invoices.
//!
//! Subscriptions drive recurring billing against a [`Price`] created with
//! [`crate::StripeClient::create_price`]. Invoices are created automatically
//! for subscription cycles, or manually as drafts that can be finalized, paid,
//! voided or marked uncollectible.
//!
//! ```no_run
//! use rspay_stripe::{StripeClient, StripeConfig};
//! use serde_json::json;
//!
//! # async fn demo() -> rspay_core::Result<()> {
//! let client = StripeClient::new(StripeConfig::new("sk_test_...")?)?;
//! let subscription = client
//!   .create_subscription(
//!     &json!({
//!       "customer": "cus_123",
//!       "items": [{ "price": "price_123" }]
//!     }),
//!     None,
//!   )
//!   .await?;
//! println!("{} {}", subscription.id, subscription.status);
//! # Ok(())
//! # }
//! ```

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::{Error, Result};

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode};
use crate::form::flatten_value;
use crate::models::{ListResponse, Price};

/// A Stripe Subscription (`sub_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Subscription {
  /// Subscription id (`sub_...`).
  #[serde(default)]
  pub id: String,
  /// Always `subscription`.
  #[serde(default)]
  pub object: String,
  /// Customer id.
  #[serde(default)]
  pub customer: Option<String>,
  /// Status: `incomplete`, `incomplete_expired`, `trialing`, `active`,
  /// `past_due`, `canceled`, `unpaid`, `paused`.
  #[serde(default)]
  pub status: String,
  /// Three-letter lower-case ISO currency code.
  #[serde(default)]
  pub currency: String,
  /// Collection method (`charge_automatically` / `send_invoice`).
  #[serde(default)]
  pub collection_method: String,
  /// Whether the subscription is scheduled to cancel at the end of the
  /// current billing period.
  #[serde(default)]
  pub cancel_at_period_end: bool,
  /// Cancel time (unix seconds), if scheduled.
  #[serde(default)]
  pub cancel_at: Option<i64>,
  /// Cancellation time (unix seconds).
  #[serde(default)]
  pub canceled_at: Option<i64>,
  /// End time (unix seconds).
  #[serde(default)]
  pub ended_at: Option<i64>,
  /// Start time (unix seconds).
  #[serde(default)]
  pub start_date: i64,
  /// Trial start time (unix seconds).
  #[serde(default)]
  pub trial_start: Option<i64>,
  /// Trial end time (unix seconds).
  #[serde(default)]
  pub trial_end: Option<i64>,
  /// Latest invoice id.
  #[serde(default)]
  pub latest_invoice: Option<String>,
  /// Default payment method id.
  #[serde(default)]
  pub default_payment_method: Option<String>,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Subscription items.
  #[serde(default)]
  pub items: SubscriptionItemList,
  /// Cancellation details.
  #[serde(default)]
  pub cancellation_details: Option<SubscriptionCancellationDetails>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// `items` of a [`Subscription`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubscriptionItemList {
  /// Always `list`.
  #[serde(default)]
  pub object: String,
  /// Items.
  #[serde(default)]
  pub data: Vec<SubscriptionItem>,
  /// Whether more items are available.
  #[serde(default)]
  pub has_more: bool,
  /// URL of the list endpoint.
  #[serde(default)]
  pub url: String,
}

/// One item of a subscription (`si_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubscriptionItem {
  /// Item id (`si_...`).
  #[serde(default)]
  pub id: String,
  /// Always `subscription_item`.
  #[serde(default)]
  pub object: String,
  /// Subscription id.
  #[serde(default)]
  pub subscription: Option<String>,
  /// Price.
  #[serde(default)]
  pub price: Option<Price>,
  /// Quantity.
  #[serde(default)]
  pub quantity: Option<i64>,
  /// Current billing period start (unix seconds).
  #[serde(default)]
  pub current_period_start: Option<i64>,
  /// Current billing period end (unix seconds).
  #[serde(default)]
  pub current_period_end: Option<i64>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
}

/// `cancellation_details` of a [`Subscription`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubscriptionCancellationDetails {
  /// Free-form cancellation comment.
  #[serde(default)]
  pub comment: Option<String>,
  /// Cancellation feedback code.
  #[serde(default)]
  pub feedback: Option<String>,
  /// Cancellation reason (`cancellation_requested`, `payment_disputed`,
  /// `payment_failed`, ...).
  #[serde(default)]
  pub reason: Option<String>,
}

/// A Stripe Invoice (`in_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Invoice {
  /// Invoice id (`in_...`).
  #[serde(default)]
  pub id: String,
  /// Always `invoice`.
  #[serde(default)]
  pub object: String,
  /// Customer id.
  #[serde(default)]
  pub customer: Option<String>,
  /// Customer email.
  #[serde(default)]
  pub customer_email: Option<String>,
  /// Customer name.
  #[serde(default)]
  pub customer_name: Option<String>,
  /// Subscription id, when created by a subscription.
  #[serde(default)]
  pub subscription: Option<String>,
  /// Status: `draft`, `open`, `paid`, `void`, `uncollectible`.
  #[serde(default)]
  pub status: String,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Amount due in cents.
  #[serde(default)]
  pub amount_due: i64,
  /// Amount paid in cents.
  #[serde(default)]
  pub amount_paid: i64,
  /// Amount remaining in cents.
  #[serde(default)]
  pub amount_remaining: i64,
  /// Subtotal in cents.
  #[serde(default)]
  pub subtotal: i64,
  /// Total in cents.
  #[serde(default)]
  pub total: i64,
  /// Human readable invoice number.
  #[serde(default)]
  pub number: Option<String>,
  /// Collection method (`charge_automatically` / `send_invoice`).
  #[serde(default)]
  pub collection_method: String,
  /// Billing reason (`subscription_create`, `subscription_cycle`,
  /// `manual`, ...).
  #[serde(default)]
  pub billing_reason: Option<String>,
  /// Hosted invoice URL.
  #[serde(default)]
  pub hosted_invoice_url: Option<String>,
  /// Invoice PDF URL.
  #[serde(default)]
  pub invoice_pdf: Option<String>,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Billing period start (unix seconds).
  #[serde(default)]
  pub period_start: i64,
  /// Billing period end (unix seconds).
  #[serde(default)]
  pub period_end: i64,
  /// Due date (unix seconds).
  #[serde(default)]
  pub due_date: Option<i64>,
  /// Whether payment was attempted.
  #[serde(default)]
  pub attempted: bool,
  /// Number of payment attempts.
  #[serde(default)]
  pub attempt_count: i64,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Line items, when expanded.
  #[serde(default)]
  pub lines: Option<InvoiceLineList>,
  /// Deleted flag (returned by DELETE).
  #[serde(default)]
  pub deleted: Option<bool>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// `lines` of an [`Invoice`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceLineList {
  /// Always `list`.
  #[serde(default)]
  pub object: String,
  /// Line items.
  #[serde(default)]
  pub data: Vec<InvoiceLineItem>,
  /// Whether more items are available.
  #[serde(default)]
  pub has_more: bool,
  /// URL of the list endpoint.
  #[serde(default)]
  pub url: String,
}

/// One line of an invoice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceLineItem {
  /// Line item id (`il_...`).
  #[serde(default)]
  pub id: String,
  /// Always `line_item`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Subtotal in cents.
  #[serde(default)]
  pub subtotal: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Quantity.
  #[serde(default)]
  pub quantity: i64,
  /// Subscription id, when the line belongs to a subscription.
  #[serde(default)]
  pub subscription: Option<String>,
  /// Invoice id.
  #[serde(default)]
  pub invoice: Option<String>,
  /// Billing period of the line.
  #[serde(default)]
  pub period: Option<InvoiceLinePeriod>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// `period` of an [`InvoiceLineItem`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceLinePeriod {
  /// Start time (unix seconds).
  #[serde(default)]
  pub start: i64,
  /// End time (unix seconds).
  #[serde(default)]
  pub end: i64,
}

fn push_query(params: &mut Vec<(&'static str, String)>, key: &'static str, value: Option<&str>) {
  if let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) {
    params.push((key, value.to_string()));
  }
}

fn push_limit(params: &mut Vec<(&'static str, String)>, limit: Option<i64>) {
  if let Some(limit) = limit {
    params.push(("limit", limit.to_string()));
  }
}

// ------------------------------------------------------------------
// Subscriptions
// ------------------------------------------------------------------

impl StripeClient {
  /// `POST /v1/subscriptions` — create a subscription for a customer.
  ///
  /// `params` must include `customer` and `items[0][price]` (or an inline
  /// `items[0][price_data]`). Pass an `Idempotency-Key` to make retries safe.
  pub async fn create_subscription(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<Subscription> {
    self.post_form("/v1/subscriptions", params, idempotency_key).await
  }

  /// `GET /v1/subscriptions/{id}` — retrieve a subscription.
  pub async fn retrieve_subscription(&self, id: &str) -> Result<Subscription> {
    require_non_empty(id, "subscription id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/subscriptions/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/subscriptions/{id}` — update a subscription.
  ///
  /// Common updates: `items[0][id]` + `items[0][price]` (change plan),
  /// `cancel_at_period_end`, `metadata`, `default_payment_method`, `pause_collection`.
  pub async fn update_subscription(&self, id: &str, params: &Value) -> Result<Subscription> {
    require_non_empty(id, "subscription id")?;
    self
      .post_form(
        &format!("/v1/subscriptions/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `DELETE /v1/subscriptions/{id}` — cancel a subscription immediately.
  ///
  /// Optional parameters (`invoice_now`, `prorate`, `cancellation_details[...]`)
  /// are sent as query parameters.
  pub async fn cancel_subscription(&self, id: &str, params: &Value) -> Result<Subscription> {
    require_non_empty(id, "subscription id")?;
    let fields = flatten_value(params)?;
    let query: Vec<(&str, String)> = fields
      .iter()
      .map(|(key, value)| (key.as_str(), value.clone()))
      .collect();
    self
      .delete_query(&format!("/v1/subscriptions/{}", urlencoding_encode(id)), &query)
      .await
  }

  /// Schedule cancellation at the end of the current billing period
  /// (`POST /v1/subscriptions/{id}` with `cancel_at_period_end=true`).
  pub async fn cancel_subscription_at_period_end(&self, id: &str) -> Result<Subscription> {
    self
      .update_subscription(id, &serde_json::json!({"cancel_at_period_end": true}))
      .await
  }

  /// `POST /v1/subscriptions/{id}/resume` — resume a paused subscription.
  pub async fn resume_subscription(&self, id: &str, params: &Value) -> Result<Subscription> {
    require_non_empty(id, "subscription id")?;
    self
      .post_form(
        &format!("/v1/subscriptions/{}/resume", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `POST /v1/subscriptions/{id}/pause` — pause a subscription.
  pub async fn pause_subscription(&self, id: &str, params: &Value) -> Result<Subscription> {
    require_non_empty(id, "subscription id")?;
    self
      .post_form(
        &format!("/v1/subscriptions/{}/pause", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `DELETE /v1/subscriptions/{id}/discount` — remove the subscription's
  /// discount.
  pub async fn delete_subscription_discount(&self, id: &str) -> Result<Subscription> {
    require_non_empty(id, "subscription id")?;
    self
      .delete_query(
        &format!("/v1/subscriptions/{}/discount", urlencoding_encode(id)),
        &[],
      )
      .await
  }

  /// `GET /v1/subscriptions` — list subscriptions, optionally filtered by
  /// customer, status and price.
  pub async fn list_subscriptions(
    &self,
    customer: Option<&str>,
    status: Option<&str>,
    price: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<Subscription>> {
    let mut params = Vec::new();
    push_query(&mut params, "customer", customer);
    push_query(&mut params, "status", status);
    push_query(&mut params, "price", price);
    push_limit(&mut params, limit);
    self.get_query("/v1/subscriptions", &params).await
  }

  /// `GET /v1/subscriptions/search` — search subscriptions with Stripe's
  /// search query syntax (e.g. `status:'active'`).
  pub async fn search_subscriptions(
    &self,
    query: &str,
    limit: Option<i64>,
  ) -> Result<ListResponse<Subscription>> {
    require_non_empty(query, "query")?;
    let mut params = vec![("query", query.to_string())];
    push_limit(&mut params, limit);
    self.get_query("/v1/subscriptions/search", &params).await
  }

  /// `GET /v1/subscription_items` — list the items of a subscription.
  pub async fn list_subscription_items(
    &self,
    subscription: &str,
    limit: Option<i64>,
  ) -> Result<ListResponse<SubscriptionItem>> {
    require_non_empty(subscription, "subscription id")?;
    let mut params = vec![("subscription", subscription.to_string())];
    push_limit(&mut params, limit);
    self.get_query("/v1/subscription_items", &params).await
  }

  // ------------------------------------------------------------------
  // Invoices
  // ------------------------------------------------------------------

  /// `POST /v1/invoices` — create an invoice (draft).
  ///
  /// `params` usually includes `customer`; optional `subscription`,
  /// `collection_method`, `days_until_due`, `auto_advance`, `description`,
  /// `metadata`.
  pub async fn create_invoice(&self, params: &Value, idempotency_key: Option<&str>) -> Result<Invoice> {
    self.post_form("/v1/invoices", params, idempotency_key).await
  }

  /// `GET /v1/invoices/{id}` — retrieve an invoice.
  pub async fn retrieve_invoice(&self, id: &str) -> Result<Invoice> {
    require_non_empty(id, "invoice id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/invoices/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/invoices/{id}` — update a draft or open invoice.
  pub async fn update_invoice(&self, id: &str, params: &Value) -> Result<Invoice> {
    require_non_empty(id, "invoice id")?;
    self
      .post_form(&format!("/v1/invoices/{}", urlencoding_encode(id)), params, None)
      .await
  }

  /// `DELETE /v1/invoices/{id}` — delete a draft invoice.
  pub async fn delete_invoice(&self, id: &str) -> Result<Invoice> {
    require_non_empty(id, "invoice id")?;
    self
      .delete_query(&format!("/v1/invoices/{}", urlencoding_encode(id)), &[])
      .await
  }

  /// `POST /v1/invoices/{id}/finalize` — finalize a draft invoice.
  pub async fn finalize_invoice(&self, id: &str, params: &Value) -> Result<Invoice> {
    self.invoice_action(id, "finalize", params).await
  }

  /// `POST /v1/invoices/{id}/pay` — pay an open invoice.
  ///
  /// Optional parameters include `payment_method`, `off_session`,
  /// `paid_out_of_band` and `forgive`.
  pub async fn pay_invoice(&self, id: &str, params: &Value) -> Result<Invoice> {
    self.invoice_action(id, "pay", params).await
  }

  /// `POST /v1/invoices/{id}/void` — void a finalized invoice.
  pub async fn void_invoice(&self, id: &str, params: &Value) -> Result<Invoice> {
    self.invoice_action(id, "void", params).await
  }

  /// `POST /v1/invoices/{id}/send` — send an invoice to the customer.
  pub async fn send_invoice(&self, id: &str, params: &Value) -> Result<Invoice> {
    self.invoice_action(id, "send", params).await
  }

  /// `POST /v1/invoices/{id}/mark_uncollectible` — mark an invoice as
  /// uncollectible.
  pub async fn mark_invoice_uncollectible(&self, id: &str, params: &Value) -> Result<Invoice> {
    self.invoice_action(id, "mark_uncollectible", params).await
  }

  async fn invoice_action(&self, id: &str, action: &str, params: &Value) -> Result<Invoice> {
    require_non_empty(id, "invoice id")?;
    self
      .post_form(
        &format!("/v1/invoices/{}/{action}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/invoices` — list invoices, optionally filtered by customer,
  /// subscription and status.
  pub async fn list_invoices(
    &self,
    customer: Option<&str>,
    subscription: Option<&str>,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<Invoice>> {
    let mut params = Vec::new();
    push_query(&mut params, "customer", customer);
    push_query(&mut params, "subscription", subscription);
    push_query(&mut params, "status", status);
    push_limit(&mut params, limit);
    self.get_query("/v1/invoices", &params).await
  }

  /// `GET /v1/invoices/search` — search invoices with Stripe's search query
  /// syntax (e.g. `status:'open' AND total>1000`).
  pub async fn search_invoices(&self, query: &str, limit: Option<i64>) -> Result<ListResponse<Invoice>> {
    require_non_empty(query, "query")?;
    let mut params = vec![("query", query.to_string())];
    push_limit(&mut params, limit);
    self.get_query("/v1/invoices/search", &params).await
  }

  /// `GET /v1/invoices/{id}/lines` — list an invoice's line items.
  pub async fn list_invoice_lines(
    &self,
    invoice_id: &str,
    limit: Option<i64>,
  ) -> Result<ListResponse<InvoiceLineItem>> {
    require_non_empty(invoice_id, "invoice id")?;
    let mut params = Vec::new();
    push_limit(&mut params, limit);
    self
      .get_query(
        &format!("/v1/invoices/{}/lines", urlencoding_encode(invoice_id)),
        &params,
      )
      .await
  }
}

/// Convert a Stripe invoice to its amount in the smallest currency unit.
///
/// Returns [`Error::UnexpectedResponse`] when the invoice has no payable
/// amount (`total` and `amount_due` are both zero).
pub fn invoice_amount(invoice: &Invoice) -> Result<i64> {
  let amount = if invoice.amount_due > 0 {
    invoice.amount_due
  } else {
    invoice.total
  };
  if amount <= 0 {
    return Err(Error::UnexpectedResponse(format!(
      "Stripe invoice {} has no amount due",
      invoice.id
    )));
  }
  Ok(amount)
}
