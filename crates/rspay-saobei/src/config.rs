//! Saobei (扫呗) client configuration.

use std::time::Duration;

use rspay_core::{Error, Result};

/// Saobei production API base URL.
pub const PROD_BASE_URL: &str = "https://pay.lcsw.cn/lcsw";
/// Saobei sandbox API base URL.
pub const SANDBOX_BASE_URL: &str = "http://test2.lcsw.cn:8117/lcsw";

/// Configuration for [`crate::SaobeiClient`].
#[derive(Clone)]
pub struct SaobeiConfig {
  pub(crate) inst_no: String,
  pub(crate) key: String,
  pub(crate) merchant_no: String,
  pub(crate) terminal_id: String,
  pub(crate) access_token: String,
  pub(crate) pay_ver: String,
  pub(crate) service_id: String,
  pub(crate) base_url: String,
  pub(crate) timeout: Duration,
}

impl std::fmt::Debug for SaobeiConfig {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("SaobeiConfig")
      .field("inst_no", &self.inst_no)
      .field("merchant_no", &self.merchant_no)
      .field("terminal_id", &self.terminal_id)
      .field("base_url", &self.base_url)
      .finish_non_exhaustive()
  }
}

impl SaobeiConfig {
  /// Create a production configuration.
  ///
  /// - `inst_no`: institution number
  /// - `key`: merchant token (reserved for future use)
  /// - `merchant_no`: merchant number
  /// - `terminal_id`: terminal id
  /// - `access_token`: platform access token
  pub fn new(
    inst_no: impl Into<String>,
    key: impl Into<String>,
    merchant_no: impl Into<String>,
    terminal_id: impl Into<String>,
    access_token: impl Into<String>,
  ) -> Result<Self> {
    let inst_no = inst_no.into();
    let merchant_no = merchant_no.into();
    let terminal_id = terminal_id.into();
    let access_token = access_token.into();
    if inst_no.trim().is_empty() {
      return Err(Error::config("Saobei inst_no must not be empty"));
    }
    if merchant_no.trim().is_empty() {
      return Err(Error::config("Saobei merchant_no must not be empty"));
    }
    if terminal_id.trim().is_empty() {
      return Err(Error::config("Saobei terminal_id must not be empty"));
    }
    if access_token.trim().is_empty() {
      return Err(Error::config("Saobei access_token must not be empty"));
    }
    Ok(Self {
      inst_no,
      key: key.into(),
      merchant_no,
      terminal_id,
      access_token,
      pay_ver: "201".to_string(),
      service_id: "015".to_string(),
      base_url: PROD_BASE_URL.to_string(),
      timeout: Duration::from_secs(30),
    })
  }

  /// Use the sandbox environment.
  #[must_use]
  pub fn sandbox(mut self) -> Self {
    self.base_url = SANDBOX_BASE_URL.to_string();
    self
  }

  /// Override the API base URL (e.g. a mock server in tests).
  #[must_use]
  pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
    self.base_url = base_url.into().trim_end_matches('/').to_string();
    self
  }

  /// Override the `pay_ver` parameter (defaults to `201`).
  #[must_use]
  pub fn pay_ver(mut self, pay_ver: impl Into<String>) -> Self {
    self.pay_ver = pay_ver.into();
    self
  }

  /// Override the `service_id` parameter (defaults to `015`).
  #[must_use]
  pub fn service_id(mut self, service_id: impl Into<String>) -> Self {
    self.service_id = service_id.into();
    self
  }

  /// Per-request HTTP timeout (defaults to 30 seconds).
  #[must_use]
  pub fn timeout(mut self, timeout: Duration) -> Self {
    self.timeout = timeout;
    self
  }

  /// Merchant number.
  pub fn merchant_no(&self) -> &str {
    &self.merchant_no
  }

  /// Merchant token (reserved for future use).
  pub fn key(&self) -> &str {
    &self.key
  }
}
