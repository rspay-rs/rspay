//! Lakala client configuration.

use std::time::Duration;

use rspay_core::{Error, Result};

/// Lakala production API base URL.
pub const PROD_BASE_URL: &str = "https://pay.lakala-japan.com";

/// Configuration for [`crate::LakalaClient`].
#[derive(Clone)]
pub struct LakalaConfig {
  pub(crate) partner_code: String,
  pub(crate) credential_code: String,
  pub(crate) base_url: String,
  pub(crate) notify_url: Option<String>,
  pub(crate) timeout: Duration,
}

impl std::fmt::Debug for LakalaConfig {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("LakalaConfig")
      .field("partner_code", &self.partner_code)
      .field("base_url", &self.base_url)
      .field("notify_url", &self.notify_url)
      .finish_non_exhaustive()
  }
}

impl LakalaConfig {
  /// Create a production configuration.
  pub fn new(partner_code: impl Into<String>, credential_code: impl Into<String>) -> Result<Self> {
    let partner_code = partner_code.into();
    let credential_code = credential_code.into();
    if partner_code.trim().is_empty() {
      return Err(Error::config("Lakala partner_code must not be empty"));
    }
    if credential_code.trim().is_empty() {
      return Err(Error::config("Lakala credential_code must not be empty"));
    }
    Ok(Self {
      partner_code,
      credential_code,
      base_url: PROD_BASE_URL.to_string(),
      notify_url: None,
      timeout: Duration::from_secs(30),
    })
  }

  /// Override the API base URL (e.g. a mock server in tests).
  #[must_use]
  pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
    self.base_url = base_url.into().trim_end_matches('/').to_string();
    self
  }

  /// Default asynchronous notification URL.
  #[must_use]
  pub fn notify_url(mut self, url: impl Into<String>) -> Self {
    self.notify_url = Some(url.into());
    self
  }

  /// Per-request HTTP timeout (defaults to 30 seconds).
  #[must_use]
  pub fn timeout(mut self, timeout: Duration) -> Self {
    self.timeout = timeout;
    self
  }

  /// Merchant code.
  pub fn partner_code(&self) -> &str {
    &self.partner_code
  }
}
