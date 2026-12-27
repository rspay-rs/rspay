//! Stripe Radar: early fraud warnings, value lists and value list items.
//!
//! Early fraud warnings are created by Stripe's machine learning models when a
//! payment looks fraudulent. Value lists (allow lists / block lists) hold
//! custom values — card fingerprints, IP addresses, email addresses, country
//! codes and so on — that Radar rules can match against.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::{Error, Result};

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode};
use crate::models::ListResponse;

/// A Stripe Radar Early Fraud Warning (`issfr_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EarlyFraudWarning {
  /// Warning id (`issfr_...`).
  #[serde(default)]
  pub id: String,
  /// Always `radar.early_fraud_warning`.
  #[serde(default)]
  pub object: String,
  /// Whether the warning is actionable (a refund is recommended).
  #[serde(default)]
  pub actionable: bool,
  /// Charge id.
  #[serde(default)]
  pub charge: Option<String>,
  /// PaymentIntent id.
  #[serde(default)]
  pub payment_intent: Option<String>,
  /// Fraud type (`card_never_received`, `fraudulent_card_application`,
  /// `made_with_stolen_card`, ...).
  #[serde(default)]
  pub fraud_type: String,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Radar Value List (`rsl_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ValueList {
  /// Value list id (`rsl_...`).
  #[serde(default)]
  pub id: String,
  /// Always `radar.value_list`.
  #[serde(default)]
  pub object: String,
  /// Alias used to reference the list in Radar rules.
  #[serde(default)]
  pub alias: String,
  /// Display name.
  #[serde(default)]
  pub name: String,
  /// Item type (`card_fingerprint`, `ip_address`, `email`, `country`, ...).
  #[serde(default)]
  pub item_type: String,
  /// Items, when expanded.
  #[serde(default)]
  pub list_items: Option<ListResponse<ValueListItem>>,
  /// Who created the list.
  #[serde(default)]
  pub created_by: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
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

/// One item of a [`ValueList`] (`rsli_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ValueListItem {
  /// Item id (`rsli_...`).
  #[serde(default)]
  pub id: String,
  /// Always `radar.value_list_item`.
  #[serde(default)]
  pub object: String,
  /// Value stored in the list.
  #[serde(default)]
  pub value: String,
  /// Value list id.
  #[serde(default)]
  pub value_list: Option<String>,
  /// Who created the item.
  #[serde(default)]
  pub created_by: Option<String>,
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

impl StripeClient {
  // ------------------------------------------------------------------
  // Early fraud warnings
  // ------------------------------------------------------------------

  /// `GET /v1/radar/early_fraud_warnings/{id}` — retrieve an early fraud
  /// warning.
  pub async fn retrieve_early_fraud_warning(&self, id: &str) -> Result<EarlyFraudWarning> {
    require_non_empty(id, "early fraud warning id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/radar/early_fraud_warnings/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/radar/early_fraud_warnings` — list early fraud warnings,
  /// optionally filtered by charge or PaymentIntent.
  pub async fn list_early_fraud_warnings(
    &self,
    charge: Option<&str>,
    payment_intent: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<EarlyFraudWarning>> {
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
    self.get_query("/v1/radar/early_fraud_warnings", &params).await
  }

  // ------------------------------------------------------------------
  // Value lists
  // ------------------------------------------------------------------

  /// `POST /v1/radar/value_lists` — create a value list.
  ///
  /// Required parameters: `alias` and `name`; optional `item_type`,
  /// `metadata`.
  pub async fn create_value_list(&self, params: &Value, idempotency_key: Option<&str>) -> Result<ValueList> {
    validate_required(params, &["alias", "name"])?;
    self
      .post_form("/v1/radar/value_lists", params, idempotency_key)
      .await
  }

  /// `GET /v1/radar/value_lists/{id}` — retrieve a value list.
  pub async fn retrieve_value_list(&self, id: &str) -> Result<ValueList> {
    require_non_empty(id, "value list id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/radar/value_lists/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/radar/value_lists/{id}` — update a value list's name, alias or
  /// metadata.
  pub async fn update_value_list(&self, id: &str, params: &Value) -> Result<ValueList> {
    require_non_empty(id, "value list id")?;
    self
      .post_form(
        &format!("/v1/radar/value_lists/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `DELETE /v1/radar/value_lists/{id}` — delete a value list.
  pub async fn delete_value_list(&self, id: &str) -> Result<ValueList> {
    require_non_empty(id, "value list id")?;
    self
      .delete_query(&format!("/v1/radar/value_lists/{}", urlencoding_encode(id)), &[])
      .await
  }

  /// `GET /v1/radar/value_lists` — list value lists, optionally filtered by
  /// alias.
  pub async fn list_value_lists(
    &self,
    alias: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<ValueList>> {
    let mut params = Vec::new();
    if let Some(alias) = alias.map(str::trim).filter(|value| !value.is_empty()) {
      params.push(("alias", alias.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/radar/value_lists", &params).await
  }

  // ------------------------------------------------------------------
  // Value list items
  // ------------------------------------------------------------------

  /// `POST /v1/radar/value_list_items` — add an item to a value list.
  ///
  /// Required parameters: `value` and `value_list`.
  pub async fn create_value_list_item(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<ValueListItem> {
    validate_required(params, &["value", "value_list"])?;
    self
      .post_form("/v1/radar/value_list_items", params, idempotency_key)
      .await
  }

  /// `GET /v1/radar/value_list_items/{id}` — retrieve a value list item.
  pub async fn retrieve_value_list_item(&self, id: &str) -> Result<ValueListItem> {
    require_non_empty(id, "value list item id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/radar/value_list_items/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `DELETE /v1/radar/value_list_items/{id}` — delete a value list item.
  pub async fn delete_value_list_item(&self, id: &str) -> Result<ValueListItem> {
    require_non_empty(id, "value list item id")?;
    self
      .delete_query(
        &format!("/v1/radar/value_list_items/{}", urlencoding_encode(id)),
        &[],
      )
      .await
  }

  /// `GET /v1/radar/value_list_items` — list value list items, optionally
  /// filtered by value list or value.
  pub async fn list_value_list_items(
    &self,
    value_list: Option<&str>,
    value: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<ValueListItem>> {
    let mut params = Vec::new();
    if let Some(value_list) = value_list.map(str::trim).filter(|value| !value.is_empty()) {
      params.push(("value_list", value_list.to_string()));
    }
    if let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) {
      params.push(("value", value.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/radar/value_list_items", &params).await
  }
}
