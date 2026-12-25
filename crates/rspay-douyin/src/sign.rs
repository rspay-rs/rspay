//! Douyin Pay request signing, response verification and notify decryption.
//!
//! The signing scheme mirrors WeChat Pay v3:
//!
//! - Request `Authorization`: `DouyinPay-RSA mchid="..",nonce_str="..",timestamp="..",serial_no="..",signature=".."`
//!   with signed message `METHOD\nPATH\nTIMESTAMP\nNONCE\nBODY\n`
//! - Response / notification verification: signed message
//!   `TIMESTAMP\nNONCE\nBODY\n`
//! - Notification payload: AES-256-GCM with the 32-byte API key; the nonce may
//!   have an arbitrary length.

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier, aes256_gcm_decrypt_any_nonce};
use rspay_core::{Error, Result};
use serde::{Deserialize, Serialize};

/// Authorization scheme header prefix.
pub const AUTH_SCHEMA: &str = "DouyinPay-RSA";

/// Fixed `package` value for App SDK invocation.
pub const APP_PACKAGE: &str = "Sign=DYPay";

/// Signature type for JSAPI invocation.
pub const SIGN_TYPE_RSA: &str = "DouyinPay-RSA";

/// Response / notification signature headers.
#[derive(Debug, Clone, Default)]
pub struct SignatureHeaders {
  /// `Douyinpay-Timestamp`
  pub timestamp: String,
  /// `Douyinpay-Nonce`
  pub nonce: String,
  /// `Douyinpay-Signature`
  pub signature: String,
  /// `Douyinpay-Serial`
  pub serial: String,
}

impl SignatureHeaders {
  /// Extract signature headers from a header lookup closure.
  pub fn from_lookup<F>(mut lookup: F) -> Self
  where
    F: FnMut(&str) -> Option<String>,
  {
    Self {
      timestamp: lookup("Douyinpay-Timestamp").unwrap_or_default(),
      nonce: lookup("Douyinpay-Nonce").unwrap_or_default(),
      signature: lookup("Douyinpay-Signature").unwrap_or_default(),
      serial: lookup("Douyinpay-Serial").unwrap_or_default(),
    }
  }

  /// Returns true when all required signature headers are present.
  pub fn is_complete(&self) -> bool {
    !self.timestamp.is_empty()
      && !self.nonce.is_empty()
      && !self.signature.is_empty()
      && !self.serial.is_empty()
  }
}

/// Build the `Authorization` header for a Douyin Pay request.
///
/// The signed message is `METHOD\nPATH\nTIMESTAMP\nNONCE\nBODY\n`, where `PATH`
/// includes the query string and `BODY` is the exact JSON payload.
#[allow(clippy::too_many_arguments)]
pub fn authorization_header(
  signer: &RsaSigner,
  mch_id: &str,
  serial_no: &str,
  method: &str,
  path: &str,
  body: &str,
  timestamp: i64,
  nonce: &str,
) -> Result<String> {
  let message = format!("{method}\n{path}\n{timestamp}\n{nonce}\n{body}\n");
  let signature = signer.sign(HashAlgorithm::Sha256, message.as_bytes())?;
  Ok(format!(
    r#"{AUTH_SCHEMA} mchid="{mch_id}",nonce_str="{nonce}",timestamp="{timestamp}",serial_no="{serial_no}",signature="{signature}""#
  ))
}

/// Verify a response or notification signature.
///
/// The signed message is `TIMESTAMP\nNONCE\nBODY\n`.
pub fn verify_signature(verifier: &RsaVerifier, headers: &SignatureHeaders, body: &str) -> Result<()> {
  let message = format!("{}\n{}\n{}\n", headers.timestamp, headers.nonce, body);
  verifier.verify(HashAlgorithm::Sha256, message.as_bytes(), &headers.signature)
}

/// Build the signed parameters for the Douyin App SDK payment invocation.
///
/// Signed message: `appid\ntimestamp\nnonceStr\nprepayId\n`.
pub fn app_pay_params(
  signer: &RsaSigner,
  app_id: &str,
  mch_id: &str,
  prepay_id: &str,
  timestamp: i64,
  nonce_str: &str,
) -> Result<AppPayParams> {
  let message = format!("{app_id}\n{timestamp}\n{nonce_str}\n{prepay_id}\n");
  let sign = signer.sign(HashAlgorithm::Sha256, message.as_bytes())?;
  Ok(AppPayParams {
    appid: app_id.to_string(),
    partnerid: mch_id.to_string(),
    prepayid: prepay_id.to_string(),
    package: APP_PACKAGE.to_string(),
    noncestr: nonce_str.to_string(),
    timestamp: timestamp.to_string(),
    sign,
  })
}

/// Build the signed parameters for Douyin JSAPI payment invocation.
///
/// Signed message: `appId\ntimeStamp\nnonceStr\npackage\n` with
/// `package = "prepay_id={prepay_id}"`.
pub fn jsapi_pay_params(
  signer: &RsaSigner,
  app_id: &str,
  prepay_id: &str,
  timestamp: i64,
  nonce_str: &str,
) -> Result<JsapiPayParams> {
  let package = format!("prepay_id={prepay_id}");
  let message = format!("{app_id}\n{timestamp}\n{nonce_str}\n{package}\n");
  let pay_sign = signer.sign(HashAlgorithm::Sha256, message.as_bytes())?;
  Ok(JsapiPayParams {
    app_id: app_id.to_string(),
    time_stamp: timestamp.to_string(),
    nonce_str: nonce_str.to_string(),
    package,
    sign_type: SIGN_TYPE_RSA.to_string(),
    pay_sign,
  })
}

/// Parameters returned to the Douyin App SDK.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppPayParams {
  /// App id.
  pub appid: String,
  /// Merchant id.
  pub partnerid: String,
  /// Prepay id.
  pub prepayid: String,
  /// Fixed `Sign=DYPay`.
  pub package: String,
  /// Nonce string.
  pub noncestr: String,
  /// Unix timestamp string.
  pub timestamp: String,
  /// Signature.
  pub sign: String,
}

/// Parameters returned to the Douyin JSAPI caller.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsapiPayParams {
  /// `appId`
  #[serde(rename = "appId")]
  pub app_id: String,
  /// `timeStamp`
  #[serde(rename = "timeStamp")]
  pub time_stamp: String,
  /// `nonceStr`
  #[serde(rename = "nonceStr")]
  pub nonce_str: String,
  /// `package`
  pub package: String,
  /// `signType`
  #[serde(rename = "signType")]
  pub sign_type: String,
  /// `paySign`
  #[serde(rename = "paySign")]
  pub pay_sign: String,
}

/// Encrypt a sensitive string with a Douyin platform certificate public key
/// using RSAES-PKCS1-v1_5, returning base64 ciphertext.
///
/// Mirrors gopay's `EncryptText(text, pubKeyContent)`.
pub fn encrypt_text(public_key_pem: &str, plaintext: &str) -> Result<String> {
  let verifier = RsaVerifier::from_pem(public_key_pem)?;
  verifier.encrypt_pkcs1v15(plaintext.as_bytes())
}

/// Decrypt a base64 ciphertext with the merchant private key using
/// RSAES-PKCS1-v1_5.
///
/// Mirrors gopay's `DecryptText(cipherText, privateKeyContent)`.
pub fn decrypt_text(private_key_pem: &str, ciphertext_b64: &str) -> Result<String> {
  let signer = RsaSigner::from_pem(private_key_pem)?;
  let bytes = signer.decrypt_pkcs1v15(ciphertext_b64)?;
  String::from_utf8(bytes).map_err(|_| Error::crypto("decrypted sensitive value is not valid UTF-8"))
}

/// The `resource` object of a Douyin Pay notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyResource {
  /// Encryption algorithm, always `AEAD_AES_256_GCM`.
  #[serde(default)]
  pub algorithm: String,
  /// Original event type.
  #[serde(default)]
  pub original_type: Option<String>,
  /// Base64 ciphertext (`ciphertext || tag`).
  pub ciphertext: String,
  /// Additional authenticated data.
  #[serde(default)]
  pub associated_data: String,
  /// Nonce string (arbitrary length).
  pub nonce: String,
  /// Merchant id (present on payment notifications).
  #[serde(default)]
  pub mchid: Option<String>,
}

/// Decrypt a notification resource with the merchant API key.
///
/// Douyin Pay may use nonces of arbitrary length, so this uses the
/// arbitrary-nonce AES-256-GCM implementation.
pub fn decrypt_notify_resource(api_key: &[u8], resource: &NotifyResource) -> Result<Vec<u8>> {
  if !resource.algorithm.is_empty() && resource.algorithm != "AEAD_AES_256_GCM" {
    return Err(Error::crypto(format!(
      "unsupported notification algorithm: {}",
      resource.algorithm
    )));
  }
  let ciphertext = BASE64
    .decode(resource.ciphertext.trim())
    .map_err(|e| Error::crypto(format!("invalid base64 ciphertext: {e}")))?;
  aes256_gcm_decrypt_any_nonce(
    api_key,
    resource.nonce.as_bytes(),
    resource.associated_data.as_bytes(),
    &ciphertext,
  )
}

/// Decrypt a notification resource and deserialize the plaintext into `T`.
///
/// Mirrors gopay's `DecryptNotifyCipherTextToStruct`.
pub fn decrypt_notify_resource_to<T: serde::de::DeserializeOwned>(
  api_key: &[u8],
  resource: &NotifyResource,
) -> Result<T> {
  let plaintext = decrypt_notify_resource(api_key, resource)?;
  Ok(serde_json::from_slice(&plaintext)?)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn authorization_header_shape() {
    let signer = RsaSigner::from_pem(include_str!("../tests/fixtures/test_private.pem")).unwrap();
    let header = authorization_header(
      &signer,
      "1900000001",
      "SERIAL",
      "POST",
      "/v1/trade/transactions/jsapi",
      r#"{"a":1}"#,
      1_700_000_000,
      "nonce123",
    )
    .unwrap();
    assert!(header.starts_with("DouyinPay-RSA "));
    assert!(header.contains(r#"mchid="1900000001""#));
    assert!(header.contains(r#"nonce_str="nonce123""#));
    assert!(header.contains(r#"timestamp="1700000000""#));
    assert!(header.contains(r#"serial_no="SERIAL""#));
    assert!(header.contains("signature=\""));
  }

  #[test]
  fn verify_roundtrip() {
    let signer = RsaSigner::from_pem(include_str!("../tests/fixtures/test_private.pem")).unwrap();
    let verifier = signer.verifier();
    let body = r#"{"code":"SUCCESS"}"#;
    let message = format!("1700000000\nnonce\n{body}\n");
    let signature = signer.sign(HashAlgorithm::Sha256, message.as_bytes()).unwrap();
    let headers = SignatureHeaders {
      timestamp: "1700000000".into(),
      nonce: "nonce".into(),
      signature,
      serial: "SERIAL".into(),
    };
    verify_signature(&verifier, &headers, body).unwrap();
    assert!(verify_signature(&verifier, &headers, r#"{"code":"FAIL"}"#).is_err());
  }

  #[test]
  fn jsapi_params_signature() {
    let signer = RsaSigner::from_pem(include_str!("../tests/fixtures/test_private.pem")).unwrap();
    let params = jsapi_pay_params(&signer, "dy123", "prepay_1", 1_700_000_000, "abc").unwrap();
    let message = "dy123\n1700000000\nabc\nprepay_id=prepay_1\n";
    signer
      .verifier()
      .verify(HashAlgorithm::Sha256, message.as_bytes(), &params.pay_sign)
      .unwrap();
    assert_eq!(params.package, "prepay_id=prepay_1");
    assert_eq!(params.sign_type, "DouyinPay-RSA");
  }

  #[test]
  fn app_params_signature() {
    let signer = RsaSigner::from_pem(include_str!("../tests/fixtures/test_private.pem")).unwrap();
    let params = app_pay_params(&signer, "dy123", "1900000001", "prepay_1", 1_700_000_000, "abc").unwrap();
    let message = "dy123\n1700000000\nabc\nprepay_1\n";
    signer
      .verifier()
      .verify(HashAlgorithm::Sha256, message.as_bytes(), &params.sign)
      .unwrap();
    assert_eq!(params.package, "Sign=DYPay");
    assert_eq!(params.partnerid, "1900000001");
  }

  #[test]
  fn decrypt_notify_with_arbitrary_nonce() {
    let key = [9u8; 32];
    for nonce in [
      &b"0123456789ab"[..],
      &b"0123456789abcdef"[..],
      &b"0123456789abcdefg"[..],
    ] {
      let ct = rspay_core::crypto::aes256_gcm_encrypt_any_nonce(
        &key,
        nonce,
        b"transaction",
        br#"{"out_trade_no":"X1"}"#,
      )
      .unwrap();
      let resource = NotifyResource {
        algorithm: "AEAD_AES_256_GCM".into(),
        original_type: Some("transaction".into()),
        ciphertext: BASE64.encode(ct),
        associated_data: "transaction".into(),
        nonce: String::from_utf8(nonce.to_vec()).unwrap(),
        mchid: None,
      };
      let plain = decrypt_notify_resource(&key, &resource).unwrap();
      assert_eq!(plain, br#"{"out_trade_no":"X1"}"#);
    }
  }
}
