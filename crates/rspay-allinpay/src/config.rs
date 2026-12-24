//! Allinpay (通联支付) client configuration.

use std::time::Duration;

use rspay_core::crypto::{RsaSigner, RsaVerifier};
use rspay_core::{Error, Result};

/// Allinpay production API base URL.
pub const PROD_BASE_URL: &str = "https://vsp.allinpay.com/apiweb";
/// Allinpay sandbox API base URL.
pub const SANDBOX_BASE_URL: &str = "https://syb-test.allinpay.com/apiweb";

/// Configuration for [`crate::AllinpayClient`].
#[derive(Clone)]
pub struct AllinpayConfig {
  pub(crate) cus_id: String,
  pub(crate) app_id: String,
  pub(crate) org_id: Option<String>,
  pub(crate) signer: RsaSigner,
  pub(crate) verifier: RsaVerifier,
  pub(crate) base_url: String,
  pub(crate) notify_url: Option<String>,
  pub(crate) timeout: Duration,
  pub(crate) verify_response: bool,
}

impl std::fmt::Debug for AllinpayConfig {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("AllinpayConfig")
      .field("cus_id", &self.cus_id)
      .field("app_id", &self.app_id)
      .field("base_url", &self.base_url)
      .field("verify_response", &self.verify_response)
      .finish_non_exhaustive()
  }
}

impl AllinpayConfig {
  /// Create a production configuration.
  ///
  /// - `cus_id`: merchant id (实际交易商户号)
  /// - `app_id`: platform app id
  /// - `private_key_pem`: merchant RSA private key
  /// - `public_key_pem`: Allinpay RSA public key
  pub fn new(
    cus_id: impl Into<String>,
    app_id: impl Into<String>,
    private_key_pem: impl AsRef<str>,
    public_key_pem: impl AsRef<str>,
  ) -> Result<Self> {
    Self::build(
      cus_id.into(),
      app_id.into(),
      PROD_BASE_URL.to_string(),
      private_key_pem.as_ref(),
      public_key_pem.as_ref(),
    )
  }

  /// Create a sandbox configuration.
  pub fn sandbox(
    cus_id: impl Into<String>,
    app_id: impl Into<String>,
    private_key_pem: impl AsRef<str>,
    public_key_pem: impl AsRef<str>,
  ) -> Result<Self> {
    Self::build(
      cus_id.into(),
      app_id.into(),
      SANDBOX_BASE_URL.to_string(),
      private_key_pem.as_ref(),
      public_key_pem.as_ref(),
    )
  }

  fn build(
    cus_id: String,
    app_id: String,
    base_url: String,
    private_key_pem: &str,
    public_key_pem: &str,
  ) -> Result<Self> {
    if cus_id.trim().is_empty() {
      return Err(Error::config("Allinpay cus_id must not be empty"));
    }
    if app_id.trim().is_empty() {
      return Err(Error::config("Allinpay app_id must not be empty"));
    }
    let signer = RsaSigner::from_pem(private_key_pem)?;
    let verifier = RsaVerifier::from_pem(public_key_pem)?;
    Ok(Self {
      cus_id,
      app_id,
      org_id: None,
      signer,
      verifier,
      base_url,
      notify_url: None,
      timeout: Duration::from_secs(30),
      verify_response: true,
    })
  }

  /// Set the group / agent merchant id (`orgid`).
  #[must_use]
  pub fn org_id(mut self, org_id: impl Into<String>) -> Self {
    self.org_id = Some(org_id.into());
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
  pub fn cus_id(&self) -> &str {
    &self.cus_id
  }

  /// App id.
  pub fn app_id(&self) -> &str {
    &self.app_id
  }
}
