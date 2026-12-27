//! Stripe Mandates: records of customer authorization for off-session or
//! recurring charges (SEPA Direct Debit, Bacs Direct Debit, US bank accounts,
//! card mandates, ...).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::Result;

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode};

/// A Stripe Mandate (`mandate_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Mandate {
  /// Mandate id (`mandate_...`).
  #[serde(default)]
  pub id: String,
  /// Always `mandate`.
  #[serde(default)]
  pub object: String,
  /// Status (`active`, `inactive`, `pending`).
  #[serde(default)]
  pub status: String,
  /// Mandate type (`multi_use` / `single_use`).
  #[serde(default, rename = "type")]
  pub mandate_type: String,
  /// Payment method id the mandate applies to.
  #[serde(default)]
  pub payment_method: Option<String>,
  /// Payment-method-specific mandate details.
  #[serde(default)]
  pub payment_method_details: Option<Value>,
  /// Customer acceptance details.
  #[serde(default)]
  pub customer_acceptance: Option<Value>,
  /// Multi-use mandate details.
  #[serde(default)]
  pub multi_use: Option<Value>,
  /// Single-use mandate details.
  #[serde(default)]
  pub single_use: Option<Value>,
  /// Account id the mandate is on behalf of.
  #[serde(default)]
  pub on_behalf_of: Option<String>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

impl StripeClient {
  /// `GET /v1/mandates/{id}` — retrieve a mandate.
  pub async fn retrieve_mandate(&self, id: &str) -> Result<Mandate> {
    require_non_empty(id, "mandate id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/mandates/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }
}
