//! Alipay client configuration.

use std::time::Duration;

use rspay_core::crypto::{Certificate, RsaSigner, RsaVerifier, root_cert_sn};
use rspay_core::{Error, Result};

use crate::sign::SignType;

/// Production Alipay gateway.
pub const PROD_GATEWAY: &str = "https://openapi.alipay.com/gateway.do";
/// Sandbox Alipay gateway.
pub const SANDBOX_GATEWAY: &str = "https://openapi-sandbox.dl.alipaydev.com/gateway.do";
/// Production Alipay OpenAPI v3 base URL.
pub const PROD_V3_BASE_URL: &str = "https://openapi.alipay.com";
/// Sandbox Alipay OpenAPI v3 base URL.
pub const SANDBOX_V3_BASE_URL: &str = "https://openapi-sandbox.dl.alipaydev.com";
/// Legacy MAPI gateway used by the `alipay.acquire.customs` family.
pub const PROD_MAPI_GATEWAY: &str = "https://mapi.alipay.com/gateway.do";

/// Configuration for [`crate::AlipayClient`] and [`crate::v3::AlipayV3Client`].
#[derive(Clone)]
pub struct AlipayConfig {
  pub(crate) app_id: String,
  pub(crate) signer: RsaSigner,
  pub(crate) verifier: RsaVerifier,
  pub(crate) sign_type: SignType,
  pub(crate) charset: String,
  pub(crate) gateway: String,
  pub(crate) v3_base_url: String,
  pub(crate) mapi_gateway: String,
  pub(crate) notify_url: Option<String>,
  pub(crate) return_url: Option<String>,
  pub(crate) app_auth_token: Option<String>,
  pub(crate) aes_key: Option<String>,
  pub(crate) app_cert_sn: Option<String>,
  pub(crate) alipay_root_cert_sn: Option<String>,
  pub(crate) alipay_cert_sn: Option<String>,
  pub(crate) timeout: Duration,
  pub(crate) verify_sync_response: bool,
}

impl std::fmt::Debug for AlipayConfig {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("AlipayConfig")
      .field("app_id", &self.app_id)
      .field("sign_type", &self.sign_type)
      .field("charset", &self.charset)
      .field("gateway", &self.gateway)
      .field("certificate_mode", &self.app_cert_sn.is_some())
      .field("verify_sync_response", &self.verify_sync_response)
      .finish_non_exhaustive()
  }
}

impl AlipayConfig {
  /// Create a production configuration in public-key mode.
  ///
  /// `private_key_pem` is the merchant application private key (PKCS#1 or
  /// PKCS#8, with or without PEM armour). `alipay_public_key_pem` is the
  /// Alipay public key downloaded from the open platform.
  pub fn new(
    app_id: impl Into<String>,
    private_key_pem: impl AsRef<str>,
    alipay_public_key_pem: impl AsRef<str>,
  ) -> Result<Self> {
    Self::build(
      app_id.into(),
      PROD_GATEWAY.to_string(),
      PROD_V3_BASE_URL.to_string(),
      private_key_pem.as_ref(),
      alipay_public_key_pem.as_ref(),
    )
  }

  /// Create a sandbox configuration in public-key mode.
  pub fn sandbox(
    app_id: impl Into<String>,
    private_key_pem: impl AsRef<str>,
    alipay_public_key_pem: impl AsRef<str>,
  ) -> Result<Self> {
    Self::build(
      app_id.into(),
      SANDBOX_GATEWAY.to_string(),
      SANDBOX_V3_BASE_URL.to_string(),
      private_key_pem.as_ref(),
      alipay_public_key_pem.as_ref(),
    )
  }

  fn build(
    app_id: String,
    gateway: String,
    v3_base_url: String,
    private_key_pem: &str,
    alipay_public_key_pem: &str,
  ) -> Result<Self> {
    if app_id.trim().is_empty() {
      return Err(Error::config("alipay app_id must not be empty"));
    }
    let signer = RsaSigner::from_pem(private_key_pem)?;
    let verifier = RsaVerifier::from_pem(alipay_public_key_pem)?;
    Ok(Self {
      app_id,
      signer,
      verifier,
      sign_type: SignType::Rsa2,
      charset: "utf-8".to_string(),
      gateway,
      v3_base_url,
      mapi_gateway: PROD_MAPI_GATEWAY.to_string(),
      notify_url: None,
      return_url: None,
      app_auth_token: None,
      aes_key: None,
      app_cert_sn: None,
      alipay_root_cert_sn: None,
      alipay_cert_sn: None,
      timeout: Duration::from_secs(30),
      verify_sync_response: true,
    })
  }

  /// Create a production configuration in public-key certificate mode.
  ///
  /// All three PEM documents are downloaded from the Alipay open platform:
  /// `app_cert_pem` (应用公钥证书), `alipay_public_cert_pem` (支付宝公钥证书)
  /// and `root_cert_pem` (支付宝根证书). The `app_cert_sn` and
  /// `alipay_root_cert_sn` values are derived automatically.
  pub fn with_certs(
    app_id: impl Into<String>,
    private_key_pem: impl AsRef<str>,
    app_cert_pem: impl AsRef<[u8]>,
    alipay_public_cert_pem: impl AsRef<[u8]>,
    root_cert_pem: impl AsRef<[u8]>,
  ) -> Result<Self> {
    Self::with_certs_and_gateway(
      app_id.into(),
      PROD_GATEWAY.to_string(),
      PROD_V3_BASE_URL.to_string(),
      private_key_pem.as_ref(),
      app_cert_pem.as_ref(),
      alipay_public_cert_pem.as_ref(),
      root_cert_pem.as_ref(),
    )
  }

  /// Create a sandbox configuration in public-key certificate mode.
  pub fn sandbox_with_certs(
    app_id: impl Into<String>,
    private_key_pem: impl AsRef<str>,
    app_cert_pem: impl AsRef<[u8]>,
    alipay_public_cert_pem: impl AsRef<[u8]>,
    root_cert_pem: impl AsRef<[u8]>,
  ) -> Result<Self> {
    Self::with_certs_and_gateway(
      app_id.into(),
      SANDBOX_GATEWAY.to_string(),
      SANDBOX_V3_BASE_URL.to_string(),
      private_key_pem.as_ref(),
      app_cert_pem.as_ref(),
      alipay_public_cert_pem.as_ref(),
      root_cert_pem.as_ref(),
    )
  }

  fn with_certs_and_gateway(
    app_id: String,
    gateway: String,
    v3_base_url: String,
    private_key_pem: &str,
    app_cert_pem: &[u8],
    alipay_public_cert_pem: &[u8],
    root_cert_pem: &[u8],
  ) -> Result<Self> {
    if app_id.trim().is_empty() {
      return Err(Error::config("alipay app_id must not be empty"));
    }
    let signer = RsaSigner::from_pem(private_key_pem)?;
    let app_cert = Certificate::from_pem(app_cert_pem)?;
    let alipay_cert = Certificate::from_pem(alipay_public_cert_pem)?;
    let verifier = alipay_cert.rsa_public_key()?;
    let root_sn = root_cert_sn(root_cert_pem)?;
    Ok(Self {
      app_id,
      signer,
      verifier,
      sign_type: SignType::Rsa2,
      charset: "utf-8".to_string(),
      gateway,
      v3_base_url,
      mapi_gateway: PROD_MAPI_GATEWAY.to_string(),
      notify_url: None,
      return_url: None,
      app_auth_token: None,
      aes_key: None,
      app_cert_sn: Some(app_cert.cert_sn()),
      alipay_root_cert_sn: Some(root_sn),
      alipay_cert_sn: Some(alipay_cert.cert_sn()),
      timeout: Duration::from_secs(30),
      verify_sync_response: true,
    })
  }

  /// Override the gateway URL (e.g. a mock server in tests).
  #[must_use]
  pub fn gateway(mut self, gateway: impl Into<String>) -> Self {
    self.gateway = gateway.into();
    self
  }

  /// Override the OpenAPI v3 base URL (e.g. a mock server in tests).
  ///
  /// v2 redirect URLs (App / H5 / Page) keep using [`Self::gateway`].
  #[must_use]
  pub fn v3_base_url(mut self, base_url: impl Into<String>) -> Self {
    self.v3_base_url = base_url.into().trim_end_matches('/').to_string();
    self
  }

  /// Override the legacy MAPI gateway URL (e.g. a mock server in tests).
  #[must_use]
  pub fn mapi_gateway(mut self, gateway: impl Into<String>) -> Self {
    self.mapi_gateway = gateway.into();
    self
  }

  /// Set the signature algorithm (defaults to [`SignType::Rsa2`]).
  #[must_use]
  pub fn sign_type(mut self, sign_type: SignType) -> Self {
    self.sign_type = sign_type;
    self
  }

  /// Set the request charset (defaults to `utf-8`).
  #[must_use]
  pub fn charset(mut self, charset: impl Into<String>) -> Self {
    self.charset = charset.into();
    self
  }

  /// Default asynchronous notification URL applied to every request.
  #[must_use]
  pub fn notify_url(mut self, url: impl Into<String>) -> Self {
    self.notify_url = Some(url.into());
    self
  }

  /// Default synchronous return URL applied to browser redirect requests.
  #[must_use]
  pub fn return_url(mut self, url: impl Into<String>) -> Self {
    self.return_url = Some(url.into());
    self
  }

  /// Set `app_auth_token` for third-party application authorization.
  #[must_use]
  pub fn app_auth_token(mut self, token: impl Into<String>) -> Self {
    self.app_auth_token = Some(token.into());
    self
  }

  /// Set the app AES key (base64-encoded 16/24/32-byte key) used to decrypt
  /// encrypted sensitive fields such as mobile phone numbers.
  #[must_use]
  pub fn aes_key(mut self, aes_key: impl Into<String>) -> Self {
    self.aes_key = Some(aes_key.into());
    self
  }

  /// Configured app AES key, if any.
  pub fn aes_key_value(&self) -> Option<&str> {
    self.aes_key.as_deref()
  }

  /// Per-request HTTP timeout (defaults to 30 seconds).
  #[must_use]
  pub fn timeout(mut self, timeout: Duration) -> Self {
    self.timeout = timeout;
    self
  }

  /// Enable or disable synchronous response signature verification.
  ///
  /// Enabled by default. When the response carries a `sign` field it is
  /// verified with the configured Alipay public key.
  #[must_use]
  pub fn verify_sync_response(mut self, verify: bool) -> Self {
    self.verify_sync_response = verify;
    self
  }

  /// Application ID.
  pub fn app_id(&self) -> &str {
    &self.app_id
  }

  /// Gateway URL currently configured.
  pub fn gateway_url(&self) -> &str {
    &self.gateway
  }

  /// OpenAPI v3 base URL currently configured.
  pub fn v3_base_url_value(&self) -> &str {
    &self.v3_base_url
  }

  /// Legacy MAPI gateway URL currently configured.
  pub fn mapi_gateway_url(&self) -> &str {
    &self.mapi_gateway
  }
}
