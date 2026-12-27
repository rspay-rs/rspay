//! Stripe Terminal: in-person payments with card readers.
//!
//! Terminal resources are organized by location (`tml_...`), reader
//! (`tmr_...`) and configuration (`tmc_...`). Readers are registered with a
//! `registration_code` from the Stripe Dashboard, paired with the Stripe
//! Terminal SDK using a connection token (`create_terminal_connection_token`)
//! and driven with reader actions such as `process_payment_intent`,
//! `collect_payment_method`, `refund_payment` and `set_reader_display`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::{Error, Result};

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode};
use crate::models::ListResponse;

/// A Stripe Terminal Location (`tml_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TerminalLocation {
  /// Location id (`tml_...`).
  #[serde(default)]
  pub id: String,
  /// Always `terminal.location`.
  #[serde(default)]
  pub object: String,
  /// Display name.
  #[serde(default)]
  pub display_name: Option<String>,
  /// Address.
  #[serde(default)]
  pub address: Option<Value>,
  /// Configuration override id.
  #[serde(default)]
  pub configuration_overrides: Option<String>,
  /// Phone number.
  #[serde(default)]
  pub phone: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Deleted flag (returned by DELETE).
  #[serde(default)]
  pub deleted: Option<bool>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Terminal Reader (`tmr_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TerminalReader {
  /// Reader id (`tmr_...`).
  #[serde(default)]
  pub id: String,
  /// Always `terminal.reader`.
  #[serde(default)]
  pub object: String,
  /// Device type (`bbpos_wisepos_e`, `stripe_s700`, `simulated_wisepos_e`, ...).
  #[serde(default)]
  pub device_type: String,
  /// Custom label.
  #[serde(default)]
  pub label: Option<String>,
  /// Location id.
  #[serde(default)]
  pub location: Option<String>,
  /// Serial number.
  #[serde(default)]
  pub serial_number: String,
  /// Status (`online` / `offline`).
  #[serde(default)]
  pub status: Option<String>,
  /// Device software version.
  #[serde(default)]
  pub device_sw_version: Option<String>,
  /// IP address.
  #[serde(default)]
  pub ip_address: Option<String>,
  /// Last seen time (unix seconds).
  #[serde(default)]
  pub last_seen_at: Option<i64>,
  /// Current reader action, when one is in progress.
  #[serde(default)]
  pub action: Option<Value>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Deleted flag (returned by DELETE).
  #[serde(default)]
  pub deleted: Option<bool>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Terminal Configuration (`tmc_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TerminalConfiguration {
  /// Configuration id (`tmc_...`).
  #[serde(default)]
  pub id: String,
  /// Always `terminal.configuration`.
  #[serde(default)]
  pub object: String,
  /// Display name.
  #[serde(default)]
  pub name: Option<String>,
  /// Whether this is the account's default configuration.
  #[serde(default)]
  pub is_account_default: bool,
  /// Tipping settings.
  #[serde(default)]
  pub tipping: Option<Value>,
  /// Offline mode settings.
  #[serde(default)]
  pub offline: Option<Value>,
  /// Reboot window settings.
  #[serde(default)]
  pub reboot_window: Option<Value>,
  /// BBPOS WisePad 3 settings.
  #[serde(default)]
  pub bbpos_wisepad3: Option<Value>,
  /// BBPOS WisePOS E settings.
  #[serde(default)]
  pub bbpos_wisepos_e: Option<Value>,
  /// Stripe S700 settings.
  #[serde(default)]
  pub stripe_s700: Option<Value>,
  /// Stripe S710 settings.
  #[serde(default)]
  pub stripe_s710: Option<Value>,
  /// Cellular settings.
  #[serde(default)]
  pub cellular: Option<Value>,
  /// Wi-Fi settings.
  #[serde(default)]
  pub wifi: Option<Value>,
  /// Verifone P400 settings.
  #[serde(default)]
  pub verifone_p400: Option<Value>,
  /// Deleted flag (returned by DELETE).
  #[serde(default)]
  pub deleted: Option<bool>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Terminal Connection Token (`term_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConnectionToken {
  /// Always `terminal.connection_token`.
  #[serde(default)]
  pub object: String,
  /// Secret passed to the Stripe Terminal SDK.
  #[serde(default)]
  pub secret: String,
  /// Location id the token is scoped to.
  #[serde(default)]
  pub location: Option<String>,
}

/// A Stripe Terminal Onboarding Link.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OnboardingLink {
  /// Always `terminal.onboarding_link`.
  #[serde(default)]
  pub object: String,
  /// Link type (`apple_terms_and_conditions`).
  #[serde(default)]
  pub link_type: String,
  /// Link options.
  #[serde(default)]
  pub link_options: Option<Value>,
  /// Account the link is on behalf of.
  #[serde(default)]
  pub on_behalf_of: Option<String>,
  /// URL to redirect the user to.
  #[serde(default)]
  pub redirect_url: String,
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
  // Locations
  // ------------------------------------------------------------------

  /// `POST /v1/terminal/locations` — create a Terminal location.
  ///
  /// Required parameters: `display_name` and `address` (`country`, `line1`,
  /// `city`, `postal_code`, ...).
  pub async fn create_terminal_location(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<TerminalLocation> {
    validate_required(params, &["display_name"])?;
    if params.get("address").is_none_or(Value::is_null) {
      return Err(Error::invalid_param(
        "missing required Stripe parameter `address`",
      ));
    }
    self
      .post_form("/v1/terminal/locations", params, idempotency_key)
      .await
  }

  /// `GET /v1/terminal/locations/{id}` — retrieve a Terminal location.
  pub async fn retrieve_terminal_location(&self, id: &str) -> Result<TerminalLocation> {
    require_non_empty(id, "location id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/terminal/locations/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/terminal/locations/{id}` — update a Terminal location.
  pub async fn update_terminal_location(&self, id: &str, params: &Value) -> Result<TerminalLocation> {
    require_non_empty(id, "location id")?;
    self
      .post_form(
        &format!("/v1/terminal/locations/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `DELETE /v1/terminal/locations/{id}` — delete a Terminal location.
  pub async fn delete_terminal_location(&self, id: &str) -> Result<TerminalLocation> {
    require_non_empty(id, "location id")?;
    self
      .delete_query(&format!("/v1/terminal/locations/{}", urlencoding_encode(id)), &[])
      .await
  }

  /// `GET /v1/terminal/locations` — list Terminal locations.
  pub async fn list_terminal_locations(&self, limit: Option<i64>) -> Result<ListResponse<TerminalLocation>> {
    let mut params = Vec::new();
    push_limit(&mut params, limit);
    self.get_query("/v1/terminal/locations", &params).await
  }

  // ------------------------------------------------------------------
  // Configurations
  // ------------------------------------------------------------------

  /// `POST /v1/terminal/configurations` — create a Terminal configuration.
  pub async fn create_terminal_configuration(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<TerminalConfiguration> {
    self
      .post_form("/v1/terminal/configurations", params, idempotency_key)
      .await
  }

  /// `GET /v1/terminal/configurations/{id}` — retrieve a Terminal
  /// configuration.
  pub async fn retrieve_terminal_configuration(&self, id: &str) -> Result<TerminalConfiguration> {
    require_non_empty(id, "configuration id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/terminal/configurations/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/terminal/configurations/{id}` — update a Terminal
  /// configuration.
  pub async fn update_terminal_configuration(
    &self,
    id: &str,
    params: &Value,
  ) -> Result<TerminalConfiguration> {
    require_non_empty(id, "configuration id")?;
    self
      .post_form(
        &format!("/v1/terminal/configurations/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `DELETE /v1/terminal/configurations/{id}` — delete a Terminal
  /// configuration.
  pub async fn delete_terminal_configuration(&self, id: &str) -> Result<TerminalConfiguration> {
    require_non_empty(id, "configuration id")?;
    self
      .delete_query(
        &format!("/v1/terminal/configurations/{}", urlencoding_encode(id)),
        &[],
      )
      .await
  }

  /// `GET /v1/terminal/configurations` — list Terminal configurations.
  pub async fn list_terminal_configurations(
    &self,
    is_account_default: Option<bool>,
    limit: Option<i64>,
  ) -> Result<ListResponse<TerminalConfiguration>> {
    let mut params = Vec::new();
    if let Some(is_account_default) = is_account_default {
      params.push(("is_account_default", is_account_default.to_string()));
    }
    push_limit(&mut params, limit);
    self.get_query("/v1/terminal/configurations", &params).await
  }

  // ------------------------------------------------------------------
  // Connection tokens and onboarding links
  // ------------------------------------------------------------------

  /// `POST /v1/terminal/connection_tokens` — create a connection token for
  /// the Stripe Terminal SDK, optionally scoped to a location.
  pub async fn create_terminal_connection_token(&self, location: Option<&str>) -> Result<ConnectionToken> {
    let params = match location.map(str::trim).filter(|value| !value.is_empty()) {
      Some(location) => serde_json::json!({"location": location}),
      None => serde_json::json!({}),
    };
    self
      .post_form("/v1/terminal/connection_tokens", &params, None)
      .await
  }

  /// `POST /v1/terminal/onboarding_links` — create a Terminal onboarding
  /// link.
  ///
  /// Required parameters: `link_options` and `link_type`.
  pub async fn create_terminal_onboarding_link(&self, params: &Value) -> Result<OnboardingLink> {
    validate_required(params, &["link_options", "link_type"])?;
    self
      .post_form("/v1/terminal/onboarding_links", params, None)
      .await
  }

  // ------------------------------------------------------------------
  // Readers
  // ------------------------------------------------------------------

  /// `POST /v1/terminal/readers` — register a reader.
  ///
  /// Required parameter: `registration_code`; optional `location`, `label`,
  /// `metadata`.
  pub async fn create_terminal_reader(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<TerminalReader> {
    validate_required(params, &["registration_code"])?;
    self
      .post_form("/v1/terminal/readers", params, idempotency_key)
      .await
  }

  /// `GET /v1/terminal/readers/{id}` — retrieve a reader.
  pub async fn retrieve_terminal_reader(&self, id: &str) -> Result<TerminalReader> {
    require_non_empty(id, "reader id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/terminal/readers/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/terminal/readers/{id}` — update a reader's label or metadata.
  pub async fn update_terminal_reader(&self, id: &str, params: &Value) -> Result<TerminalReader> {
    require_non_empty(id, "reader id")?;
    self
      .post_form(
        &format!("/v1/terminal/readers/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `DELETE /v1/terminal/readers/{id}` — delete a reader.
  pub async fn delete_terminal_reader(&self, id: &str) -> Result<TerminalReader> {
    require_non_empty(id, "reader id")?;
    self
      .delete_query(&format!("/v1/terminal/readers/{}", urlencoding_encode(id)), &[])
      .await
  }

  /// `GET /v1/terminal/readers` — list readers, optionally filtered by
  /// location, status or device type.
  pub async fn list_terminal_readers(
    &self,
    location: Option<&str>,
    status: Option<&str>,
    device_type: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<TerminalReader>> {
    let mut params = Vec::new();
    push_query(&mut params, "location", location);
    push_query(&mut params, "status", status);
    push_query(&mut params, "device_type", device_type);
    push_limit(&mut params, limit);
    self.get_query("/v1/terminal/readers", &params).await
  }

  async fn terminal_reader_action(
    &self,
    reader_id: &str,
    action: &str,
    params: &Value,
  ) -> Result<TerminalReader> {
    require_non_empty(reader_id, "reader id")?;
    self
      .post_form(
        &format!("/v1/terminal/readers/{}/{action}", urlencoding_encode(reader_id)),
        params,
        None,
      )
      .await
  }

  /// `POST /v1/terminal/readers/{id}/cancel_action` — cancel the reader's
  /// current action.
  pub async fn cancel_terminal_reader_action(&self, reader_id: &str) -> Result<TerminalReader> {
    self
      .terminal_reader_action(reader_id, "cancel_action", &serde_json::json!({}))
      .await
  }

  /// `POST /v1/terminal/readers/{id}/collect_inputs` — collect input on the
  /// reader.
  ///
  /// Required parameter: `inputs`.
  pub async fn collect_terminal_reader_inputs(
    &self,
    reader_id: &str,
    params: &Value,
  ) -> Result<TerminalReader> {
    validate_required(params, &["inputs"])?;
    self
      .terminal_reader_action(reader_id, "collect_inputs", params)
      .await
  }

  /// `POST /v1/terminal/readers/{id}/collect_payment_method` — collect a
  /// payment method for a PaymentIntent.
  ///
  /// Required parameter: `payment_intent`.
  pub async fn collect_terminal_reader_payment_method(
    &self,
    reader_id: &str,
    params: &Value,
  ) -> Result<TerminalReader> {
    validate_required(params, &["payment_intent"])?;
    self
      .terminal_reader_action(reader_id, "collect_payment_method", params)
      .await
  }

  /// `POST /v1/terminal/readers/{id}/confirm_payment_intent` — confirm a
  /// PaymentIntent on the reader.
  ///
  /// Required parameter: `payment_intent`.
  pub async fn confirm_terminal_reader_payment_intent(
    &self,
    reader_id: &str,
    params: &Value,
  ) -> Result<TerminalReader> {
    validate_required(params, &["payment_intent"])?;
    self
      .terminal_reader_action(reader_id, "confirm_payment_intent", params)
      .await
  }

  /// `POST /v1/terminal/readers/{id}/process_payment_intent` — process a
  /// PaymentIntent on the reader.
  ///
  /// Required parameter: `payment_intent`.
  pub async fn process_terminal_reader_payment_intent(
    &self,
    reader_id: &str,
    params: &Value,
  ) -> Result<TerminalReader> {
    validate_required(params, &["payment_intent"])?;
    self
      .terminal_reader_action(reader_id, "process_payment_intent", params)
      .await
  }

  /// `POST /v1/terminal/readers/{id}/process_setup_intent` — process a
  /// SetupIntent on the reader.
  ///
  /// Required parameters: `setup_intent` and `allow_redisplay`.
  pub async fn process_terminal_reader_setup_intent(
    &self,
    reader_id: &str,
    params: &Value,
  ) -> Result<TerminalReader> {
    validate_required(params, &["setup_intent", "allow_redisplay"])?;
    self
      .terminal_reader_action(reader_id, "process_setup_intent", params)
      .await
  }

  /// `POST /v1/terminal/readers/{id}/refund_payment` — refund a payment on
  /// the reader.
  pub async fn refund_terminal_reader_payment(
    &self,
    reader_id: &str,
    params: &Value,
  ) -> Result<TerminalReader> {
    self
      .terminal_reader_action(reader_id, "refund_payment", params)
      .await
  }

  /// `POST /v1/terminal/readers/{id}/set_reader_display` — set the reader's
  /// display content.
  ///
  /// Required parameter: `type` (`cart`, `checkout`, `receipt`, `tip`,
  /// `split`).
  pub async fn set_terminal_reader_display(&self, reader_id: &str, params: &Value) -> Result<TerminalReader> {
    validate_required(params, &["type"])?;
    self
      .terminal_reader_action(reader_id, "set_reader_display", params)
      .await
  }
}
