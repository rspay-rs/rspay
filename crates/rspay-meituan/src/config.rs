//! Meituan Pay (美团支付) client configuration.

use std::time::Duration;

use rspay_core::{Error, Result};

/// Meituan Pay production API base URL.
pub const PROD_BASE_URL: &str = "https://openpay.meituan.com";
/// Meituan Pay test environment base URL.
pub const TEST_BASE_URL: &str = "http://openpay.zc.st.meituan.com";
/// Meituan Pay cashier page URL for JSAPI / mini program payments.
pub const CASHIER_BASE_URL: &str = "https://openpay.meituan.com/pay/";

/// Configuration for [`crate::MeituanClient`].
#[derive(Clone)]
pub struct MeituanConfig {
  pub(crate) app_id: String,
  pub(crate) app_secret: String,
  pub(crate) merchant_id: String,
  pub(crate) base_url: String,
  pub(crate) notify_url: Option<String>,
  pub(crate) timeout: Duration,
  pub(crate) verify_response: bool,
}

impl std::fmt::Debug for MeituanConfig {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("MeituanConfig")
      .field("app_id", &self.app_id)
      .field("merchant_id", &self.merchant_id)
      .field("base_url", &self.base_url)
      .field("verify_response", &self.verify_response)
      .finish_non_exhaustive()
  }
}

impl MeituanConfig {
  /// Create a production configuration.
  ///
  /// - `app_id`: app id assigned by the Meituan open platform
  /// - `app_secret`: app secret used for SHA-256 signing
  /// - `merchant_id`: merchant id (美团 POI id)
  pub fn new(
    app_id: impl Into<String>,
    app_secret: impl Into<String>,
    merchant_id: impl Into<String>,
  ) -> Result<Self> {
    let app_id = app_id.into();
    let app_secret = app_secret.into();
    let merchant_id = merchant_id.into();
    if app_id.trim().is_empty() {
      return Err(Error::config("Meituan app_id must not be empty"));
    }
    if app_secret.trim().is_empty() {
      return Err(Error::config("Meituan app_secret must not be empty"));
    }
    if merchant_id.trim().is_empty() {
      return Err(Error::config("Meituan merchant_id must not be empty"));
    }
    Ok(Self {
      app_id,
      app_secret,
      merchant_id,
      base_url: PROD_BASE_URL.to_string(),
      notify_url: None,
      timeout: Duration::from_secs(30),
      verify_response: true,
    })
  }

  /// Use the Meituan test environment.
  #[must_use]
  pub fn sandbox(mut self) -> Self {
    self.base_url = TEST_BASE_URL.to_string();
    self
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

  /// Enable or disable response / notification signature verification
  /// (enabled by default).
  #[must_use]
  pub fn verify_response(mut self, verify: bool) -> Self {
    self.verify_response = verify;
    self
  }

  /// Per-request HTTP timeout (defaults to 30 seconds).
  #[must_use]
  pub fn timeout(mut self, timeout: Duration) -> Self {
    self.timeout = timeout;
    self
  }

  /// App id.
  pub fn app_id(&self) -> &str {
    &self.app_id
  }

  /// Merchant id.
  pub fn merchant_id(&self) -> &str {
    &self.merchant_id
  }
}
