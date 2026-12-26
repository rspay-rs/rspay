//! Stripe Tax: tax calculations, tax transactions, tax rates and settings.
//!
//! Tax calculations compute the tax for a cart before payment
//! (`POST /v1/tax/calculations`). After payment the calculation is recorded
//! as a tax transaction (`POST /v1/tax/transactions/create_from_calculation`),
//! optionally reversed with `create_reversal`. Tax rates and registrations
//! configure the underlying tax behaviour.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::{Error, Result};

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode};
use crate::models::ListResponse;

fn validate_required(params: &Value, fields: &[&str]) -> Result<()> {
  for field in fields {
    let present = params
      .get(*field)
      .is_some_and(|value| !value.is_null() && value.as_str() != Some(""));
    if !present {
      return Err(Error::invalid_param(format!(
        "missing required Stripe parameter `{field}`"
      )));
    }
  }
  Ok(())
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

/// A Stripe Tax calculation (`taxcalc_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaxCalculation {
  /// Calculation id (`taxcalc_...`).
  #[serde(default)]
  pub id: String,
  /// Always `tax.calculation`.
  #[serde(default)]
  pub object: String,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Total amount in cents (excluding tax when `tax_amount_exclusive` is
  /// used).
  #[serde(default)]
  pub amount_total: i64,
  /// Tax amount added on top of the line items.
  #[serde(default)]
  pub tax_amount_exclusive: i64,
  /// Tax amount already included in the line items.
  #[serde(default)]
  pub tax_amount_inclusive: i64,
  /// Customer id.
  #[serde(default)]
  pub customer: Option<String>,
  /// Customer address details used for the calculation.
  #[serde(default)]
  pub customer_details: Option<Value>,
  /// Calculation expiration time (unix seconds).
  #[serde(default)]
  pub expires_at: Option<i64>,
  /// Line items, when expanded.
  #[serde(default)]
  pub line_items: Option<ListResponse<TaxCalculationLineItem>>,
  /// Shipping cost details.
  #[serde(default)]
  pub shipping_cost: Option<Value>,
  /// Tax breakdown by jurisdiction.
  #[serde(default)]
  pub tax_breakdown: Vec<Value>,
  /// Tax date (unix seconds).
  #[serde(default)]
  pub tax_date: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// One line item of a [`TaxCalculation`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaxCalculationLineItem {
  /// Line item id.
  #[serde(default)]
  pub id: String,
  /// Always `tax.calculation_line_item`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Tax amount in cents.
  #[serde(default)]
  pub amount_tax: i64,
  /// Product id.
  #[serde(default)]
  pub product: Option<String>,
  /// Quantity.
  #[serde(default)]
  pub quantity: i64,
  /// Reference.
  #[serde(default)]
  pub reference: Option<String>,
  /// Tax behavior (`exclusive` / `inclusive`).
  #[serde(default)]
  pub tax_behavior: Option<String>,
  /// Tax code.
  #[serde(default)]
  pub tax_code: Option<String>,
  /// Tax breakdown by jurisdiction.
  #[serde(default)]
  pub tax_breakdown: Vec<Value>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Tax transaction (`tax_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaxTransaction {
  /// Transaction id.
  #[serde(default)]
  pub id: String,
  /// Always `tax.transaction`.
  #[serde(default)]
  pub object: String,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Customer id.
  #[serde(default)]
  pub customer: Option<String>,
  /// Customer address details.
  #[serde(default)]
  pub customer_details: Option<Value>,
  /// Line items, when expanded.
  #[serde(default)]
  pub line_items: Option<ListResponse<TaxTransactionLineItem>>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Posting time (unix seconds).
  #[serde(default)]
  pub posted_at: Option<i64>,
  /// Merchant reference.
  #[serde(default)]
  pub reference: String,
  /// Reversal details for reversal transactions.
  #[serde(default)]
  pub reversal: Option<Value>,
  /// Shipping cost details.
  #[serde(default)]
  pub shipping_cost: Option<Value>,
  /// Tax date (unix seconds).
  #[serde(default)]
  pub tax_date: Option<i64>,
  /// Transaction type (`transaction` / `reversal`).
  #[serde(default, rename = "type")]
  pub transaction_type: String,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// One line item of a [`TaxTransaction`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaxTransactionLineItem {
  /// Line item id.
  #[serde(default)]
  pub id: String,
  /// Always `tax.transaction_line_item`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Tax amount in cents.
  #[serde(default)]
  pub amount_tax: i64,
  /// Product id.
  #[serde(default)]
  pub product: Option<String>,
  /// Quantity.
  #[serde(default)]
  pub quantity: i64,
  /// Reference.
  #[serde(default)]
  pub reference: Option<String>,
  /// Tax behavior (`exclusive` / `inclusive`).
  #[serde(default)]
  pub tax_behavior: Option<String>,
  /// Tax code.
  #[serde(default)]
  pub tax_code: Option<String>,
  /// Reversal details for reversal line items.
  #[serde(default)]
  pub reversal: Option<Value>,
  /// Line item type (`transaction` / `reversal`).
  #[serde(default, rename = "type")]
  pub line_type: String,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Tax rate (`txr_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaxRate {
  /// Tax rate id (`txr_...`).
  #[serde(default)]
  pub id: String,
  /// Always `tax_rate`.
  #[serde(default)]
  pub object: String,
  /// Whether the rate is active.
  #[serde(default)]
  pub active: bool,
  /// Country code.
  #[serde(default)]
  pub country: Option<String>,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Display name.
  #[serde(default)]
  pub display_name: String,
  /// Whether the rate is included in the price.
  #[serde(default)]
  pub inclusive: bool,
  /// Jurisdiction.
  #[serde(default)]
  pub jurisdiction: Option<String>,
  /// Jurisdiction level.
  #[serde(default)]
  pub jurisdiction_level: Option<String>,
  /// Percentage, e.g. `8.25`.
  #[serde(default)]
  pub percentage: f64,
  /// Effective percentage.
  #[serde(default)]
  pub effective_percentage: Option<f64>,
  /// Rate type.
  #[serde(default)]
  pub rate_type: Option<String>,
  /// State / province code.
  #[serde(default)]
  pub state: Option<String>,
  /// Tax type.
  #[serde(default)]
  pub tax_type: Option<String>,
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

/// Stripe Tax settings (`GET/POST /v1/tax/settings`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaxSettings {
  /// Always `tax.settings`.
  #[serde(default)]
  pub object: String,
  /// Default tax settings.
  #[serde(default)]
  pub defaults: Option<Value>,
  /// Head office address.
  #[serde(default)]
  pub head_office: Option<Value>,
  /// Status (`active` / `pending`).
  #[serde(default)]
  pub status: String,
  /// Status details.
  #[serde(default)]
  pub status_details: Option<Value>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Tax registration (`taxreg_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaxRegistration {
  /// Registration id (`taxreg_...`).
  #[serde(default)]
  pub id: String,
  /// Always `tax.registration`.
  #[serde(default)]
  pub object: String,
  /// Start time (unix seconds).
  #[serde(default)]
  pub active_from: i64,
  /// Country code.
  #[serde(default)]
  pub country: String,
  /// Country-specific options.
  #[serde(default)]
  pub country_options: Option<Value>,
  /// Expiration time (unix seconds).
  #[serde(default)]
  pub expires_at: Option<i64>,
  /// Status (`active` / `expired` / `scheduled`).
  #[serde(default)]
  pub status: String,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

// ------------------------------------------------------------------
// Tax calculations and transactions
// ------------------------------------------------------------------

impl StripeClient {
  /// `POST /v1/tax/calculations` — calculate tax for a cart.
  ///
  /// Required parameters: `currency` and a non-empty `line_items` array.
  pub async fn create_tax_calculation(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<TaxCalculation> {
    validate_required(params, &["currency"])?;
    let has_line_items = params
      .get("line_items")
      .and_then(Value::as_array)
      .is_some_and(|items| !items.is_empty());
    if !has_line_items {
      return Err(Error::invalid_param(
        "missing required Stripe parameter `line_items`",
      ));
    }
    self
      .post_form("/v1/tax/calculations", params, idempotency_key)
      .await
  }

  /// `GET /v1/tax/calculations/{id}` — retrieve a tax calculation.
  pub async fn retrieve_tax_calculation(&self, id: &str) -> Result<TaxCalculation> {
    require_non_empty(id, "tax calculation id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/tax/calculations/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/tax/calculations/{id}/line_items` — list a calculation's line
  /// items.
  pub async fn list_tax_calculation_line_items(
    &self,
    calculation_id: &str,
    limit: Option<i64>,
  ) -> Result<ListResponse<TaxCalculationLineItem>> {
    require_non_empty(calculation_id, "tax calculation id")?;
    let mut params = Vec::new();
    push_limit(&mut params, limit);
    self
      .get_query(
        &format!(
          "/v1/tax/calculations/{}/line_items",
          urlencoding_encode(calculation_id)
        ),
        &params,
      )
      .await
  }

  /// `POST /v1/tax/transactions/create_from_calculation` — record a tax
  /// transaction from a calculation.
  ///
  /// Required parameters: `calculation` and `reference`.
  pub async fn create_tax_transaction_from_calculation(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<TaxTransaction> {
    validate_required(params, &["calculation", "reference"])?;
    self
      .post_form(
        "/v1/tax/transactions/create_from_calculation",
        params,
        idempotency_key,
      )
      .await
  }

  /// `POST /v1/tax/transactions/create_reversal` — reverse a tax transaction.
  ///
  /// Required parameters: `mode` (`full` / `partial`), `original_transaction`
  /// and `reference`.
  pub async fn create_tax_transaction_reversal(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<TaxTransaction> {
    validate_required(params, &["mode", "original_transaction", "reference"])?;
    self
      .post_form("/v1/tax/transactions/create_reversal", params, idempotency_key)
      .await
  }

  /// `GET /v1/tax/transactions/{id}` — retrieve a tax transaction.
  pub async fn retrieve_tax_transaction(&self, id: &str) -> Result<TaxTransaction> {
    require_non_empty(id, "tax transaction id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/tax/transactions/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/tax/transactions/{id}/line_items` — list a tax transaction's
  /// line items.
  pub async fn list_tax_transaction_line_items(
    &self,
    transaction_id: &str,
    limit: Option<i64>,
  ) -> Result<ListResponse<TaxTransactionLineItem>> {
    require_non_empty(transaction_id, "tax transaction id")?;
    let mut params = Vec::new();
    push_limit(&mut params, limit);
    self
      .get_query(
        &format!(
          "/v1/tax/transactions/{}/line_items",
          urlencoding_encode(transaction_id)
        ),
        &params,
      )
      .await
  }

  // ------------------------------------------------------------------
  // Tax rates
  // ------------------------------------------------------------------

  /// `POST /v1/tax_rates` — create a tax rate.
  ///
  /// Required parameters: `display_name`, `inclusive` and `percentage`.
  pub async fn create_tax_rate(&self, params: &Value, idempotency_key: Option<&str>) -> Result<TaxRate> {
    validate_required(params, &["display_name", "percentage"])?;
    if params.get("inclusive").is_none_or(Value::is_null) {
      return Err(Error::invalid_param(
        "missing required Stripe parameter `inclusive`",
      ));
    }
    self.post_form("/v1/tax_rates", params, idempotency_key).await
  }

  /// `GET /v1/tax_rates/{id}` — retrieve a tax rate.
  pub async fn retrieve_tax_rate(&self, id: &str) -> Result<TaxRate> {
    require_non_empty(id, "tax rate id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/tax_rates/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/tax_rates/{id}` — update a tax rate.
  pub async fn update_tax_rate(&self, id: &str, params: &Value) -> Result<TaxRate> {
    require_non_empty(id, "tax rate id")?;
    self
      .post_form(&format!("/v1/tax_rates/{}", urlencoding_encode(id)), params, None)
      .await
  }

  /// `GET /v1/tax_rates` — list tax rates, optionally filtered by active and
  /// inclusive flags.
  pub async fn list_tax_rates(
    &self,
    active: Option<bool>,
    inclusive: Option<bool>,
    limit: Option<i64>,
  ) -> Result<ListResponse<TaxRate>> {
    let mut params = Vec::new();
    if let Some(active) = active {
      params.push(("active", active.to_string()));
    }
    if let Some(inclusive) = inclusive {
      params.push(("inclusive", inclusive.to_string()));
    }
    push_limit(&mut params, limit);
    self.get_query("/v1/tax_rates", &params).await
  }

  // ------------------------------------------------------------------
  // Tax settings and registrations
  // ------------------------------------------------------------------

  /// `GET /v1/tax/settings` — retrieve the account's tax settings.
  pub async fn retrieve_tax_settings(&self) -> Result<TaxSettings> {
    let (status, response) = self
      .send(reqwest::Method::GET, "/v1/tax/settings", None, None)
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/tax/settings` — update the account's tax settings.
  pub async fn update_tax_settings(&self, params: &Value) -> Result<TaxSettings> {
    self.post_form("/v1/tax/settings", params, None).await
  }

  /// `POST /v1/tax/registrations` — create a tax registration.
  ///
  /// Required parameters: `active_from`, `country` and `country_options`.
  pub async fn create_tax_registration(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<TaxRegistration> {
    validate_required(params, &["active_from", "country", "country_options"])?;
    self
      .post_form("/v1/tax/registrations", params, idempotency_key)
      .await
  }

  /// `GET /v1/tax/registrations/{id}` — retrieve a tax registration.
  pub async fn retrieve_tax_registration(&self, id: &str) -> Result<TaxRegistration> {
    require_non_empty(id, "tax registration id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/tax/registrations/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/tax/registrations/{id}` — update a tax registration.
  pub async fn update_tax_registration(&self, id: &str, params: &Value) -> Result<TaxRegistration> {
    require_non_empty(id, "tax registration id")?;
    self
      .post_form(
        &format!("/v1/tax/registrations/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/tax/registrations` — list tax registrations, optionally filtered
  /// by status.
  pub async fn list_tax_registrations(
    &self,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<TaxRegistration>> {
    let mut params = Vec::new();
    push_query(&mut params, "status", status);
    push_limit(&mut params, limit);
    self.get_query("/v1/tax/registrations", &params).await
  }
}
