//! Stripe Billing Meters and usage alerts.
//!
//! Meters define how usage is aggregated for usage-based billing (for example
//! `sum` of API calls per customer). Usage is reported with meter events
//! (`create_billing_meter_event`) and corrected with meter event adjustments
//! (`create_billing_meter_event_adjustment`). Alerts notify when usage
//! crosses a configured threshold.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::Result;

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode, validate_required};
use crate::models::ListResponse;

/// A Stripe Billing Meter (`mtr_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Meter {
  /// Meter id (`mtr_...`).
  #[serde(default)]
  pub id: String,
  /// Always `billing.meter`.
  #[serde(default)]
  pub object: String,
  /// Display name.
  #[serde(default)]
  pub display_name: String,
  /// Event name reported by meter events.
  #[serde(default)]
  pub event_name: String,
  /// Default aggregation settings.
  #[serde(default)]
  pub default_aggregation: Option<Value>,
  /// Value settings (event payload key).
  #[serde(default)]
  pub value_settings: Option<Value>,
  /// Customer mapping settings.
  #[serde(default)]
  pub customer_mapping: Option<Value>,
  /// Event time window (`day` / `hour`).
  #[serde(default)]
  pub event_time_window: Option<String>,
  /// Status (`active` / `inactive`).
  #[serde(default)]
  pub status: String,
  /// Status transition timestamps.
  #[serde(default)]
  pub status_transitions: Option<Value>,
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

/// Aggregated usage for a meter (`GET /v1/billing/meters/{id}/event_summaries`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MeterEventSummary {
  /// Summary id.
  #[serde(default)]
  pub id: String,
  /// Always `billing.meter_event_summary`.
  #[serde(default)]
  pub object: String,
  /// Aggregated usage value.
  #[serde(default)]
  pub aggregated_value: f64,
  /// Window start (unix seconds).
  #[serde(default)]
  pub start_time: i64,
  /// Window end (unix seconds).
  #[serde(default)]
  pub end_time: i64,
  /// Meter id.
  #[serde(default)]
  pub meter: Option<String>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Billing Meter Event (`POST /v1/billing/meter_events`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MeterEvent {
  /// Always `billing.meter_event`.
  #[serde(default)]
  pub object: String,
  /// Event name.
  #[serde(default)]
  pub event_name: String,
  /// Idempotency identifier.
  #[serde(default)]
  pub identifier: Option<String>,
  /// Event payload.
  #[serde(default)]
  pub payload: Option<Value>,
  /// Event timestamp (unix seconds).
  #[serde(default)]
  pub timestamp: Option<i64>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: Option<i64>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Billing Meter Event Adjustment (`POST /v1/billing/meter_event_adjustments`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MeterEventAdjustment {
  /// Always `billing.meter_event_adjustment`.
  #[serde(default)]
  pub object: String,
  /// Event name.
  #[serde(default)]
  pub event_name: String,
  /// Adjustment type (`cancel`).
  #[serde(default, rename = "type")]
  pub adjustment_type: String,
  /// Status (`complete` / `pending`).
  #[serde(default)]
  pub status: Option<String>,
  /// Cancel details (identifier).
  #[serde(default)]
  pub cancel: Option<Value>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Billing Alert (`alert_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BillingAlert {
  /// Alert id (`alert_...`).
  #[serde(default)]
  pub id: String,
  /// Always `billing.alert`.
  #[serde(default)]
  pub object: String,
  /// Alert type (`usage_threshold`).
  #[serde(default)]
  pub alert_type: String,
  /// Alert title.
  #[serde(default)]
  pub title: String,
  /// Status (`active`, `inactive`, `archived`).
  #[serde(default)]
  pub status: String,
  /// Usage threshold configuration (`meter`, `gte`, `recurrence`, `filters`).
  #[serde(default)]
  pub usage_threshold: Option<Value>,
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
  // ------------------------------------------------------------------
  // Meters
  // ------------------------------------------------------------------

  /// `POST /v1/billing/meters` — create a billing meter.
  ///
  /// Required parameters: `default_aggregation`, `display_name` and
  /// `event_name`.
  pub async fn create_billing_meter(&self, params: &Value, idempotency_key: Option<&str>) -> Result<Meter> {
    validate_required(params, &["default_aggregation", "display_name", "event_name"])?;
    self
      .post_form("/v1/billing/meters", params, idempotency_key)
      .await
  }

  /// `GET /v1/billing/meters/{id}` — retrieve a billing meter.
  pub async fn retrieve_billing_meter(&self, id: &str) -> Result<Meter> {
    require_non_empty(id, "meter id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/billing/meters/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/billing/meters/{id}` — update a meter's display name.
  pub async fn update_billing_meter(&self, id: &str, params: &Value) -> Result<Meter> {
    require_non_empty(id, "meter id")?;
    self
      .post_form(
        &format!("/v1/billing/meters/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/billing/meters` — list billing meters, optionally filtered by
  /// status.
  pub async fn list_billing_meters(
    &self,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<Meter>> {
    let mut params = Vec::new();
    push_query(&mut params, "status", status);
    push_limit(&mut params, limit);
    self.get_query("/v1/billing/meters", &params).await
  }

  /// `POST /v1/billing/meters/{id}/deactivate` — deactivate a meter.
  pub async fn deactivate_billing_meter(&self, id: &str) -> Result<Meter> {
    require_non_empty(id, "meter id")?;
    self
      .post_form(
        &format!("/v1/billing/meters/{}/deactivate", urlencoding_encode(id)),
        &serde_json::json!({}),
        None,
      )
      .await
  }

  /// `POST /v1/billing/meters/{id}/reactivate` — reactivate a meter.
  pub async fn reactivate_billing_meter(&self, id: &str) -> Result<Meter> {
    require_non_empty(id, "meter id")?;
    self
      .post_form(
        &format!("/v1/billing/meters/{}/reactivate", urlencoding_encode(id)),
        &serde_json::json!({}),
        None,
      )
      .await
  }

  /// `GET /v1/billing/meters/{id}/event_summaries` — list aggregated usage
  /// summaries for a customer.
  ///
  /// Required parameters: `customer`, `start_time` and `end_time`.
  pub async fn list_billing_meter_event_summaries(
    &self,
    meter_id: &str,
    customer: &str,
    start_time: i64,
    end_time: i64,
    value_grouping_window: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<MeterEventSummary>> {
    require_non_empty(meter_id, "meter id")?;
    require_non_empty(customer, "customer id")?;
    let mut params = vec![
      ("customer", customer.to_string()),
      ("start_time", start_time.to_string()),
      ("end_time", end_time.to_string()),
    ];
    push_query(&mut params, "value_grouping_window", value_grouping_window);
    push_limit(&mut params, limit);
    self
      .get_query(
        &format!(
          "/v1/billing/meters/{}/event_summaries",
          urlencoding_encode(meter_id)
        ),
        &params,
      )
      .await
  }

  // ------------------------------------------------------------------
  // Meter events and adjustments
  // ------------------------------------------------------------------

  /// `POST /v1/billing/meter_events` — report a usage event.
  ///
  /// Required parameters: `event_name` and `payload`.
  pub async fn create_billing_meter_event(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<MeterEvent> {
    validate_required(params, &["event_name", "payload"])?;
    self
      .post_form("/v1/billing/meter_events", params, idempotency_key)
      .await
  }

  /// `POST /v1/billing/meter_event_adjustments` — adjust a previously
  /// reported meter event (cancel).
  ///
  /// Required parameters: `event_name` and `type`.
  pub async fn create_billing_meter_event_adjustment(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<MeterEventAdjustment> {
    validate_required(params, &["event_name", "type"])?;
    self
      .post_form("/v1/billing/meter_event_adjustments", params, idempotency_key)
      .await
  }

  // ------------------------------------------------------------------
  // Usage alerts
  // ------------------------------------------------------------------

  /// `POST /v1/billing/alerts` — create a usage alert.
  ///
  /// Required parameters: `alert_type` and `title`.
  pub async fn create_billing_alert(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<BillingAlert> {
    validate_required(params, &["alert_type", "title"])?;
    self
      .post_form("/v1/billing/alerts", params, idempotency_key)
      .await
  }

  /// `GET /v1/billing/alerts/{id}` — retrieve an alert.
  pub async fn retrieve_billing_alert(&self, id: &str) -> Result<BillingAlert> {
    require_non_empty(id, "alert id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/billing/alerts/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/billing/alerts` — list alerts, optionally filtered by type or
  /// meter.
  pub async fn list_billing_alerts(
    &self,
    alert_type: Option<&str>,
    meter: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<BillingAlert>> {
    let mut params = Vec::new();
    push_query(&mut params, "alert_type", alert_type);
    push_query(&mut params, "meter", meter);
    push_limit(&mut params, limit);
    self.get_query("/v1/billing/alerts", &params).await
  }

  async fn billing_alert_action(&self, id: &str, action: &str) -> Result<BillingAlert> {
    require_non_empty(id, "alert id")?;
    self
      .post_form(
        &format!("/v1/billing/alerts/{}/{action}", urlencoding_encode(id)),
        &serde_json::json!({}),
        None,
      )
      .await
  }

  /// `POST /v1/billing/alerts/{id}/activate` — activate an alert.
  pub async fn activate_billing_alert(&self, id: &str) -> Result<BillingAlert> {
    self.billing_alert_action(id, "activate").await
  }

  /// `POST /v1/billing/alerts/{id}/deactivate` — deactivate an alert.
  pub async fn deactivate_billing_alert(&self, id: &str) -> Result<BillingAlert> {
    self.billing_alert_action(id, "deactivate").await
  }

  /// `POST /v1/billing/alerts/{id}/archive` — archive an alert.
  pub async fn archive_billing_alert(&self, id: &str) -> Result<BillingAlert> {
    self.billing_alert_action(id, "archive").await
  }
}

/// `metadata` convenience for a meter event payload's customer key.
///
/// Stripe meter event payloads use `stripe_customer_id` (or a custom
/// `customer_mapping` key) plus the value key configured in `value_settings`.
pub const METER_EVENT_CUSTOMER_KEY: &str = "stripe_customer_id";
