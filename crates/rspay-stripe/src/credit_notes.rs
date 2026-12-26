//! Stripe Credit Notes: post-invoice credits and refunds.
//!
//! Credit notes reduce the amount owed on a finalized invoice and can be
//! issued as a refund, a credit to the customer balance, or an out-of-band
//! payment. Use `preview_credit_note` to inspect the computed credit before
//! creating it, and `void_credit_note` to void a credit note.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::{Error, Result};

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode};
use crate::form::flatten_value;
use crate::models::ListResponse;

/// A Stripe Credit Note (`cn_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CreditNote {
  /// Credit note id (`cn_...`).
  #[serde(default)]
  pub id: String,
  /// Always `credit_note`.
  #[serde(default)]
  pub object: String,
  /// Total credit amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Shipping credit amount in cents.
  #[serde(default)]
  pub amount_shipping: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Customer id.
  #[serde(default)]
  pub customer: Option<String>,
  /// Invoice id.
  #[serde(default)]
  pub invoice: Option<String>,
  /// Line items, when expanded.
  #[serde(default)]
  pub lines: Option<ListResponse<CreditNoteLineItem>>,
  /// Memo shown to the customer.
  #[serde(default)]
  pub memo: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Credit note number.
  #[serde(default)]
  pub number: Option<String>,
  /// Out-of-band amount in cents.
  #[serde(default)]
  pub out_of_band_amount: i64,
  /// Credit note PDF URL.
  #[serde(default)]
  pub pdf: Option<String>,
  /// Amount credited post-payment in cents.
  #[serde(default)]
  pub post_payment_amount: i64,
  /// Amount credited pre-payment in cents.
  #[serde(default)]
  pub pre_payment_amount: i64,
  /// Reason (`duplicate`, `fraudulent`, `order_change`, `product_unsatisfactory`).
  #[serde(default)]
  pub reason: Option<String>,
  /// Refunds issued for the credit note.
  #[serde(default)]
  pub refunds: Vec<Value>,
  /// Status (`issued` / `void`).
  #[serde(default)]
  pub status: String,
  /// Subtotal in cents.
  #[serde(default)]
  pub subtotal: i64,
  /// Total in cents.
  #[serde(default)]
  pub total: i64,
  /// Tax amounts.
  #[serde(default)]
  pub total_taxes: Vec<Value>,
  /// Credit note type (`pre_payment` / `post_payment` / `mixed`).
  #[serde(default, rename = "type")]
  pub credit_note_type: String,
  /// Discount amount in cents.
  #[serde(default)]
  pub discount_amount: i64,
  /// Effective time (unix seconds).
  #[serde(default)]
  pub effective_at: Option<i64>,
  /// Void time (unix seconds).
  #[serde(default)]
  pub voided_at: Option<i64>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// One line of a [`CreditNote`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CreditNoteLineItem {
  /// Line item id (`cnli_...`).
  #[serde(default)]
  pub id: String,
  /// Always `credit_note_line_item`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Discount amount in cents.
  #[serde(default)]
  pub discount_amount: i64,
  /// Invoice line item id.
  #[serde(default)]
  pub invoice_line_item: Option<String>,
  /// Quantity.
  #[serde(default)]
  pub quantity: i64,
  /// Tax rates.
  #[serde(default)]
  pub tax_rates: Vec<Value>,
  /// Taxes.
  #[serde(default)]
  pub taxes: Vec<Value>,
  /// Line type (`invoice_line_item` / `custom_line_item`).
  #[serde(default, rename = "type")]
  pub line_type: String,
  /// Unit amount in cents.
  #[serde(default)]
  pub unit_amount: Option<i64>,
  /// Decimal unit amount.
  #[serde(default)]
  pub unit_amount_decimal: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

fn flattened_query(params: &Value) -> Result<Vec<(String, String)>> {
  flatten_value(params)
}

impl StripeClient {
  /// `POST /v1/credit_notes` — create a credit note for an invoice.
  ///
  /// Required parameter: `invoice`. Optional `amount`, `credit_amount`,
  /// `refund_amount`, `lines`, `memo`, `reason`, `metadata`.
  pub async fn create_credit_note(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<CreditNote> {
    let has_invoice = params
      .get("invoice")
      .and_then(Value::as_str)
      .is_some_and(|value| !value.trim().is_empty());
    if !has_invoice {
      return Err(Error::invalid_param(
        "missing required Stripe parameter `invoice`",
      ));
    }
    self.post_form("/v1/credit_notes", params, idempotency_key).await
  }

  /// `GET /v1/credit_notes/{id}` — retrieve a credit note.
  pub async fn retrieve_credit_note(&self, id: &str) -> Result<CreditNote> {
    require_non_empty(id, "credit note id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/credit_notes/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/credit_notes/{id}` — update a credit note's memo or metadata.
  pub async fn update_credit_note(&self, id: &str, params: &Value) -> Result<CreditNote> {
    require_non_empty(id, "credit note id")?;
    self
      .post_form(
        &format!("/v1/credit_notes/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `POST /v1/credit_notes/{id}/void` — void a credit note.
  pub async fn void_credit_note(&self, id: &str) -> Result<CreditNote> {
    require_non_empty(id, "credit note id")?;
    self
      .post_form(
        &format!("/v1/credit_notes/{}/void", urlencoding_encode(id)),
        &serde_json::json!({}),
        None,
      )
      .await
  }

  /// `GET /v1/credit_notes` — list credit notes, optionally filtered by
  /// customer or invoice.
  pub async fn list_credit_notes(
    &self,
    customer: Option<&str>,
    invoice: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<CreditNote>> {
    let mut params = Vec::new();
    if let Some(customer) = customer.map(str::trim).filter(|value| !value.is_empty()) {
      params.push(("customer", customer.to_string()));
    }
    if let Some(invoice) = invoice.map(str::trim).filter(|value| !value.is_empty()) {
      params.push(("invoice", invoice.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/credit_notes", &params).await
  }

  /// `GET /v1/credit_notes/{id}/lines` — list a credit note's line items.
  pub async fn list_credit_note_lines(
    &self,
    credit_note_id: &str,
    limit: Option<i64>,
  ) -> Result<ListResponse<CreditNoteLineItem>> {
    require_non_empty(credit_note_id, "credit note id")?;
    let mut params = Vec::new();
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self
      .get_query(
        &format!("/v1/credit_notes/{}/lines", urlencoding_encode(credit_note_id)),
        &params,
      )
      .await
  }

  /// `GET /v1/credit_notes/preview` — preview a credit note without creating
  /// it.
  ///
  /// Required parameter: `invoice`.
  pub async fn preview_credit_note(&self, params: &Value) -> Result<CreditNote> {
    let has_invoice = params
      .get("invoice")
      .and_then(Value::as_str)
      .is_some_and(|value| !value.trim().is_empty());
    if !has_invoice {
      return Err(Error::invalid_param(
        "missing required Stripe parameter `invoice`",
      ));
    }
    let fields = flattened_query(params)?;
    let query: Vec<(&str, String)> = fields
      .iter()
      .map(|(key, value)| (key.as_str(), value.clone()))
      .collect();
    self.get_query("/v1/credit_notes/preview", &query).await
  }

  /// `GET /v1/credit_notes/preview/lines` — preview a credit note's line
  /// items.
  ///
  /// Required parameter: `invoice`.
  pub async fn preview_credit_note_lines(
    &self,
    params: &Value,
    limit: Option<i64>,
  ) -> Result<ListResponse<CreditNoteLineItem>> {
    let has_invoice = params
      .get("invoice")
      .and_then(Value::as_str)
      .is_some_and(|value| !value.trim().is_empty());
    if !has_invoice {
      return Err(Error::invalid_param(
        "missing required Stripe parameter `invoice`",
      ));
    }
    let fields = flattened_query(params)?;
    let mut query: Vec<(&str, String)> = fields
      .iter()
      .map(|(key, value)| (key.as_str(), value.clone()))
      .collect();
    if let Some(limit) = limit {
      query.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/credit_notes/preview/lines", &query).await
  }
}
