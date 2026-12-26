//! Stripe Disputes (chargebacks): evidence submission and dispute closing.
//!
//! Disputes are created by the card issuer and can be contested by submitting
//! evidence (`POST /v1/disputes/{id}` with `evidence[...]` fields and
//! `submit = true`) before the `evidence_details.due_by` deadline. Dispute
//! evidence files are uploaded with [`crate::StripeClient::create_file`] and
//! referenced by file id (`file_...`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::Result;

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode};
use crate::models::ListResponse;

/// A Stripe Dispute (`dp_...` or `du_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Dispute {
  /// Dispute id.
  #[serde(default)]
  pub id: String,
  /// Always `dispute`.
  #[serde(default)]
  pub object: String,
  /// Disputed amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Charge id.
  #[serde(default)]
  pub charge: Option<String>,
  /// PaymentIntent id.
  #[serde(default)]
  pub payment_intent: Option<String>,
  /// Reason (`fraudulent`, `product_not_received`, `duplicate`, ...).
  #[serde(default)]
  pub reason: String,
  /// Status (`warning_needs_response`, `needs_response`, `under_review`,
  /// `won`, `lost`, ...).
  #[serde(default)]
  pub status: String,
  /// Whether the charge is still refundable.
  #[serde(default)]
  pub is_charge_refundable: bool,
  /// Submitted evidence.
  #[serde(default)]
  pub evidence: Option<DisputeEvidence>,
  /// Evidence submission deadlines and counters.
  #[serde(default)]
  pub evidence_details: Option<DisputeEvidenceDetails>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// `evidence` of a [`Dispute`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DisputeEvidence {
  /// Access activity log text.
  #[serde(default)]
  pub access_activity_log: Option<String>,
  /// Billing address.
  #[serde(default)]
  pub billing_address: Option<String>,
  /// Cancellation policy text.
  #[serde(default)]
  pub cancellation_policy: Option<String>,
  /// Cancellation policy disclosure.
  #[serde(default)]
  pub cancellation_policy_disclosure: Option<String>,
  /// Cancellation rebuttal.
  #[serde(default)]
  pub cancellation_rebuttal: Option<String>,
  /// Customer communication file id.
  #[serde(default)]
  pub customer_communication: Option<String>,
  /// Customer email address.
  #[serde(default)]
  pub customer_email_address: Option<String>,
  /// Customer name.
  #[serde(default)]
  pub customer_name: Option<String>,
  /// Customer purchase IP.
  #[serde(default)]
  pub customer_purchase_ip: Option<String>,
  /// Customer signature file id.
  #[serde(default)]
  pub customer_signature: Option<String>,
  /// Duplicate charge documentation file id.
  #[serde(default)]
  pub duplicate_charge_documentation: Option<String>,
  /// Duplicate charge explanation.
  #[serde(default)]
  pub duplicate_charge_explanation: Option<String>,
  /// Duplicate charge id.
  #[serde(default)]
  pub duplicate_charge_id: Option<String>,
  /// Product description.
  #[serde(default)]
  pub product_description: Option<String>,
  /// Receipt file id.
  #[serde(default)]
  pub receipt: Option<String>,
  /// Refund policy text.
  #[serde(default)]
  pub refund_policy: Option<String>,
  /// Refund policy disclosure.
  #[serde(default)]
  pub refund_policy_disclosure: Option<String>,
  /// Refund refusal explanation.
  #[serde(default)]
  pub refund_refusal_explanation: Option<String>,
  /// Service date.
  #[serde(default)]
  pub service_date: Option<String>,
  /// Service documentation file id.
  #[serde(default)]
  pub service_documentation: Option<String>,
  /// Shipping address.
  #[serde(default)]
  pub shipping_address: Option<String>,
  /// Shipping carrier.
  #[serde(default)]
  pub shipping_carrier: Option<String>,
  /// Shipping date.
  #[serde(default)]
  pub shipping_date: Option<String>,
  /// Shipping documentation file id.
  #[serde(default)]
  pub shipping_documentation: Option<String>,
  /// Shipping tracking number.
  #[serde(default)]
  pub shipping_tracking_number: Option<String>,
  /// Uncategorized file id.
  #[serde(default)]
  pub uncategorized_file: Option<String>,
  /// Uncategorized text.
  #[serde(default)]
  pub uncategorized_text: Option<String>,
  /// Enhanced evidence, when available.
  #[serde(default)]
  pub enhanced_evidence: Option<Value>,
}

/// `evidence_details` of a [`Dispute`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DisputeEvidenceDetails {
  /// Evidence submission deadline (unix seconds).
  #[serde(default)]
  pub due_by: Option<i64>,
  /// Whether evidence has been submitted.
  #[serde(default)]
  pub has_evidence: bool,
  /// Whether the deadline has passed.
  #[serde(default)]
  pub past_due: bool,
  /// Number of evidence submission attempts.
  #[serde(default)]
  pub submission_count: i64,
  /// Enhanced eligibility details.
  #[serde(default)]
  pub enhanced_eligibility: Option<Value>,
}

impl StripeClient {
  /// `GET /v1/disputes/{id}` — retrieve a dispute.
  pub async fn retrieve_dispute(&self, id: &str) -> Result<Dispute> {
    require_non_empty(id, "dispute id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/disputes/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/disputes` — list disputes, optionally filtered by charge or
  /// PaymentIntent.
  pub async fn list_disputes(
    &self,
    charge: Option<&str>,
    payment_intent: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<Dispute>> {
    let mut params = Vec::new();
    if let Some(charge) = charge.map(str::trim).filter(|value| !value.is_empty()) {
      params.push(("charge", charge.to_string()));
    }
    if let Some(payment_intent) = payment_intent.map(str::trim).filter(|value| !value.is_empty()) {
      params.push(("payment_intent", payment_intent.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/disputes", &params).await
  }

  /// `POST /v1/disputes/{id}` — update a dispute, typically submitting
  /// evidence (`evidence[...]` fields and `submit = true`).
  pub async fn update_dispute(&self, id: &str, params: &Value) -> Result<Dispute> {
    require_non_empty(id, "dispute id")?;
    self
      .post_form(&format!("/v1/disputes/{}", urlencoding_encode(id)), params, None)
      .await
  }

  /// `POST /v1/disputes/{id}/close` — close a dispute.
  pub async fn close_dispute(&self, id: &str) -> Result<Dispute> {
    require_non_empty(id, "dispute id")?;
    self
      .post_form(
        &format!("/v1/disputes/{}/close", urlencoding_encode(id)),
        &serde_json::json!({}),
        None,
      )
      .await
  }

  /// `GET /v1/charges/{charge_id}/dispute` — retrieve the dispute for a charge.
  pub async fn retrieve_charge_dispute(&self, charge_id: &str) -> Result<Dispute> {
    require_non_empty(charge_id, "charge id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/charges/{}/dispute", urlencoding_encode(charge_id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/charges/{charge_id}/dispute` — update the dispute for a charge.
  pub async fn update_charge_dispute(&self, charge_id: &str, params: &Value) -> Result<Dispute> {
    require_non_empty(charge_id, "charge id")?;
    self
      .post_form(
        &format!("/v1/charges/{}/dispute", urlencoding_encode(charge_id)),
        params,
        None,
      )
      .await
  }

  /// `POST /v1/charges/{charge_id}/dispute/close` — close the dispute for a
  /// charge.
  pub async fn close_charge_dispute(&self, charge_id: &str) -> Result<Dispute> {
    require_non_empty(charge_id, "charge id")?;
    self
      .post_form(
        &format!("/v1/charges/{}/dispute/close", urlencoding_encode(charge_id)),
        &serde_json::json!({}),
        None,
      )
      .await
  }
}
