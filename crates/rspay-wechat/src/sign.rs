//! WeChat Pay API v3 request signing, response verification and notify decryption.

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier, aes256_gcm_decrypt};
use rspay_core::{Error, Result};
use serde::{Deserialize, Serialize};

/// Authorization scheme header prefix.
pub const AUTH_SCHEMA: &str = "WECHATPAY2-SHA256-RSA2048";

/// Response / notification signature headers.
#[derive(Debug, Clone, Default)]
pub struct SignatureHeaders {
  /// `Wechatpay-Timestamp`
  pub timestamp: String,
  /// `Wechatpay-Nonce`
  pub nonce: String,
  /// `Wechatpay-Signature`
  pub signature: String,
  /// `Wechatpay-Serial`
  pub serial: String,
  /// `Wechatpay-Signature-Type` (optional)
  pub signature_type: String,
}

impl SignatureHeaders {
  /// Extract signature headers from a header lookup closure.
  pub fn from_lookup<F>(mut lookup: F) -> Self
  where
    F: FnMut(&str) -> Option<String>,
  {
    Self {
      timestamp: lookup("Wechatpay-Timestamp").unwrap_or_default(),
      nonce: lookup("Wechatpay-Nonce").unwrap_or_default(),
      signature: lookup("Wechatpay-Signature").unwrap_or_default(),
      serial: lookup("Wechatpay-Serial").unwrap_or_default(),
      signature_type: lookup("Wechatpay-Signature-Type").unwrap_or_default(),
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

/// Build the `Authorization` header for an API v3 request.
///
/// The signed message is `METHOD\nPATH\nTIMESTAMP\nNONCE\nBODY\n`, where
/// `PATH` includes the query string and `BODY` is the exact JSON payload.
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
  verify_signature_bytes(verifier, headers, body.as_bytes())
}

/// Verify a response signature over raw body bytes (used for binary responses
/// such as bill files and media downloads).
///
/// The signed message is `TIMESTAMP\nNONCE\nBODY\n`.
pub fn verify_signature_bytes(verifier: &RsaVerifier, headers: &SignatureHeaders, body: &[u8]) -> Result<()> {
  let mut message = Vec::with_capacity(headers.timestamp.len() + headers.nonce.len() + body.len() + 3);
  message.extend_from_slice(headers.timestamp.as_bytes());
  message.push(b'\n');
  message.extend_from_slice(headers.nonce.as_bytes());
  message.push(b'\n');
  message.extend_from_slice(body);
  message.push(b'\n');
  verifier.verify(HashAlgorithm::Sha256, &message, &headers.signature)
}

/// Build the signed parameters for `wx.requestPayment` (JSAPI / mini program).
///
/// Signed message: `appId\ntimeStamp\nnonceStr\npackage\n`.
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
    sign_type: "RSA".to_string(),
    pay_sign,
  })
}

/// Build the signed parameters for the App SDK payment invocation.
///
/// Signed message: `appid\ntimestamp\nnoncestr\nprepayid\n`.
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
    package: "Sign=WXPay".to_string(),
    noncestr: nonce_str.to_string(),
    timestamp: timestamp.to_string(),
    sign,
  })
}

/// Parameters returned to `wx.requestPayment`.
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

/// Parameters returned to the WeChat App SDK.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppPayParams {
  /// App id.
  pub appid: String,
  /// Merchant id.
  pub partnerid: String,
  /// Prepay id.
  pub prepayid: String,
  /// Fixed `Sign=WXPay`.
  pub package: String,
  /// Nonce string.
  pub noncestr: String,
  /// Unix timestamp string.
  pub timestamp: String,
  /// Signature.
  pub sign: String,
}

/// Parameters for invoking WeChat Pay Score confirmation in App / JSAPI /
/// mini program.
///
/// Signed with HMAC-SHA256 over
/// `mch_id=..&nonce_str=..&package=..&sign_type=HMAC-SHA256&timestamp=..&key=APIv3Key`
/// and upper-case hex encoded.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScorePayParams {
  /// Merchant id.
  pub mch_id: String,
  /// Package string (`prepay_id=...`).
  pub package: String,
  /// Unix timestamp string.
  pub timestamp: String,
  /// Nonce string.
  pub nonce_str: String,
  /// Fixed `HMAC-SHA256`.
  pub sign_type: String,
  /// Signature (upper-case hex).
  pub sign: String,
}

/// Build the signed parameters for WeChat Pay Score confirmation.
pub fn score_pay_params(
  api_v3_key: &[u8],
  mch_id: &str,
  package: &str,
  timestamp: i64,
  nonce_str: &str,
) -> Result<ScorePayParams> {
  use hmac::{Hmac, KeyInit, Mac};
  use sha2::Sha256;
  let timestamp = timestamp.to_string();
  let content = format!(
    "mch_id={mch_id}&nonce_str={nonce_str}&package={package}&sign_type=HMAC-SHA256&timestamp={timestamp}&key={}",
    String::from_utf8_lossy(api_v3_key)
  );
  let mut mac = Hmac::<Sha256>::new_from_slice(api_v3_key)
    .map_err(|e| Error::crypto(format!("invalid WeChat APIv3 key: {e}")))?;
  mac.update(content.as_bytes());
  let sign = hex::encode_upper(mac.finalize().into_bytes());
  Ok(ScorePayParams {
    mch_id: mch_id.to_string(),
    package: package.to_string(),
    timestamp,
    nonce_str: nonce_str.to_string(),
    sign_type: "HMAC-SHA256".to_string(),
    sign,
  })
}

/// Encrypt a sensitive string with a WeChat Pay platform certificate public
/// key (or WeChat Pay public key) using RSA-OAEP (SHA-1), returning base64
/// ciphertext.
///
/// Mirrors gopay's `V3EncryptText(text, wxPublicKeyContent)`.
pub fn encrypt_text(public_key_pem: &str, plaintext: &str) -> Result<String> {
  let verifier = RsaVerifier::from_pem(public_key_pem)?;
  verifier.encrypt_oaep_sha1(plaintext.as_bytes())
}

/// Decrypt a base64 ciphertext encrypted with the merchant public key using
/// the merchant private key (RSA-OAEP SHA-1).
///
/// Mirrors gopay's `V3DecryptText(cipherText, privateKeyContent)`.
pub fn decrypt_text(private_key_pem: &str, ciphertext_b64: &str) -> Result<String> {
  let signer = RsaSigner::from_pem(private_key_pem)?;
  let bytes = signer.decrypt_oaep_sha1(ciphertext_b64)?;
  String::from_utf8(bytes).map_err(|_| Error::crypto("decrypted sensitive value is not valid UTF-8"))
}

/// The `resource` object of a WeChat Pay v3 notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyResource {
  /// Encryption algorithm, always `AEAD_AES_256_GCM`.
  pub algorithm: String,
  /// Original event type.
  #[serde(default)]
  pub original_type: Option<String>,
  /// Base64 ciphertext.
  pub ciphertext: String,
  /// Additional authenticated data.
  #[serde(default)]
  pub associated_data: String,
  /// Nonce string.
  pub nonce: String,
}

/// Decrypt a notification resource with the merchant's APIv3 key.
pub fn decrypt_notify_resource(api_v3_key: &[u8], resource: &NotifyResource) -> Result<Vec<u8>> {
  if !resource.algorithm.is_empty() && resource.algorithm != "AEAD_AES_256_GCM" {
    return Err(Error::crypto(format!(
      "unsupported notification algorithm: {}",
      resource.algorithm
    )));
  }
  let ciphertext = BASE64
    .decode(resource.ciphertext.trim())
    .map_err(|e| Error::crypto(format!("invalid base64 ciphertext: {e}")))?;
  aes256_gcm_decrypt(
    api_v3_key,
    resource.nonce.as_bytes(),
    resource.associated_data.as_bytes(),
    &ciphertext,
  )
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
      "/v3/pay/transactions/jsapi",
      r#"{"a":1}"#,
      1_700_000_000,
      "nonce123",
    )
    .unwrap();
    assert!(header.starts_with("WECHATPAY2-SHA256-RSA2048 "));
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
      signature_type: String::new(),
    };
    verify_signature(&verifier, &headers, body).unwrap();
    assert!(verify_signature(&verifier, &headers, r#"{"code":"FAIL"}"#).is_err());
  }

  #[test]
  fn jsapi_params_signature() {
    let signer = RsaSigner::from_pem(include_str!("../tests/fixtures/test_private.pem")).unwrap();
    let params = jsapi_pay_params(&signer, "wx123", "prepay_1", 1_700_000_000, "abc").unwrap();
    let message = "wx123\n1700000000\nabc\nprepay_id=prepay_1\n";
    signer
      .verifier()
      .verify(HashAlgorithm::Sha256, message.as_bytes(), &params.pay_sign)
      .unwrap();
    assert_eq!(params.package, "prepay_id=prepay_1");
  }

  #[test]
  fn decrypt_notify_roundtrip() {
    let key = [9u8; 32];
    let nonce = b"0123456789ab";
    let aad = b"transaction";
    let ct = rspay_core::crypto::aes256_gcm_encrypt(&key, nonce, aad, br#"{"out_trade_no":"X1"}"#).unwrap();
    let resource = NotifyResource {
      algorithm: "AEAD_AES_256_GCM".into(),
      original_type: Some("transaction".into()),
      ciphertext: BASE64.encode(ct),
      associated_data: "transaction".into(),
      nonce: "0123456789ab".into(),
    };
    let plain = decrypt_notify_resource(&key, &resource).unwrap();
    assert_eq!(plain, br#"{"out_trade_no":"X1"}"#);
  }
}
