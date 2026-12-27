//! Stripe Billing Credit Grants: prepaid credits applied to invoices and
//! usage-based billing.
//!
//! A credit grant adds a monetary credit to a customer (`amount`,
//! `applicability_config`, optional `expires_at`). The customer's current
//! balance is available from `retrieve_credit_balance_summary`, and every
//! credit / debit movement is recorded as a credit balance transaction.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::{Error, Result};

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode, validate_required};
use crate::form::flatten_value;
use crate::models::ListResponse;

/// A Stripe Billing Credit Grant (`credgr_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CreditGrant {
  /// Credit grant id (`credgr_...`).
  #[serde(default)]
  pub id: String,
  /// Always `billing.credit_grant`.
  #[serde(default)]
  pub object: String,
  /// Customer id.
  #[serde(default)]
  pub customer: Option<String>,
  /// Display name.
  #[serde(default)]
  pub name: Option<String>,
  /// Category (`paid` / `promotional`).
  #[serde(default)]
  pub category: String,
  /// Amount (`{type: "monetary", monetary: {currency, value}}`).
  #[serde(default)]
  pub amount: Option<Value>,
  /// Applicability configuration (`scope`).
  #[serde(default)]
  pub applicability_config: Option<Value>,
  /// Effective time (unix seconds).
  #[serde(default)]
  pub effective_at: i64,
  /// Expiration time (unix seconds).
  #[serde(default)]
  pub expires_at: Option<i64>,
  /// Priority.
  #[serde(default)]
  pub priority: Option<i64>,
  /// Void time (unix seconds).
  #[serde(default)]
  pub voided_at: Option<i64>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Last update time (unix seconds).
  #[serde(default)]
  pub updated: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A customer's credit balance summary
/// (`GET /v1/billing/credit_balance_summary`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CreditBalanceSummary {
  /// Always `billing.credit_balance_summary`.
  #[serde(default)]
  pub object: String,
  /// Customer id.
  #[serde(default)]
  pub customer: Option<String>,
  /// Balances, one entry per currency.
  #[serde(default)]
  pub balances: Vec<Value>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A credit balance transaction
/// (`GET /v1/billing/credit_balance_transactions`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CreditBalanceTransaction {
  /// Transaction id (`cbtx_...`).
  #[serde(default)]
  pub id: String,
  /// Always `billing.credit_balance_transaction`.
  #[serde(default)]
  pub object: String,
  /// Credit grant id.
  #[serde(default)]
  pub credit_grant: Option<String>,
  /// Type (`credit` / `debit`).
  #[serde(default, rename = "type")]
  pub transaction_type: String,
  /// Effective time (unix seconds).
  #[serde(default)]
  pub effective_at: i64,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Credit details.
  #[serde(default)]
  pub credit: Option<Value>,
  /// Debit details.
  #[serde(default)]
  pub debit: Option<Value>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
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

impl StripeClient {
  /// `POST /v1/billing/credit_grants` — create a credit grant for a customer.
  ///
  /// Required parameters: `amount`, `applicability_config` and either
  /// `customer` or `customer_account`.
  pub async fn create_credit_grant(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<CreditGrant> {
    validate_required(params, &["amount", "applicability_config"])?;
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
    self
      .post_form("/v1/billing/credit_grants", params, idempotency_key)
      .await
  }

  /// `GET /v1/billing/credit_grants/{id}` — retrieve a credit grant.
  pub async fn retrieve_credit_grant(&self, id: &str) -> Result<CreditGrant> {
    require_non_empty(id, "credit grant id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/billing/credit_grants/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/billing/credit_grants/{id}` — update a credit grant's
  /// expiration or metadata.
  pub async fn update_credit_grant(&self, id: &str, params: &Value) -> Result<CreditGrant> {
    require_non_empty(id, "credit grant id")?;
    self
      .post_form(
        &format!("/v1/billing/credit_grants/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/billing/credit_grants` — list credit grants, optionally
  /// filtered by customer.
  pub async fn list_credit_grants(
    &self,
    customer: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<CreditGrant>> {
    let mut params = Vec::new();
    push_query(&mut params, "customer", customer);
    push_limit(&mut params, limit);
    self.get_query("/v1/billing/credit_grants", &params).await
  }

  /// `POST /v1/billing/credit_grants/{id}/expire` — expire a credit grant.
  pub async fn expire_credit_grant(&self, id: &str) -> Result<CreditGrant> {
    require_non_empty(id, "credit grant id")?;
    self
      .post_form(
        &format!("/v1/billing/credit_grants/{}/expire", urlencoding_encode(id)),
        &serde_json::json!({}),
        None,
      )
      .await
  }

  /// `POST /v1/billing/credit_grants/{id}/void` — void a credit grant.
  pub async fn void_credit_grant(&self, id: &str) -> Result<CreditGrant> {
    require_non_empty(id, "credit grant id")?;
    self
      .post_form(
        &format!("/v1/billing/credit_grants/{}/void", urlencoding_encode(id)),
        &serde_json::json!({}),
        None,
      )
      .await
  }

  /// `GET /v1/billing/credit_balance_summary` — retrieve a customer's credit
  /// balance summary.
  ///
  /// `filter` may contain `{"type": "credit_balance_summary_filter", ...}`
  /// and is flattened into `filter[...]` query parameters.
  pub async fn retrieve_credit_balance_summary(
    &self,
    customer: &str,
    filter: Option<&Value>,
  ) -> Result<CreditBalanceSummary> {
    require_non_empty(customer, "customer id")?;
    let mut params: Vec<(String, String)> = vec![("customer".to_string(), customer.to_string())];
    if let Some(filter) = filter.filter(|value| !value.is_null()) {
      for (key, value) in flatten_value(filter)? {
        params.push((format!("filter[{key}]"), value));
      }
    }
    let query: Vec<(&str, String)> = params
      .iter()
      .map(|(key, value)| (key.as_str(), value.clone()))
      .collect();
    self.get_query("/v1/billing/credit_balance_summary", &query).await
  }

  /// `GET /v1/billing/credit_balance_transactions` — list a customer's credit
  /// balance transactions.
  pub async fn list_credit_balance_transactions(
    &self,
    customer: Option<&str>,
    credit_grant: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<CreditBalanceTransaction>> {
    let mut params = Vec::new();
    push_query(&mut params, "customer", customer);
    push_query(&mut params, "credit_grant", credit_grant);
    push_limit(&mut params, limit);
    self
      .get_query("/v1/billing/credit_balance_transactions", &params)
      .await
  }

  /// `GET /v1/billing/credit_balance_transactions/{id}` — retrieve a credit
  /// balance transaction.
  pub async fn retrieve_credit_balance_transaction(&self, id: &str) -> Result<CreditBalanceTransaction> {
    require_non_empty(id, "credit balance transaction id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!(
          "/v1/billing/credit_balance_transactions/{}",
          urlencoding_encode(id)
        ),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }
}
