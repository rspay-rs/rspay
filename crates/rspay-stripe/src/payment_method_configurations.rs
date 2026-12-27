//! Stripe Payment Method Configurations: which payment methods are offered in
//! the Stripe Dashboard, PaymentIntents, Checkout and Payment Links.
//!
//! A configuration stores one entry per payment method (`card`, `alipay`,
//! `wechat_pay`, `sepa_debit`, ...). Entries are preserved in
//! [`PaymentMethodConfiguration::methods`] as raw JSON values so new payment
//! methods work without a crate update.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::Result;

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode};
use crate::models::ListResponse;

/// A Stripe Payment Method Configuration (`pmc_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentMethodConfiguration {
  /// Configuration id (`pmc_...`).
  #[serde(default)]
  pub id: String,
  /// Always `payment_method_configuration`.
  #[serde(default)]
  pub object: String,
  /// Display name.
  #[serde(default)]
  pub name: Option<String>,
  /// Whether the configuration is active.
  #[serde(default)]
  pub active: bool,
  /// Whether this is the account's default configuration.
  #[serde(default)]
  pub is_default: bool,
  /// Application id (for Connect platforms).
  #[serde(default)]
  pub application: Option<String>,
  /// Parent configuration id.
  #[serde(default)]
  pub parent: Option<String>,
  /// Payment-method-specific configuration keyed by payment method type
  /// (`card`, `alipay`, `wechat_pay`, ...).
  #[serde(default, flatten)]
  pub methods: BTreeMap<String, Value>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

impl StripeClient {
  /// `POST /v1/payment_method_configurations` — create a payment method
  /// configuration.
  ///
  /// Parameters are payment method keys such as `card[display_preference][preference]`,
  /// `alipay[display_preference][preference]`, plus optional `name`.
  pub async fn create_payment_method_configuration(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<PaymentMethodConfiguration> {
    self
      .post_form("/v1/payment_method_configurations", params, idempotency_key)
      .await
  }

  /// `GET /v1/payment_method_configurations/{id}` — retrieve a payment method
  /// configuration.
  pub async fn retrieve_payment_method_configuration(&self, id: &str) -> Result<PaymentMethodConfiguration> {
    require_non_empty(id, "payment method configuration id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/payment_method_configurations/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/payment_method_configurations/{id}` — update a payment method
  /// configuration.
  pub async fn update_payment_method_configuration(
    &self,
    id: &str,
    params: &Value,
  ) -> Result<PaymentMethodConfiguration> {
    require_non_empty(id, "payment method configuration id")?;
    self
      .post_form(
        &format!("/v1/payment_method_configurations/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/payment_method_configurations` — list payment method
  /// configurations, optionally filtered by active state or application.
  pub async fn list_payment_method_configurations(
    &self,
    active: Option<bool>,
    application: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<PaymentMethodConfiguration>> {
    let mut params = Vec::new();
    if let Some(active) = active {
      params.push(("active", active.to_string()));
    }
    if let Some(application) = application.map(str::trim).filter(|value| !value.is_empty()) {
      params.push(("application", application.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/payment_method_configurations", &params).await
  }
}
