//! Stripe Payment Methods: saved cards and other payment instruments.
//!
//! Payment methods can be created directly (`POST /v1/payment_methods`, usually
//! with test keys or server-side tokenized details), attached to a customer
//! (`POST /v1/payment_methods/{id}/attach`) and detached again. Attached
//! payment methods can be used for subscriptions, invoices and off-session
//! PaymentIntent confirmation.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::Result;

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode};
use crate::models::ListResponse;

/// A Stripe PaymentMethod (`pm_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentMethod {
  /// Payment method id (`pm_...`).
  #[serde(default)]
  pub id: String,
  /// Always `payment_method`.
  #[serde(default)]
  pub object: String,
  /// Payment method type (`card`, `alipay`, `wechat_pay`, `us_bank_account`, ...).
  #[serde(default, rename = "type")]
  pub method_type: String,
  /// Customer id the payment method is attached to.
  #[serde(default)]
  pub customer: Option<String>,
  /// Billing details.
  #[serde(default)]
  pub billing_details: Option<PaymentMethodBillingDetails>,
  /// Card details (when `type == "card"`).
  #[serde(default)]
  pub card: Option<PaymentMethodCard>,
  /// Whether the payment method can be redisplayed (`always` / `limited` /
  /// `unspecified`).
  #[serde(default)]
  pub allow_redisplay: Option<String>,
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

/// `billing_details` of a [`PaymentMethod`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentMethodBillingDetails {
  /// Address.
  #[serde(default)]
  pub address: Option<Value>,
  /// Email.
  #[serde(default)]
  pub email: Option<String>,
  /// Name.
  #[serde(default)]
  pub name: Option<String>,
  /// Phone.
  #[serde(default)]
  pub phone: Option<String>,
  /// Tax id.
  #[serde(default)]
  pub tax_id: Option<String>,
}

/// `card` of a [`PaymentMethod`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentMethodCard {
  /// Card brand (`visa`, `mastercard`, ...).
  #[serde(default)]
  pub brand: String,
  /// Country.
  #[serde(default)]
  pub country: Option<String>,
  /// Display brand.
  #[serde(default)]
  pub display_brand: Option<String>,
  /// Expiry month.
  #[serde(default)]
  pub exp_month: i64,
  /// Expiry year.
  #[serde(default)]
  pub exp_year: i64,
  /// Fingerprint.
  #[serde(default)]
  pub fingerprint: Option<String>,
  /// Funding (`credit` / `debit` / `prepaid`).
  #[serde(default)]
  pub funding: Option<String>,
  /// Last four digits.
  #[serde(default)]
  pub last4: String,
  /// Digital wallet details, when the card is tokenized by a wallet.
  #[serde(default)]
  pub wallet: Option<Value>,
}

impl StripeClient {
  /// `POST /v1/payment_methods` — create a payment method.
  ///
  /// `params` must include `type` (e.g. `card`) and the type-specific details
  /// (e.g. `card[number]`, `card[exp_month]`, `card[exp_year]`,
  /// `card[cvc]`).
  pub async fn create_payment_method(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<PaymentMethod> {
    self
      .post_form("/v1/payment_methods", params, idempotency_key)
      .await
  }

  /// `GET /v1/payment_methods/{id}` — retrieve a payment method.
  pub async fn retrieve_payment_method(&self, id: &str) -> Result<PaymentMethod> {
    require_non_empty(id, "payment method id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/payment_methods/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/payment_methods/{id}` — update a payment method's billing
  /// details or metadata.
  pub async fn update_payment_method(&self, id: &str, params: &Value) -> Result<PaymentMethod> {
    require_non_empty(id, "payment method id")?;
    self
      .post_form(
        &format!("/v1/payment_methods/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/payment_methods` — list a customer's payment methods, optionally
  /// filtered by type.
  pub async fn list_payment_methods(
    &self,
    customer: Option<&str>,
    method_type: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<PaymentMethod>> {
    let mut params = Vec::new();
    if let Some(customer) = customer.map(str::trim).filter(|value| !value.is_empty()) {
      params.push(("customer", customer.to_string()));
    }
    if let Some(method_type) = method_type.map(str::trim).filter(|value| !value.is_empty()) {
      params.push(("type", method_type.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/payment_methods", &params).await
  }

  /// `POST /v1/payment_methods/{id}/attach` — attach a payment method to a
  /// customer.
  pub async fn attach_payment_method(&self, id: &str, customer: &str) -> Result<PaymentMethod> {
    require_non_empty(id, "payment method id")?;
    require_non_empty(customer, "customer id")?;
    self
      .post_form(
        &format!("/v1/payment_methods/{}/attach", urlencoding_encode(id)),
        &serde_json::json!({"customer": customer}),
        None,
      )
      .await
  }

  /// `POST /v1/payment_methods/{id}/detach` — detach a payment method from
  /// its customer.
  pub async fn detach_payment_method(&self, id: &str) -> Result<PaymentMethod> {
    require_non_empty(id, "payment method id")?;
    self
      .post_form(
        &format!("/v1/payment_methods/{}/detach", urlencoding_encode(id)),
        &serde_json::json!({}),
        None,
      )
      .await
  }
}
