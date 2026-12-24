//! Apple App Store Server API configuration.

use std::time::Duration;

use p256::ecdsa::SigningKey;
use rspay_core::{Error, Result};

use crate::jwt::parse_ec_private_key;
use crate::models::AppleEnvironment;

/// Apple Root CA - G3 (DER), used to verify App Store Server Notification JWS
/// certificate chains.
pub const APPLE_ROOT_CA_G3_DER: &[u8] = include_bytes!("../assets/apple_root_ca_g3.der");

/// Configuration for [`crate::AppleClient`].
#[derive(Clone)]
pub struct AppleConfig {
  pub(crate) issuer_id: String,
  pub(crate) bundle_id: String,
  pub(crate) key_id: String,
  pub(crate) signing_key: SigningKey,
  pub(crate) environment: AppleEnvironment,
  pub(crate) base_url: Option<String>,
  pub(crate) timeout: Duration,
}

impl std::fmt::Debug for AppleConfig {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("AppleConfig")
      .field("issuer_id", &self.issuer_id)
      .field("bundle_id", &self.bundle_id)
      .field("key_id", &self.key_id)
      .field("environment", &self.environment)
      .finish_non_exhaustive()
  }
}

impl AppleConfig {
  /// Create a configuration for the App Store Server API.
  ///
  /// - `issuer_id`: issuer ID from App Store Connect
  /// - `bundle_id`: app bundle ID
  /// - `key_id`: private key ID (`kid`)
  /// - `private_key_pem`: PKCS#8 or SEC1 P-256 private key PEM
  pub fn new(
    issuer_id: impl Into<String>,
    bundle_id: impl Into<String>,
    key_id: impl Into<String>,
    private_key_pem: impl AsRef<str>,
  ) -> Result<Self> {
    let issuer_id = issuer_id.into();
    let bundle_id = bundle_id.into();
    let key_id = key_id.into();
    if issuer_id.trim().is_empty() {
      return Err(Error::config("Apple issuer_id must not be empty"));
    }
    if bundle_id.trim().is_empty() {
      return Err(Error::config("Apple bundle_id must not be empty"));
    }
    if key_id.trim().is_empty() {
      return Err(Error::config("Apple key_id must not be empty"));
    }
    let signing_key = parse_ec_private_key(private_key_pem.as_ref())?;
    Ok(Self {
      issuer_id,
      bundle_id,
      key_id,
      signing_key,
      environment: AppleEnvironment::Production,
      base_url: None,
      timeout: Duration::from_secs(30),
    })
  }

  /// Use the sandbox environment.
  #[must_use]
  pub fn sandbox(mut self) -> Self {
    self.environment = AppleEnvironment::Sandbox;
    self
  }

  /// Set the environment explicitly.
  #[must_use]
  pub fn environment(mut self, environment: AppleEnvironment) -> Self {
    self.environment = environment;
    self
  }

  /// Override the App Store Server API base URL (e.g. a mock server in tests).
  #[must_use]
  pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
    self.base_url = Some(base_url.into().trim_end_matches('/').to_string());
    self
  }

  /// Per-request HTTP timeout (defaults to 30 seconds).
  #[must_use]
  pub fn timeout(mut self, timeout: Duration) -> Self {
    self.timeout = timeout;
    self
  }

  /// Issuer id.
  pub fn issuer_id(&self) -> &str {
    &self.issuer_id
  }

  /// Bundle id.
  pub fn bundle_id(&self) -> &str {
    &self.bundle_id
  }

  /// Key id.
  pub fn key_id(&self) -> &str {
    &self.key_id
  }

  /// Current environment.
  pub fn environment_value(&self) -> AppleEnvironment {
    self.environment
  }
}
