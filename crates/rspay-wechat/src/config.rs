//! WeChat Pay v3 client configuration.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use rspay_core::crypto::{RsaSigner, RsaVerifier};
use rspay_core::{Error, Result};

use crate::cert::PlatformCertificate;

/// Production WeChat Pay API v3 base URL.
pub const PROD_BASE_URL: &str = "https://api.mch.weixin.qq.com";
/// QQ mini-program H5 pay host.
pub const QQ_BASE_URL: &str = "https://api.q.qq.com";

/// Configuration for [`crate::WechatClient`].
///
/// Cloning shares the platform key store, so certificates downloaded by one
/// clone are immediately visible to every other clone (and to requests in
/// flight).
#[derive(Clone)]
pub struct WechatConfig {
  pub(crate) mch_id: String,
  pub(crate) app_id: String,
  pub(crate) serial_no: String,
  pub(crate) api_v3_key: String,
  pub(crate) signer: RsaSigner,
  pub(crate) base_url: String,
  pub(crate) qq_base_url: String,
  pub(crate) notify_url: Option<String>,
  pub(crate) platform_keys: Arc<RwLock<HashMap<String, RsaVerifier>>>,
  pub(crate) platform_certs: Arc<RwLock<HashMap<String, PlatformCertificate>>>,
  pub(crate) auto_refresh_started: Arc<std::sync::atomic::AtomicBool>,
  pub(crate) timeout: Duration,
  pub(crate) verify_response: bool,
  pub(crate) auto_refresh_certs: bool,
}

impl std::fmt::Debug for WechatConfig {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let keys: Vec<String> = self
      .platform_keys
      .read()
      .map(|map| map.keys().cloned().collect())
      .unwrap_or_default();
    f.debug_struct("WechatConfig")
      .field("mch_id", &self.mch_id)
      .field("app_id", &self.app_id)
      .field("serial_no", &self.serial_no)
      .field("base_url", &self.base_url)
      .field("platform_keys", &keys)
      .field("verify_response", &self.verify_response)
      .finish_non_exhaustive()
  }
}

impl WechatConfig {
  /// Create a configuration for the production API.
  ///
  /// - `mch_id`: merchant id
  /// - `app_id`: appid bound to the merchant
  /// - `serial_no`: merchant API certificate serial number
  /// - `api_v3_key`: 32-byte APIv3 key
  /// - `private_key_pem`: merchant API private key (`apiclient_key.pem`, PKCS#8 or PKCS#1)
  pub fn new(
    mch_id: impl Into<String>,
    app_id: impl Into<String>,
    serial_no: impl Into<String>,
    api_v3_key: impl Into<String>,
    private_key_pem: impl AsRef<str>,
  ) -> Result<Self> {
    Self::build(
      mch_id.into(),
      app_id.into(),
      serial_no.into(),
      api_v3_key.into(),
      PROD_BASE_URL.to_string(),
      private_key_pem.as_ref(),
    )
  }

  fn build(
    mch_id: String,
    app_id: String,
    serial_no: String,
    api_v3_key: String,
    base_url: String,
    private_key_pem: &str,
  ) -> Result<Self> {
    if mch_id.trim().is_empty() {
      return Err(Error::config("wechat mch_id must not be empty"));
    }
    if app_id.trim().is_empty() {
      return Err(Error::config("wechat app_id must not be empty"));
    }
    if serial_no.trim().is_empty() {
      return Err(Error::config("wechat serial_no must not be empty"));
    }
    if api_v3_key.len() != 32 {
      return Err(Error::config(format!(
        "wechat api_v3_key must be exactly 32 bytes, got {}",
        api_v3_key.len()
      )));
    }
    let signer = RsaSigner::from_pem(private_key_pem)?;
    Ok(Self {
      mch_id,
      app_id,
      serial_no,
      api_v3_key,
      signer,
      base_url,
      qq_base_url: QQ_BASE_URL.to_string(),
      notify_url: None,
      platform_keys: Arc::new(RwLock::new(HashMap::new())),
      platform_certs: Arc::new(RwLock::new(HashMap::new())),
      auto_refresh_started: Arc::new(std::sync::atomic::AtomicBool::new(false)),
      timeout: Duration::from_secs(30),
      verify_response: true,
      auto_refresh_certs: false,
    })
  }

  /// Override the API base URL (e.g. a mock server in tests).
  #[must_use]
  pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
    self.base_url = base_url.into().trim_end_matches('/').to_string();
    self
  }

  /// Override the QQ mini-program H5 pay host (defaults to [`QQ_BASE_URL`]).
  #[must_use]
  pub fn qq_base_url(mut self, base_url: impl Into<String>) -> Self {
    self.qq_base_url = base_url.into().trim_end_matches('/').to_string();
    self
  }

  /// Default asynchronous notification URL applied to every request.
  #[must_use]
  pub fn notify_url(mut self, url: impl Into<String>) -> Self {
    self.notify_url = Some(url.into());
    self
  }

  /// Register a WeChat platform public key (or WeChat Pay public key) for
  /// response and notification signature verification.
  ///
  /// `serial` is the value carried in the `Wechatpay-Serial` header, i.e. the
  /// platform certificate serial number or a `PUB_KEY_ID_...` id.
  ///
  /// The public key may be an X.509 certificate PEM (as downloaded from
  /// `GET /v3/certificates`) or a bare/SPKI public key PEM.
  pub fn register_platform_key(
    &self,
    serial: impl Into<String>,
    public_key_pem: impl AsRef<str>,
  ) -> Result<()> {
    let verifier = RsaVerifier::from_pem(public_key_pem.as_ref())?;
    let mut keys = self
      .platform_keys
      .write()
      .map_err(|_| Error::config("wechat platform key store lock poisoned"))?;
    keys.insert(serial.into(), verifier);
    Ok(())
  }

  /// Builder-style variant of [`Self::register_platform_key`].
  pub fn with_platform_key(self, serial: impl Into<String>, public_key_pem: impl AsRef<str>) -> Result<Self> {
    self.register_platform_key(serial, public_key_pem)?;
    Ok(self)
  }

  /// Look up a registered platform verifier by `Wechatpay-Serial`.
  pub(crate) fn platform_verifier(&self, serial: &str) -> Option<RsaVerifier> {
    self
      .platform_keys
      .read()
      .ok()
      .and_then(|keys| keys.get(serial).cloned())
  }

  /// Store a downloaded platform certificate (and its verifier).
  pub(crate) fn store_platform_certificate(&self, cert: PlatformCertificate) -> Result<()> {
    let verifier = cert.verifier()?;
    let mut keys = self
      .platform_keys
      .write()
      .map_err(|_| Error::config("wechat platform key store lock poisoned"))?;
    keys.insert(cert.serial_no.clone(), verifier);
    drop(keys);
    let mut certs = self
      .platform_certs
      .write()
      .map_err(|_| Error::config("wechat platform cert store lock poisoned"))?;
    certs.insert(cert.serial_no.clone(), cert);
    Ok(())
  }

  /// Snapshot of all known platform certificates.
  pub fn platform_certificates(&self) -> Vec<PlatformCertificate> {
    self
      .platform_certs
      .read()
      .map(|certs| certs.values().cloned().collect())
      .unwrap_or_default()
  }

  /// Whether any platform key is registered.
  pub fn has_platform_keys(&self) -> bool {
    self.platform_keys.read().is_ok_and(|keys| !keys.is_empty())
  }

  /// Enable or disable response / notification signature verification.
  ///
  /// Verification is enabled by default and requires the matching platform
  /// key to be registered.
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

  /// Automatically download platform certificates and refresh them every 12
  /// hours once the client is built.
  ///
  /// Equivalent to calling `client.refresh_platform_certificates()` and
  /// `client.auto_refresh_platform_certificates()` right after construction.
  #[must_use]
  pub fn auto_refresh_platform_certs(mut self, enabled: bool) -> Self {
    self.auto_refresh_certs = enabled;
    self
  }

  /// Merchant id.
  pub fn mch_id(&self) -> &str {
    &self.mch_id
  }

  /// App id.
  pub fn app_id(&self) -> &str {
    &self.app_id
  }

  /// Merchant certificate serial number.
  pub fn serial_no(&self) -> &str {
    &self.serial_no
  }

  /// APIv3 key bytes.
  pub(crate) fn api_v3_key_bytes(&self) -> &[u8] {
    self.api_v3_key.as_bytes()
  }
}
