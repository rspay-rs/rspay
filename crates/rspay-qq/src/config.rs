//! QQ Pay client configuration.

use std::time::Duration;

use rspay_core::{Error, Result};

use crate::sign::SignType;

/// Production QQ Pay API base URL.
pub const PROD_BASE_URL: &str = "https://qpay.qq.com";
/// Production QQ Pay API (TLS client certificate required) base URL.
pub const PROD_TLS_BASE_URL: &str = "https://api.qpay.qq.com";

/// Configuration for [`crate::QqClient`].
#[derive(Clone)]
pub struct QqConfig {
  pub(crate) mch_id: String,
  pub(crate) api_key: String,
  pub(crate) sign_type: SignType,
  pub(crate) base_url: String,
  pub(crate) tls_base_url: String,
  pub(crate) notify_url: Option<String>,
  pub(crate) client_cert_pem: Option<Vec<u8>>,
  pub(crate) client_key_pem: Option<Vec<u8>>,
  pub(crate) timeout: Duration,
  pub(crate) verify_response: bool,
}

impl std::fmt::Debug for QqConfig {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("QqConfig")
      .field("mch_id", &self.mch_id)
      .field("sign_type", &self.sign_type)
      .field("base_url", &self.base_url)
      .field("tls_base_url", &self.tls_base_url)
      .field("verify_response", &self.verify_response)
      .finish_non_exhaustive()
  }
}

impl QqConfig {
  /// Create a configuration for the production environment.
  ///
  /// - `mch_id`: merchant id
  /// - `api_key`: API key (`API秘钥值`)
  pub fn new(mch_id: impl Into<String>, api_key: impl Into<String>) -> Result<Self> {
    let mch_id = mch_id.into();
    let api_key = api_key.into();
    if mch_id.trim().is_empty() {
      return Err(Error::config("QQ mch_id must not be empty"));
    }
    if api_key.trim().is_empty() {
      return Err(Error::config("QQ api_key must not be empty"));
    }
    Ok(Self {
      mch_id,
      api_key,
      sign_type: SignType::HmacSha256,
      base_url: PROD_BASE_URL.to_string(),
      tls_base_url: PROD_TLS_BASE_URL.to_string(),
      notify_url: None,
      client_cert_pem: None,
      client_key_pem: None,
      timeout: Duration::from_secs(30),
      verify_response: true,
    })
  }

  /// Override the API base URL (e.g. a mock server in tests).
  #[must_use]
  pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
    let base_url = base_url.into().trim_end_matches('/').to_string();
    self.tls_base_url.clone_from(&base_url);
    self.base_url = base_url;
    self
  }

  /// Override the TLS (client-certificate) API base URL.
  #[must_use]
  pub fn tls_base_url(mut self, base_url: impl Into<String>) -> Self {
    self.tls_base_url = base_url.into().trim_end_matches('/').to_string();
    self
  }

  /// Set the signature algorithm (defaults to `HMAC-SHA256`).
  #[must_use]
  pub fn sign_type(mut self, sign_type: SignType) -> Self {
    self.sign_type = sign_type;
    self
  }

  /// Default asynchronous notification URL.
  #[must_use]
  pub fn notify_url(mut self, url: impl Into<String>) -> Self {
    self.notify_url = Some(url.into());
    self
  }

  /// Configure the client certificate (`apiclient_cert.pem` + `apiclient_key.pem`)
  /// used by refund / reverse / red-packet APIs.
  #[must_use]
  pub fn client_certificate(mut self, cert_pem: impl Into<Vec<u8>>, key_pem: impl Into<Vec<u8>>) -> Self {
    self.client_cert_pem = Some(cert_pem.into());
    self.client_key_pem = Some(key_pem.into());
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
  pub fn mch_id(&self) -> &str {
    &self.mch_id
  }

  /// Signature type currently configured.
  pub fn sign_type_value(&self) -> SignType {
    self.sign_type
  }
}
