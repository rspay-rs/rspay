//! Stripe Charges (legacy payment objects) and charge-level refunds.
//!
//! Charges (`ch_...`) are the lower-level payment object behind
//! PaymentIntents. They remain useful for inspecting card details, capturing
//! authorized charges, searching charges and creating refunds directly from a
//! charge. New integrations should prefer PaymentIntents.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::{Error, Result};

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode};
use crate::models::{ListResponse, Refund};

/// A Stripe Charge (`ch_...`).
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Charge {
  /// Charge id (`ch_...`).
  #[serde(default)]
  pub id: String,
  /// Always `charge`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Amount captured in cents.
  #[serde(default)]
  pub amount_captured: i64,
  /// Amount refunded in cents.
  #[serde(default)]
  pub amount_refunded: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Status: `succeeded`, `pending` or `failed`.
  #[serde(default)]
  pub status: String,
  /// Whether the charge succeeded.
  #[serde(default)]
  pub paid: bool,
  /// Whether the charge has been captured.
  #[serde(default)]
  pub captured: bool,
  /// Whether the charge has been refunded.
  #[serde(default)]
  pub refunded: bool,
  /// Whether the charge is disputed.
  #[serde(default)]
  pub disputed: bool,
  /// Customer id.
  #[serde(default)]
  pub customer: Option<String>,
  /// PaymentIntent id.
  #[serde(default)]
  pub payment_intent: Option<String>,
  /// Payment method id.
  #[serde(default)]
  pub payment_method: Option<String>,
  /// Balance transaction id.
  #[serde(default)]
  pub balance_transaction: Option<String>,
  /// Receipt email.
  #[serde(default)]
  pub receipt_email: Option<String>,
  /// Hosted receipt URL.
  #[serde(default)]
  pub receipt_url: Option<String>,
  /// Failure code for failed charges.
  #[serde(default)]
  pub failure_code: Option<String>,
  /// Failure message for failed charges.
  #[serde(default)]
  pub failure_message: Option<String>,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Statement descriptor.
  #[serde(default)]
  pub statement_descriptor: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Refunds, when expanded.
  #[serde(default)]
  pub refunds: Option<ListResponse<Refund>>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

impl StripeClient {
  /// `POST /v1/charges` — create a charge.
  ///
  /// Required parameters: `amount`, `currency` and a payment source
  /// (`source`, `card` or `customer`).
  pub async fn create_charge(&self, params: &Value, idempotency_key: Option<&str>) -> Result<Charge> {
    for field in ["amount", "currency"] {
      if params.get(field).is_none_or(Value::is_null) {
        return Err(Error::invalid_param(format!(
          "missing required Stripe parameter `{field}`"
        )));
      }
    }
    let has_source = ["source", "card", "customer", "payment_method"]
      .iter()
      .any(|field| params.get(*field).is_some_and(|value| !value.is_null()));
    if !has_source {
      return Err(Error::invalid_param(
        "missing required Stripe payment source (`source`, `card` or `customer`)",
      ));
    }
    self.post_form("/v1/charges", params, idempotency_key).await
  }

  /// `GET /v1/charges/{id}` — retrieve a charge.
  pub async fn retrieve_charge(&self, id: &str) -> Result<Charge> {
    require_non_empty(id, "charge id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/charges/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/charges/{id}` — update a charge's description, metadata or
  /// receipt email.
  pub async fn update_charge(&self, id: &str, params: &Value) -> Result<Charge> {
    require_non_empty(id, "charge id")?;
    self
      .post_form(&format!("/v1/charges/{}", urlencoding_encode(id)), params, None)
      .await
  }

  /// `POST /v1/charges/{id}/capture` — capture an uncaptured charge.
  pub async fn capture_charge(&self, id: &str, params: &Value) -> Result<Charge> {
    require_non_empty(id, "charge id")?;
    self
      .post_form(
        &format!("/v1/charges/{}/capture", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/charges` — list charges, optionally filtered by customer or
  /// PaymentIntent.
  pub async fn list_charges(
    &self,
    customer: Option<&str>,
    payment_intent: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<Charge>> {
    let mut params = Vec::new();
    if let Some(customer) = customer.map(str::trim).filter(|value| !value.is_empty()) {
      params.push(("customer", customer.to_string()));
    }
    if let Some(payment_intent) = payment_intent.map(str::trim).filter(|value| !value.is_empty()) {
      params.push(("payment_intent", payment_intent.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/charges", &params).await
  }

  /// `GET /v1/charges/search` — search charges with Stripe's search query
  /// syntax (e.g. `status:'succeeded'`).
  pub async fn search_charges(&self, query: &str, limit: Option<i64>) -> Result<ListResponse<Charge>> {
    require_non_empty(query, "query")?;
    let mut params = vec![("query", query.to_string())];
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/charges/search", &params).await
  }

  /// `POST /v1/charges/{id}/refund` — create a refund for a charge (legacy
  /// charge-scoped endpoint).
  pub async fn create_charge_refund(
    &self,
    charge_id: &str,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<Refund> {
    require_non_empty(charge_id, "charge id")?;
    self
      .post_form(
        &format!("/v1/charges/{}/refund", urlencoding_encode(charge_id)),
        params,
        idempotency_key,
      )
      .await
  }

  /// `GET /v1/charges/{id}/refunds` — list a charge's refunds.
  pub async fn list_charge_refunds(
    &self,
    charge_id: &str,
    limit: Option<i64>,
  ) -> Result<ListResponse<Refund>> {
    require_non_empty(charge_id, "charge id")?;
    let mut params = Vec::new();
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self
      .get_query(
        &format!("/v1/charges/{}/refunds", urlencoding_encode(charge_id)),
        &params,
      )
      .await
  }

  /// `GET /v1/charges/{charge_id}/refunds/{refund_id}` — retrieve a charge
  /// refund.
  pub async fn retrieve_charge_refund(&self, charge_id: &str, refund_id: &str) -> Result<Refund> {
    require_non_empty(charge_id, "charge id")?;
    require_non_empty(refund_id, "refund id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!(
          "/v1/charges/{}/refunds/{}",
          urlencoding_encode(charge_id),
          urlencoding_encode(refund_id)
        ),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/charges/{charge_id}/refunds/{refund_id}` — update a charge
  /// refund's metadata.
  pub async fn update_charge_refund(
    &self,
    charge_id: &str,
    refund_id: &str,
    params: &Value,
  ) -> Result<Refund> {
    require_non_empty(charge_id, "charge id")?;
    require_non_empty(refund_id, "refund id")?;
    self
      .post_form(
        &format!(
          "/v1/charges/{}/refunds/{}",
          urlencoding_encode(charge_id),
          urlencoding_encode(refund_id)
        ),
        params,
        None,
      )
      .await
  }
}
