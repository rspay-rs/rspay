//! WeChat Pay v2 (XML) client configuration.

use std::time::Duration;

use rspay_core::{Error, Result};

use crate::v2::sign::SignType;

/// Production WeChat Pay v2 API base URL.
pub const PROD_BASE_URL: &str = "https://api.mch.weixin.qq.com";
/// Production WeChat Pay v2 API backup base URL.
pub const PROD_BASE_URL_2: &str = "https://api2.mch.weixin.qq.com";
/// Southeast Asia WeChat Pay v2 API base URL.
pub const HK_BASE_URL: &str = "https://apihk.mch.weixin.qq.com";
/// Other countries WeChat Pay v2 API base URL.
pub const US_BASE_URL: &str = "https://apius.mch.weixin.qq.com";
/// Sandbox sign-key endpoint.
pub const SANDBOX_SIGN_KEY_URL: &str = "https://api.mch.weixin.qq.com/sandboxnew/pay/getsignkey";
/// Fraud (RSA public key) API base URL.
pub const FRAUD_BASE_URL: &str = "https://fraud.mch.weixin.qq.com";
/// WeChat Open Platform OAuth2 API base URL.
pub const OAUTH2_BASE_URL: &str = "https://api.weixin.qq.com";

/// Configuration for [`crate::v2::WechatV2Client`].
#[derive(Clone)]
pub struct WechatV2Config {
  pub(super) app_id: String,
  pub(super) mch_id: String,
  pub(super) api_key: String,
  pub(super) sign_type: SignType,
  pub(super) base_url: String,
  pub(super) sandbox_sign_key_url: String,
  pub(super) fraud_base_url: String,
  pub(super) oauth2_base_url: String,
  pub(super) sandbox: bool,
  pub(super) notify_url: Option<String>,
  pub(super) client_cert_pem: Option<Vec<u8>>,
  pub(super) client_key_pem: Option<Vec<u8>>,
  pub(super) timeout: Duration,
  pub(super) verify_response: bool,
}

impl std::fmt::Debug for WechatV2Config {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("WechatV2Config")
      .field("app_id", &self.app_id)
      .field("mch_id", &self.mch_id)
      .field("sign_type", &self.sign_type)
      .field("base_url", &self.base_url)
      .field("oauth2_base_url", &self.oauth2_base_url)
      .field("has_client_certificate", &self.client_cert_pem.is_some())
      .field("verify_response", &self.verify_response)
      .finish_non_exhaustive()
  }
}

impl WechatV2Config {
  /// Create a configuration for the production API.
  ///
  /// - `app_id`: appid bound to the merchant
  /// - `mch_id`: merchant id
  /// - `api_key`: API key (`API秘钥`, 32 characters)
  pub fn new(
    app_id: impl Into<String>,
    mch_id: impl Into<String>,
    api_key: impl Into<String>,
  ) -> Result<Self> {
    let app_id = app_id.into();
    let mch_id = mch_id.into();
    let api_key = api_key.into();
    if app_id.trim().is_empty() {
      return Err(Error::config("wechat app_id must not be empty"));
    }
    if mch_id.trim().is_empty() {
      return Err(Error::config("wechat mch_id must not be empty"));
    }
    if api_key.trim().is_empty() {
      return Err(Error::config("wechat api_key must not be empty"));
    }
    Ok(Self {
      app_id,
      mch_id,
      api_key,
      sign_type: SignType::Md5,
      base_url: PROD_BASE_URL.to_string(),
      sandbox_sign_key_url: SANDBOX_SIGN_KEY_URL.to_string(),
      fraud_base_url: FRAUD_BASE_URL.to_string(),
      oauth2_base_url: OAUTH2_BASE_URL.to_string(),
      sandbox: false,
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
    self.base_url = base_url.into().trim_end_matches('/').to_string();
    self
  }

  /// Override the sandbox sign-key endpoint URL.
  #[must_use]
  pub fn sandbox_sign_key_url(mut self, url: impl Into<String>) -> Self {
    self.sandbox_sign_key_url = url.into();
    self
  }

  /// Enable the WeChat Pay sandbox environment.
  ///
  /// Supported payment endpoints are rewritten to `/sandboxnew/...` and signed
  /// with the sandbox API key fetched from `/sandboxnew/pay/getsignkey`
  /// (cached for the lifetime of the client).
  #[must_use]
  pub fn sandbox(mut self, enabled: bool) -> Self {
    self.sandbox = enabled;
    self
  }

  /// Override the fraud API base URL (used by `getpublickey`).
  #[must_use]
  pub fn fraud_base_url(mut self, base_url: impl Into<String>) -> Self {
    self.fraud_base_url = base_url.into().trim_end_matches('/').to_string();
    self
  }

  /// Override the WeChat Open Platform OAuth2 API base URL
  /// (`https://api.weixin.qq.com` by default).
  #[must_use]
  pub fn oauth2_base_url(mut self, base_url: impl Into<String>) -> Self {
    self.oauth2_base_url = base_url.into().trim_end_matches('/').to_string();
    self
  }

  /// Set the default signature algorithm (defaults to `MD5`).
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
  /// used by refund / reverse / profit-sharing / transfer / red-packet APIs.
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

  /// App id.
  pub fn app_id(&self) -> &str {
    &self.app_id
  }

  /// Merchant id.
  pub fn mch_id(&self) -> &str {
    &self.mch_id
  }
}
