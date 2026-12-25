//! JD Pay (京东支付) client configuration.

use std::time::Duration;

use rspay_core::crypto::{RsaSigner, RsaVerifier};
use rspay_core::{Error, Result};

use crate::crypto::decode_des_key;

/// JD Pay XML API base URL.
pub const PROD_BASE_URL: &str = "https://paygate.jd.com";
/// JD Pay PC (web) cashier form URL.
pub const PC_SAVE_ORDER_URL: &str = "https://wepay.jd.com/jdpay/saveOrder";
/// JD Pay H5 (mobile web) cashier form URL.
pub const H5_SAVE_ORDER_URL: &str = "https://h5pay.jd.com/jdpay/saveOrder";

/// Configuration for [`crate::JdpayClient`].
#[derive(Clone)]
pub struct JdpayConfig {
  pub(crate) merchant: String,
  pub(crate) des_key_b64: String,
  pub(crate) des_key: [u8; 24],
  pub(crate) md5_key: Option<String>,
  pub(crate) app_id: Option<String>,
  pub(crate) signer: RsaSigner,
  pub(crate) verifier: RsaVerifier,
  pub(crate) base_url: String,
  pub(crate) pc_pay_url: String,
  pub(crate) h5_pay_url: String,
  pub(crate) notify_url: Option<String>,
  pub(crate) timeout: Duration,
  pub(crate) verify_response: bool,
}

impl std::fmt::Debug for JdpayConfig {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("JdpayConfig")
      .field("merchant", &self.merchant)
      .field("base_url", &self.base_url)
      .field("pc_pay_url", &self.pc_pay_url)
      .field("h5_pay_url", &self.h5_pay_url)
      .field("verify_response", &self.verify_response)
      .finish_non_exhaustive()
  }
}

impl JdpayConfig {
  /// Create a production configuration.
  ///
  /// - `merchant`: JD Pay merchant number (商户号)
  /// - `des_key`: base64-encoded 24-byte 3DES key (商户 DES 密钥)
  /// - `private_key_pem`: merchant RSA private key (PKCS#1 or PKCS#8)
  /// - `public_key_pem`: JD Pay platform RSA public key
  pub fn new(
    merchant: impl Into<String>,
    des_key: impl Into<String>,
    private_key_pem: impl AsRef<str>,
    public_key_pem: impl AsRef<str>,
  ) -> Result<Self> {
    let merchant = merchant.into();
    if merchant.trim().is_empty() {
      return Err(Error::config("JD Pay merchant must not be empty"));
    }
    let des_key_b64 = des_key.into();
    let des_key = decode_des_key(&des_key_b64)?;
    let signer = RsaSigner::from_pem(private_key_pem.as_ref())?;
    let verifier = RsaVerifier::from_pem(public_key_pem.as_ref())?;
    Ok(Self {
      merchant,
      des_key_b64,
      des_key,
      md5_key: None,
      app_id: None,
      signer,
      verifier,
      base_url: PROD_BASE_URL.to_string(),
      pc_pay_url: PC_SAVE_ORDER_URL.to_string(),
      h5_pay_url: H5_SAVE_ORDER_URL.to_string(),
      notify_url: None,
      timeout: Duration::from_secs(30),
      verify_response: true,
    })
  }

  /// Set the APP SDK `appId` returned in APP payment parameters.
  #[must_use]
  pub fn app_id(mut self, app_id: impl Into<String>) -> Self {
    self.app_id = Some(app_id.into());
    self
  }

  /// Set the APP SDK MD5 key used to compute `signData`.
  #[must_use]
  pub fn md5_key(mut self, md5_key: impl Into<String>) -> Self {
    self.md5_key = Some(md5_key.into());
    self
  }

  /// Override the XML API base URL (e.g. a mock server in tests).
  #[must_use]
  pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
    self.base_url = base_url.into().trim_end_matches('/').to_string();
    self
  }

  /// Override the PC cashier form URL.
  #[must_use]
  pub fn pc_pay_url(mut self, url: impl Into<String>) -> Self {
    self.pc_pay_url = url.into();
    self
  }

  /// Override the H5 cashier form URL.
  #[must_use]
  pub fn h5_pay_url(mut self, url: impl Into<String>) -> Self {
    self.h5_pay_url = url.into();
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

  /// Merchant number.
  pub fn merchant(&self) -> &str {
    &self.merchant
  }

  /// Base64 DES key.
  pub fn des_key(&self) -> &str {
    &self.des_key_b64
  }
}
