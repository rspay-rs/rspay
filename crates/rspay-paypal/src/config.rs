//! PayPal REST API client configuration.

use std::time::Duration;

use rspay_core::{Error, Result};

/// PayPal production API base URL.
pub const PROD_BASE_URL: &str = "https://api-m.paypal.com";
/// PayPal sandbox API base URL.
pub const SANDBOX_BASE_URL: &str = "https://api-m.sandbox.paypal.com";

/// Configuration for [`crate::PaypalClient`].
#[derive(Clone)]
pub struct PaypalConfig {
  pub(crate) client_id: String,
  pub(crate) client_secret: String,
  pub(crate) base_url: String,
  pub(crate) timeout: Duration,
  pub(crate) webhook_id: Option<String>,
  pub(crate) auto_refresh_token: bool,
}

impl std::fmt::Debug for PaypalConfig {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("PaypalConfig")
      .field("client_id", &self.client_id)
      .field("base_url", &self.base_url)
      .field("webhook_id", &self.webhook_id)
      .field("auto_refresh_token", &self.auto_refresh_token)
      .finish_non_exhaustive()
  }
}

impl PaypalConfig {
  /// Create a production configuration.
  pub fn new(client_id: impl Into<String>, client_secret: impl Into<String>) -> Result<Self> {
    Self::build(client_id.into(), client_secret.into(), PROD_BASE_URL.to_string())
  }

  /// Create a sandbox configuration.
  pub fn sandbox(client_id: impl Into<String>, client_secret: impl Into<String>) -> Result<Self> {
    Self::build(
      client_id.into(),
      client_secret.into(),
      SANDBOX_BASE_URL.to_string(),
    )
  }

  fn build(client_id: String, client_secret: String, base_url: String) -> Result<Self> {
    if client_id.trim().is_empty() {
      return Err(Error::config("PayPal client_id must not be empty"));
    }
    if client_secret.trim().is_empty() {
      return Err(Error::config("PayPal client_secret must not be empty"));
    }
    Ok(Self {
      client_id,
      client_secret,
      base_url,
      timeout: Duration::from_secs(30),
      webhook_id: None,
      auto_refresh_token: true,
    })
  }

  /// Override the API base URL (e.g. a mock server in tests).
  #[must_use]
  pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
    self.base_url = base_url.into().trim_end_matches('/').to_string();
    self
  }

  /// Webhook id used by `verify_webhook_signature`.
  #[must_use]
  pub fn webhook_id(mut self, webhook_id: impl Into<String>) -> Self {
    self.webhook_id = Some(webhook_id.into());
    self
  }

  /// Enable or disable the background token refresh task (enabled by default).
  #[must_use]
  pub fn auto_refresh_token(mut self, enabled: bool) -> Self {
    self.auto_refresh_token = enabled;
    self
  }

  /// Per-request HTTP timeout (defaults to 30 seconds).
  #[must_use]
  pub fn timeout(mut self, timeout: Duration) -> Self {
    self.timeout = timeout;
    self
  }

  /// Client id.
  pub fn client_id(&self) -> &str {
    &self.client_id
  }

  /// Base URL currently configured.
  pub fn base_url_value(&self) -> &str {
    &self.base_url
  }
}
