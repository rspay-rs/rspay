//! Douyin Pay client configuration.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use rspay_core::crypto::{RsaSigner, RsaVerifier};
use rspay_core::{Error, Result};

/// Production Douyin Pay API base URL.
pub const PROD_BASE_URL: &str = "https://api.douyinpay.com";

/// Default maximum allowed clock skew (seconds) for response timestamps.
pub const DEFAULT_TIMESTAMP_WINDOW: i64 = 5 * 60;

/// Configuration for [`crate::DouyinClient`].
#[derive(Clone)]
pub struct DouyinConfig {
  pub(crate) mch_id: String,
  pub(crate) app_id: Option<String>,
  pub(crate) serial_no: String,
  pub(crate) api_key: String,
  pub(crate) signer: RsaSigner,
  pub(crate) base_url: String,
  pub(crate) notify_url: Option<String>,
  pub(crate) platform_keys: Arc<RwLock<HashMap<String, RsaVerifier>>>,
  pub(crate) newest_platform_serial: Arc<RwLock<Option<String>>>,
  pub(crate) timestamp_window: i64,
  pub(crate) timeout: Duration,
  pub(crate) verify_response: bool,
}

impl std::fmt::Debug for DouyinConfig {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let keys: Vec<String> = self
      .platform_keys
      .read()
      .map(|map| map.keys().cloned().collect())
      .unwrap_or_default();
    f.debug_struct("DouyinConfig")
      .field("mch_id", &self.mch_id)
      .field("serial_no", &self.serial_no)
      .field("base_url", &self.base_url)
      .field("platform_keys", &keys)
      .field("verify_response", &self.verify_response)
      .finish_non_exhaustive()
  }
}

impl DouyinConfig {
  /// Create a configuration for the production API.
  ///
  /// - `mch_id`: merchant id
  /// - `serial_no`: merchant API certificate serial number
  /// - `api_key`: 32-byte interface encryption key (AES-256-GCM, used for
  ///   notification decryption)
  /// - `private_key_pem`: merchant API private key (`apiclient_key.pem`)
  pub fn new(
    mch_id: impl Into<String>,
    serial_no: impl Into<String>,
    api_key: impl Into<String>,
    private_key_pem: impl AsRef<str>,
  ) -> Result<Self> {
    let mch_id = mch_id.into();
    let serial_no = serial_no.into();
    let api_key = api_key.into();
    if mch_id.trim().is_empty() {
      return Err(Error::config("douyin mch_id must not be empty"));
    }
    if serial_no.trim().is_empty() {
      return Err(Error::config("douyin serial_no must not be empty"));
    }
    if api_key.len() != 32 {
      return Err(Error::config(format!(
        "douyin api_key must be exactly 32 bytes, got {}",
        api_key.len()
      )));
    }
    let signer = RsaSigner::from_pem(private_key_pem.as_ref())?;
    Ok(Self {
      mch_id,
      app_id: None,
      serial_no,
      api_key,
      signer,
      base_url: PROD_BASE_URL.to_string(),
      notify_url: None,
      platform_keys: Arc::new(RwLock::new(HashMap::new())),
      newest_platform_serial: Arc::new(RwLock::new(None)),
      timestamp_window: DEFAULT_TIMESTAMP_WINDOW,
      timeout: Duration::from_secs(30),
      verify_response: true,
    })
  }

  /// Override the API base URL (e.g. a mock server in tests).
  #[must_use]
  pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
    self.base_url = base_url.into().trim_end_matches('/').to_string();
    self
  }

  /// Set the app id used by order / settlement / transfer requests.
  #[must_use]
  pub fn app_id(mut self, app_id: impl Into<String>) -> Self {
    self.app_id = Some(app_id.into());
    self
  }

  /// App id, if configured.
  pub fn app_id_value(&self) -> Option<&str> {
    self.app_id.as_deref()
  }

  /// Default asynchronous notification URL applied to every request.
  #[must_use]
  pub fn notify_url(mut self, url: impl Into<String>) -> Self {
    self.notify_url = Some(url.into());
    self
  }

  /// Register a Douyin Pay platform certificate public key.
  ///
  /// `serial` matches the `Douyinpay-Serial` response header; the PEM may be an
  /// X.509 certificate (as downloaded from the merchant console) or a bare
  /// public key. The most recently registered key is used to encrypt
  /// sensitive fields.
  pub fn register_platform_key(
    &self,
    serial: impl Into<String>,
    public_key_pem: impl AsRef<str>,
  ) -> Result<()> {
    let verifier = RsaVerifier::from_pem(public_key_pem.as_ref())?;
    let serial = serial.into();
    let mut keys = self
      .platform_keys
      .write()
      .map_err(|_| Error::config("douyin platform key store lock poisoned"))?;
    keys.insert(serial.clone(), verifier);
    drop(keys);
    if let Ok(mut newest) = self.newest_platform_serial.write() {
      *newest = Some(serial);
    }
    Ok(())
  }

  /// Builder-style variant of [`Self::register_platform_key`].
  pub fn with_platform_key(self, serial: impl Into<String>, public_key_pem: impl AsRef<str>) -> Result<Self> {
    self.register_platform_key(serial, public_key_pem)?;
    Ok(self)
  }

  /// Look up a registered platform verifier by `Douyinpay-Serial`.
  pub(crate) fn platform_verifier(&self, serial: &str) -> Option<RsaVerifier> {
    self
      .platform_keys
      .read()
      .ok()
      .and_then(|keys| keys.get(serial).cloned())
  }

  /// Serial number of the most recently registered platform certificate.
  pub fn newest_platform_serial(&self) -> Option<String> {
    self
      .newest_platform_serial
      .read()
      .ok()
      .and_then(|serial| serial.clone())
  }

  /// Whether any platform key is registered.
  pub fn has_platform_keys(&self) -> bool {
    self.platform_keys.read().is_ok_and(|keys| !keys.is_empty())
  }

  /// Enable or disable response / notification signature verification
  /// (enabled by default).
  #[must_use]
  pub fn verify_response(mut self, verify: bool) -> Self {
    self.verify_response = verify;
    self
  }

  /// Maximum allowed difference (seconds) between `Douyinpay-Timestamp` and
  /// the local clock. Values `<= 0` disable the check.
  #[must_use]
  pub fn timestamp_window(mut self, seconds: i64) -> Self {
    self.timestamp_window = seconds;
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

  /// Merchant certificate serial number.
  pub fn serial_no(&self) -> &str {
    &self.serial_no
  }

  /// API encryption key bytes.
  pub(crate) fn api_key_bytes(&self) -> &[u8] {
    self.api_key.as_bytes()
  }
}
