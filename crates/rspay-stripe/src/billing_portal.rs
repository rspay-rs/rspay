//! Stripe Billing Portal: hosted customer portal sessions and configurations.
//!
//! A customer portal session (`POST /v1/billing_portal/sessions`) returns a
//! short-lived URL where the customer can manage their subscriptions, payment
//! methods, invoices and billing address. Portal behaviour is controlled by a
//! configuration (`POST /v1/billing_portal/configurations`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::{Error, Result};

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode};
use crate::models::ListResponse;

/// A Stripe Billing Portal session (`bps_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BillingPortalSession {
  /// Session id (`bps_...`).
  #[serde(default)]
  pub id: String,
  /// Always `billing_portal.session`.
  #[serde(default)]
  pub object: String,
  /// Customer id.
  #[serde(default)]
  pub customer: Option<String>,
  /// Configuration id used for the session.
  #[serde(default)]
  pub configuration: Option<String>,
  /// Locale.
  #[serde(default)]
  pub locale: Option<String>,
  /// Account id the portal is on behalf of.
  #[serde(default)]
  pub on_behalf_of: Option<String>,
  /// Return URL after the portal is closed.
  #[serde(default)]
  pub return_url: Option<String>,
  /// Hosted portal URL.
  #[serde(default)]
  pub url: String,
  /// Flow data used to open a specific portal flow.
  #[serde(default)]
  pub flow: Option<Value>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Billing Portal configuration (`bpc_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BillingPortalConfiguration {
  /// Configuration id (`bpc_...`).
  #[serde(default)]
  pub id: String,
  /// Always `billing_portal.configuration`.
  #[serde(default)]
  pub object: String,
  /// Whether the configuration is active.
  #[serde(default)]
  pub active: bool,
  /// Whether this is the default configuration.
  #[serde(default)]
  pub is_default: bool,
  /// Display name.
  #[serde(default)]
  pub name: Option<String>,
  /// Default return URL.
  #[serde(default)]
  pub default_return_url: Option<String>,
  /// Business profile.
  #[serde(default)]
  pub business_profile: Option<Value>,
  /// Portal features (invoices, payment methods, subscriptions, ...).
  #[serde(default)]
  pub features: Option<Value>,
  /// Login page settings.
  #[serde(default)]
  pub login_page: Option<Value>,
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

impl StripeClient {
  /// `POST /v1/billing_portal/sessions` — create a customer portal session.
  ///
  /// Required parameters: `customer` (or `customer_account`) and `return_url`.
  /// Optional `configuration` selects a non-default portal configuration.
  pub async fn create_billing_portal_session(&self, params: &Value) -> Result<BillingPortalSession> {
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
    let has_return_url = params
      .get("return_url")
      .and_then(Value::as_str)
      .is_some_and(|value| !value.trim().is_empty());
    if !has_return_url {
      return Err(Error::invalid_param(
        "missing required Stripe parameter `return_url`",
      ));
    }
    self.post_form("/v1/billing_portal/sessions", params, None).await
  }

  /// `POST /v1/billing_portal/configurations` — create a portal configuration.
  ///
  /// Required parameter: `features`.
  pub async fn create_billing_portal_configuration(
    &self,
    params: &Value,
  ) -> Result<BillingPortalConfiguration> {
    if params.get("features").is_none_or(Value::is_null) {
      return Err(Error::invalid_param(
        "missing required Stripe parameter `features`",
      ));
    }
    self
      .post_form("/v1/billing_portal/configurations", params, None)
      .await
  }

  /// `GET /v1/billing_portal/configurations/{id}` — retrieve a portal
  /// configuration.
  pub async fn retrieve_billing_portal_configuration(&self, id: &str) -> Result<BillingPortalConfiguration> {
    require_non_empty(id, "configuration id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/billing_portal/configurations/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/billing_portal/configurations/{id}` — update a portal
  /// configuration.
  pub async fn update_billing_portal_configuration(
    &self,
    id: &str,
    params: &Value,
  ) -> Result<BillingPortalConfiguration> {
    require_non_empty(id, "configuration id")?;
    self
      .post_form(
        &format!("/v1/billing_portal/configurations/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/billing_portal/configurations` — list portal configurations.
  pub async fn list_billing_portal_configurations(
    &self,
    active: Option<bool>,
    is_default: Option<bool>,
    limit: Option<i64>,
  ) -> Result<ListResponse<BillingPortalConfiguration>> {
    let mut params = Vec::new();
    if let Some(active) = active {
      params.push(("active", active.to_string()));
    }
    if let Some(is_default) = is_default {
      params.push(("is_default", is_default.to_string()));
    }
    if let Some(limit) = limit {
      params.push(("limit", limit.to_string()));
    }
    self.get_query("/v1/billing_portal/configurations", &params).await
  }
}
