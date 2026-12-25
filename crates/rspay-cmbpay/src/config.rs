//! CMB (招商银行) aggregated payment configuration.

use std::time::Duration;

use sm2::dsa::{SigningKey, VerifyingKey};

use crate::crypto::{load_private_key_hex, load_public_key_base64};
use crate::endpoints::{HOST_PROD, HOST_UAT};
use rspay_core::{Error, Result};

/// Configuration for [`crate::CmbpayClient`].
#[derive(Clone)]
pub struct CmbpayConfig {
  pub(crate) host: String,
  pub(crate) app_id: String,
  pub(crate) app_secret: String,
  pub(crate) mer_id: String,
  pub(crate) private_key: SigningKey,
  pub(crate) cmb_public_key: VerifyingKey,
  pub(crate) notify_url: Option<String>,
  pub(crate) bill_check_host: Option<String>,
  pub(crate) timeout: Duration,
  pub(crate) verify_response: bool,
}

impl std::fmt::Debug for CmbpayConfig {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("CmbpayConfig")
      .field("host", &self.host)
      .field("app_id", &self.app_id)
      .field("mer_id", &self.mer_id)
      .field("verify_response", &self.verify_response)
      .finish_non_exhaustive()
  }
}

impl CmbpayConfig {
  /// Create a production configuration.
  ///
  /// - `app_id` / `app_secret`: platform credentials
  /// - `mer_id`: CMB merchant number
  /// - `private_key_hex`: 64-character hex SM2 private key
  /// - `cmb_public_key_base64`: base64 ASN.1 SM2 public key
  pub fn new(
    app_id: impl Into<String>,
    app_secret: impl Into<String>,
    mer_id: impl Into<String>,
    private_key_hex: impl AsRef<str>,
    cmb_public_key_base64: impl AsRef<str>,
  ) -> Result<Self> {
    Self::build(
      HOST_PROD.to_string(),
      app_id.into(),
      app_secret.into(),
      mer_id.into(),
      private_key_hex.as_ref(),
      cmb_public_key_base64.as_ref(),
    )
  }

  /// Create a UAT configuration.
  pub fn uat(
    app_id: impl Into<String>,
    app_secret: impl Into<String>,
    mer_id: impl Into<String>,
    private_key_hex: impl AsRef<str>,
    cmb_public_key_base64: impl AsRef<str>,
  ) -> Result<Self> {
    Self::build(
      HOST_UAT.to_string(),
      app_id.into(),
      app_secret.into(),
      mer_id.into(),
      private_key_hex.as_ref(),
      cmb_public_key_base64.as_ref(),
    )
  }

  fn build(
    host: String,
    app_id: String,
    app_secret: String,
    mer_id: String,
    private_key_hex: &str,
    cmb_public_key_base64: &str,
  ) -> Result<Self> {
    if app_id.trim().is_empty() || app_secret.trim().is_empty() {
      return Err(Error::config("CMB app_id/app_secret must not be empty"));
    }
    if mer_id.trim().is_empty() {
      return Err(Error::config("CMB mer_id must not be empty"));
    }
    let private_key = load_private_key_hex(private_key_hex)?;
    let cmb_public_key = load_public_key_base64(cmb_public_key_base64)?;
    Ok(Self {
      host,
      app_id,
      app_secret,
      mer_id,
      private_key,
      cmb_public_key,
      notify_url: None,
      bill_check_host: None,
      timeout: Duration::from_secs(30),
      verify_response: true,
    })
  }

  /// Override the API host (e.g. a mock server in tests).
  #[must_use]
  pub fn host(mut self, host: impl Into<String>) -> Self {
    self.host = host.into().trim_end_matches('/').to_string();
    self
  }

  /// Default asynchronous notification URL.
  #[must_use]
  pub fn notify_url(mut self, url: impl Into<String>) -> Self {
    self.notify_url = Some(url.into());
    self
  }

  /// Bill check host (e.g. [`crate::BILL_CHECK_HOST_PRD`] or [`crate::BILL_CHECK_HOST_UAT`]).
  ///
  /// The bill check endpoint lives on a different host/path than the payment APIs.
  #[must_use]
  pub fn bill_check_host(mut self, host: impl Into<String>) -> Self {
    self.bill_check_host = Some(host.into().trim_end_matches('/').to_string());
    self
  }

  /// Enable or disable response signature verification (enabled by default).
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

  /// Merchant id.
  pub fn mer_id(&self) -> &str {
    &self.mer_id
  }

  /// Configured bill check host, if any.
  pub fn bill_check_host_url(&self) -> Option<&str> {
    self.bill_check_host.as_deref()
  }
}
