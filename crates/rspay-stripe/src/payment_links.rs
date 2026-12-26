//! Stripe Payment Links: shareable, hosted checkout URLs.
//!
//! A payment link is created with `line_items` (inline `price_data` or
//! existing `price` ids) and returns a `url` that can be shared or rendered as
//! a QR code. Links support both one-time payments and subscriptions
//! (`subscription_data`) and can be deactivated by setting `active = false`.
//!
//! ```no_run
//! use rspay_stripe::{StripeClient, StripeConfig};
//! use serde_json::json;
//!
//! # async fn demo() -> rspay_core::Result<()> {
//! let client = StripeClient::new(StripeConfig::new("sk_test_...")?)?;
//! let link = client
//!   .create_payment_link(
//!     &json!({
//!       "line_items": [{
//!         "price_data": { "currency": "usd", "product_data": { "name": "Pro plan" }, "unit_amount": 2000 },
//!         "quantity": 1
//!       }]
//!     }),
//!     None,
//!   )
//!   .await?;
//! println!("{}", link.url);
//! # Ok(())
//! # }
//! ```

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::{Error, Result};

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode};
use crate::models::{ListResponse, Price};

/// A Stripe Payment Link (`plink_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentLink {
  /// Payment link id (`plink_...`).
  #[serde(default)]
  pub id: String,
  /// Always `payment_link`.
  #[serde(default)]
  pub object: String,
  /// Whether the link can still be used for new payments.
  #[serde(default)]
  pub active: bool,
  /// Hosted payment link URL.
  #[serde(default)]
  pub url: String,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Payment method types enabled for the link.
  #[serde(default)]
  pub payment_method_types: Vec<String>,
  /// Whether promotion codes are accepted.
  #[serde(default)]
  pub allow_promotion_codes: Option<bool>,
  /// Billing address collection setting (`auto` / `required`).
  #[serde(default)]
  pub billing_address_collection: Option<String>,
  /// Customer creation setting (`always` / `if_required`).
  #[serde(default)]
  pub customer_creation: Option<String>,
  /// Action taken after checkout completes.
  #[serde(default)]
  pub after_completion: Option<Value>,
  /// Subscription settings for subscription-mode links.
  #[serde(default)]
  pub subscription_data: Option<Value>,
  /// PaymentIntent settings for payment-mode links.
  #[serde(default)]
  pub payment_intent_data: Option<Value>,
  /// Line items, when expanded.
  #[serde(default)]
  pub line_items: Option<ListResponse<PaymentLinkLineItem>>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// One line item of a [`PaymentLink`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentLinkLineItem {
  /// Line item id.
  #[serde(default)]
  pub id: String,
  /// Always `item`.
  #[serde(default)]
  pub object: String,
  /// Total discount in cents.
  #[serde(default)]
  pub amount_discount: i64,
  /// Subtotal in cents.
  #[serde(default)]
  pub amount_subtotal: i64,
  /// Tax in cents.
  #[serde(default)]
  pub amount_tax: i64,
  /// Total in cents.
  #[serde(default)]
  pub amount_total: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Quantity.
  #[serde(default)]
  pub quantity: Option<i64>,
  /// Price.
  #[serde(default)]
  pub price: Option<Price>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
}

impl StripeClient {
  /// `POST /v1/payment_links` — create a payment link.
  ///
  /// Required parameter: `line_items` (a non-empty array).
  pub async fn create_payment_link(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<PaymentLink> {
    let has_line_items = params
      .get("line_items")
      .and_then(Value::as_array)
      .is_some_and(|items| !items.is_empty());
    if !has_line_items {
      return Err(Error::invalid_param(
        "missing required Stripe parameter `line_items`",
      ));
    }
    self.post_form("/v1/payment_links", params, idempotency_key).await
  }

  /// `GET /v1/payment_links/{id}` — retrieve a payment link.
  pub async fn retrieve_payment_link(&self, id: &str) -> Result<PaymentLink> {
    require_non_empty(id, "payment link id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/payment_links/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/payment_links/{id}` — update a payment link (e.g. set
  /// `active = false` to deactivate it).
  pub async fn update_payment_link(&self, id: &str, params: &Value) -> Result<PaymentLink> {
    require_non_empty(id, "payment link id")?;
    self
      .post_form(
        &format!("/v1/payment_links/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/payment_links` — list payment links, optionally filtered by
  /// active state.
  pub async fn list_payment_links(
    &self,
    active: Option<bool>,
    limit: Option<i64>,
  ) -> Result<ListResponse<PaymentLink>> {
    let mut params = Vec::new();
    if let Some(active) = active {
      params.push(("active", active.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/payment_links", &params).await
  }

  /// `GET /v1/payment_links/{id}/line_items` — list a payment link's line
  /// items.
  pub async fn list_payment_link_line_items(
    &self,
    id: &str,
    limit: Option<i64>,
  ) -> Result<ListResponse<PaymentLinkLineItem>> {
    require_non_empty(id, "payment link id")?;
    let mut params = Vec::new();
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self
      .get_query(
        &format!("/v1/payment_links/{}/line_items", urlencoding_encode(id)),
        &params,
      )
      .await
  }
}
