//! Stripe Quotes: priced proposals that customers can accept, which then
//! create an invoice or subscription.
//!
//! A quote is created as a draft (`create_quote`), finalized (`finalize_quote`)
//! and then accepted (`accept_quote`) or cancelled (`cancel_quote`). Quotes
//! can be rendered as a PDF (`quote_pdf`) and their line items inspected with
//! `list_quote_line_items` / `list_quote_computed_upfront_line_items`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::{Error, Result};

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode};
use crate::models::ListResponse;
use crate::payment_links::PaymentLinkLineItem;

/// One line item of a [`Quote`] (Stripe's generic `item` object).
pub type QuoteLineItem = PaymentLinkLineItem;

/// A Stripe Quote (`qt_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Quote {
  /// Quote id (`qt_...`).
  #[serde(default)]
  pub id: String,
  /// Always `quote`.
  #[serde(default)]
  pub object: String,
  /// Subtotal in cents.
  #[serde(default)]
  pub amount_subtotal: i64,
  /// Total in cents.
  #[serde(default)]
  pub amount_total: i64,
  /// Collection method (`charge_automatically` / `send_invoice`).
  #[serde(default)]
  pub collection_method: String,
  /// Computed totals and status details.
  #[serde(default)]
  pub computed: Option<Value>,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Customer id.
  #[serde(default)]
  pub customer: Option<String>,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Expiration time (unix seconds).
  #[serde(default)]
  pub expires_at: i64,
  /// Footer text.
  #[serde(default)]
  pub footer: Option<String>,
  /// Header text.
  #[serde(default)]
  pub header: Option<String>,
  /// Invoice id created when the quote was accepted.
  #[serde(default)]
  pub invoice: Option<String>,
  /// Line items, when expanded.
  #[serde(default)]
  pub line_items: Option<ListResponse<QuoteLineItem>>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Quote number.
  #[serde(default)]
  pub number: Option<String>,
  /// Status: `draft`, `open`, `accepted`, `canceled` or `expired`.
  #[serde(default)]
  pub status: String,
  /// Subscription id created when the quote was accepted.
  #[serde(default)]
  pub subscription: Option<String>,
  /// Subscription settings applied when the quote is accepted.
  #[serde(default)]
  pub subscription_data: Option<Value>,
  /// Total details (discounts, taxes).
  #[serde(default)]
  pub total_details: Option<Value>,
  /// Status transition timestamps.
  #[serde(default)]
  pub status_transitions: Option<Value>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

impl StripeClient {
  /// `POST /v1/quotes` — create a draft quote.
  ///
  /// Unless `from_quote` is used (creating a revision), `customer` (or
  /// `customer_account`) and a non-empty `line_items` array are required.
  pub async fn create_quote(&self, params: &Value, idempotency_key: Option<&str>) -> Result<Quote> {
    let is_revision = params.get("from_quote").is_some_and(|value| !value.is_null());
    if !is_revision {
      let has_customer = params
        .get("customer")
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty())
        || params
          .get("customer_account")
          .and_then(Value::as_str)
          .is_some_and(|value| !value.trim().is_empty());
      if !has_customer {
        return Err(Error::invalid_param(
          "missing required Stripe parameter `customer`",
        ));
      }
      let has_line_items = params
        .get("line_items")
        .and_then(Value::as_array)
        .is_some_and(|items| !items.is_empty());
      if !has_line_items {
        return Err(Error::invalid_param(
          "missing required Stripe parameter `line_items`",
        ));
      }
    }
    self.post_form("/v1/quotes", params, idempotency_key).await
  }

  /// `GET /v1/quotes/{id}` — retrieve a quote.
  pub async fn retrieve_quote(&self, id: &str) -> Result<Quote> {
    require_non_empty(id, "quote id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/quotes/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/quotes/{id}` — update a draft quote.
  pub async fn update_quote(&self, id: &str, params: &Value) -> Result<Quote> {
    require_non_empty(id, "quote id")?;
    self
      .post_form(&format!("/v1/quotes/{}", urlencoding_encode(id)), params, None)
      .await
  }

  /// `GET /v1/quotes` — list quotes, optionally filtered by customer or
  /// status.
  pub async fn list_quotes(
    &self,
    customer: Option<&str>,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<Quote>> {
    let mut params = Vec::new();
    if let Some(customer) = customer.map(str::trim).filter(|value| !value.is_empty()) {
      params.push(("customer", customer.to_string()));
    }
    if let Some(status) = status.map(str::trim).filter(|value| !value.is_empty()) {
      params.push(("status", status.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/quotes", &params).await
  }

  /// `POST /v1/quotes/{id}/finalize` — finalize a draft quote.
  pub async fn finalize_quote(&self, id: &str, params: &Value) -> Result<Quote> {
    self.quote_action(id, "finalize", params).await
  }

  /// `POST /v1/quotes/{id}/accept` — accept a finalized quote.
  pub async fn accept_quote(&self, id: &str, params: &Value) -> Result<Quote> {
    self.quote_action(id, "accept", params).await
  }

  /// `POST /v1/quotes/{id}/cancel` — cancel a quote.
  pub async fn cancel_quote(&self, id: &str, params: &Value) -> Result<Quote> {
    self.quote_action(id, "cancel", params).await
  }

  async fn quote_action(&self, id: &str, action: &str, params: &Value) -> Result<Quote> {
    require_non_empty(id, "quote id")?;
    self
      .post_form(
        &format!("/v1/quotes/{}/{action}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/quotes/{id}/pdf` — download the quote PDF (`application/pdf`).
  pub async fn quote_pdf(&self, id: &str) -> Result<Vec<u8>> {
    require_non_empty(id, "quote id")?;
    let (status, body) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/quotes/{}/pdf", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    if !(200..300).contains(&status) {
      let text = String::from_utf8_lossy(&body).into_owned();
      return Err(Error::Channel(crate::client::stripe_error(&text, status)));
    }
    Ok(body)
  }

  /// `GET /v1/quotes/{id}/line_items` — list a quote's line items.
  pub async fn list_quote_line_items(
    &self,
    quote_id: &str,
    limit: Option<i64>,
  ) -> Result<ListResponse<QuoteLineItem>> {
    require_non_empty(quote_id, "quote id")?;
    let mut params = Vec::new();
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self
      .get_query(
        &format!("/v1/quotes/{}/line_items", urlencoding_encode(quote_id)),
        &params,
      )
      .await
  }

  /// `GET /v1/quotes/{id}/computed_upfront_line_items` — list the computed
  /// upfront line items (including discounts and taxes) of a quote.
  pub async fn list_quote_computed_upfront_line_items(
    &self,
    quote_id: &str,
    limit: Option<i64>,
  ) -> Result<ListResponse<QuoteLineItem>> {
    require_non_empty(quote_id, "quote id")?;
    let mut params = Vec::new();
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self
      .get_query(
        &format!(
          "/v1/quotes/{}/computed_upfront_line_items",
          urlencoding_encode(quote_id)
        ),
        &params,
      )
      .await
  }
}
