//! WeChat Pay v2 signing, verification, paySign helpers and refund-notify decryption.
//!
//! WeChat Pay v2 signs a sorted `k=v&...&key=API_KEY` string (excluding empty
//! values and `sign`) with MD5 or HMAC-SHA256 and hex-encodes the result in
//! uppercase.

use std::collections::BTreeMap;

use aes::Aes256;
use aes::cipher::{BlockDecrypt, KeyInit};
use base64::Engine as _;
use hmac::{Hmac, Mac};
use md5::{Digest as _, Md5};
use sha2::Sha256;

use rspay_core::{Error, Result};

/// Signature algorithm used by WeChat Pay v2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SignType {
  /// `MD5` (default for most v2 APIs).
  #[default]
  Md5,
  /// `HMAC-SHA256`.
  HmacSha256,
}

impl SignType {
  /// Parse from a `sign_type` field value.
  pub fn parse(value: &str) -> Result<Self> {
    match value.trim().to_ascii_uppercase().as_str() {
      "MD5" | "" => Ok(Self::Md5),
      "HMAC-SHA256" | "HMAC_SHA256" => Ok(Self::HmacSha256),
      other => Err(Error::invalid_param(format!(
        "unsupported WeChat v2 sign_type: {other}"
      ))),
    }
  }

  /// Wire name.
  pub fn as_str(self) -> &'static str {
    match self {
      Self::Md5 => "MD5",
      Self::HmacSha256 => "HMAC-SHA256",
    }
  }
}

impl std::fmt::Display for SignType {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(self.as_str())
  }
}

/// Build the canonical signing string: sorted non-empty `k=v` pairs joined by
/// `&`, followed by `&key={api_key}`.
///
/// The `sign` field is excluded; `sign_type` is included when present,
/// matching WeChat Pay's rule and gopay's `EncodeWeChatSignParams`.
pub fn canonicalize(params: &BTreeMap<String, String>, api_key: &str) -> String {
  let mut out = String::new();
  for (key, value) in params {
    if key == "sign" || value.is_empty() {
      continue;
    }
    out.push_str(key);
    out.push('=');
    out.push_str(value);
    out.push('&');
  }
  out.push_str("key=");
  out.push_str(api_key);
  out
}

/// Sign parameters and return the uppercase hex signature.
pub fn sign_params(params: &BTreeMap<String, String>, sign_type: SignType, api_key: &str) -> Result<String> {
  let content = canonicalize(params, api_key);
  sign_content(&content, sign_type, api_key)
}

/// Sign a pre-built canonical string (used by the paySign helpers).
pub fn sign_content(content: &str, sign_type: SignType, api_key: &str) -> Result<String> {
  match sign_type {
    SignType::Md5 => Ok(hex::encode_upper(Md5::digest(content.as_bytes()))),
    SignType::HmacSha256 => {
      let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(api_key.as_bytes())
        .map_err(|e| Error::crypto(format!("invalid WeChat api_key: {e}")))?;
      mac.update(content.as_bytes());
      Ok(hex::encode_upper(mac.finalize().into_bytes()))
    }
  }
}

/// Verify the `sign` field of a parsed response / notification map.
pub fn verify_params(params: &BTreeMap<String, String>, api_key: &str, sign_type: SignType) -> Result<()> {
  let sign = params
    .get("sign")
    .cloned()
    .filter(|s| !s.is_empty())
    .ok_or_else(|| Error::signature("WeChat v2 response missing sign"))?;
  let expected = sign_params(params, sign_type, api_key)?;
  if !constant_time_eq(expected.as_bytes(), sign.to_ascii_uppercase().as_bytes()) {
    return Err(Error::signature("WeChat v2 signature mismatch"));
  }
  Ok(())
}

/// Verify using the `sign_type` embedded in the response when present,
/// falling back to `default_type` (the type used for the request).
pub fn verify_params_with_default(
  params: &BTreeMap<String, String>,
  api_key: &str,
  default_type: SignType,
) -> Result<()> {
  let sign_type = match params.get("sign_type") {
    Some(value) if !value.is_empty() => SignType::parse(value)?,
    _ => default_type,
  };
  verify_params(params, api_key, sign_type)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
  if a.len() != b.len() {
    return false;
  }
  let mut diff = 0u8;
  for (x, y) in a.iter().zip(b.iter()) {
    diff |= x ^ y;
  }
  diff == 0
}

/// Build the JSAPI / mini program `paySign` parameter object.
///
/// Signed message: `appId=...&nonceStr=...&package=prepay_id=...&signType=...&timeStamp=...&key=API_KEY`.
pub fn jsapi_pay_params(
  app_id: &str,
  prepay_id: &str,
  sign_type: SignType,
  time_stamp: &str,
  nonce_str: &str,
  api_key: &str,
) -> Result<JsapiPayParams> {
  let package = format!("prepay_id={prepay_id}");
  let content = format!(
    "appId={app_id}&nonceStr={nonce_str}&package={package}&signType={}&timeStamp={time_stamp}&key={api_key}",
    sign_type.as_str()
  );
  let pay_sign = sign_content(&content, sign_type, api_key)?;
  Ok(JsapiPayParams {
    app_id: app_id.to_string(),
    time_stamp: time_stamp.to_string(),
    nonce_str: nonce_str.to_string(),
    package,
    sign_type: sign_type.as_str().to_string(),
    pay_sign,
  })
}

/// Build the App SDK `paySign` parameter object.
///
/// Signed message: `appid=...&noncestr=...&package=Sign=WXPay&partnerid=...&prepayid=...&timestamp=...&key=API_KEY`.
pub fn app_pay_params(
  app_id: &str,
  partner_id: &str,
  prepay_id: &str,
  sign_type: SignType,
  time_stamp: &str,
  nonce_str: &str,
  api_key: &str,
) -> Result<AppPayParams> {
  let content = format!(
    "appid={app_id}&noncestr={nonce_str}&package=Sign=WXPay&partnerid={partner_id}&prepayid={prepay_id}&timestamp={time_stamp}&key={api_key}"
  );
  let sign = sign_content(&content, sign_type, api_key)?;
  Ok(AppPayParams {
    appid: app_id.to_string(),
    partnerid: partner_id.to_string(),
    prepayid: prepay_id.to_string(),
    package: "Sign=WXPay".to_string(),
    timestamp: time_stamp.to_string(),
    noncestr: nonce_str.to_string(),
    sign,
  })
}

/// Parameters returned for JSAPI / mini program payment invocation.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct JsapiPayParams {
  /// Application id (`appId`).
  #[serde(rename = "appId")]
  pub app_id: String,
  /// Unix timestamp in seconds (`timeStamp`).
  #[serde(rename = "timeStamp")]
  pub time_stamp: String,
  /// Random string (`nonceStr`).
  #[serde(rename = "nonceStr")]
  pub nonce_str: String,
  /// `prepay_id=...` (`package`).
  pub package: String,
  /// `MD5` or `HMAC-SHA256` (`signType`).
  #[serde(rename = "signType")]
  pub sign_type: String,
  /// Payment signature (`paySign`).
  #[serde(rename = "paySign")]
  pub pay_sign: String,
}

/// Parameters returned for App SDK payment invocation.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AppPayParams {
  /// Application id.
  pub appid: String,
  /// Merchant id (`partnerid`).
  pub partnerid: String,
  /// Prepay id.
  pub prepayid: String,
  /// Fixed `Sign=WXPay`.
  pub package: String,
  /// Unix timestamp in seconds.
  pub timestamp: String,
  /// Random string.
  pub noncestr: String,
  /// Payment signature.
  pub sign: String,
}

/// Decrypt a WeChat Pay v2 refund notification `req_info`.
///
/// The ciphertext is base64-encoded AES-256-ECB (PKCS#7 padded) with the key
/// `lowercase_hex(md5(api_key))` encoded as 32 ASCII bytes. The plaintext is
/// an XML document, returned as raw bytes.
pub fn decrypt_refund_notify_req_info(req_info: &str, api_key: &str) -> Result<Vec<u8>> {
  if req_info.trim().is_empty() || api_key.is_empty() {
    return Err(Error::invalid_param(
      "WeChat refund notify req_info and api_key must not be empty",
    ));
  }
  let mut data = base64::engine::general_purpose::STANDARD
    .decode(req_info.trim())
    .map_err(|e| Error::crypto(format!("invalid WeChat refund notify base64: {e}")))?;
  if data.is_empty() || data.len() % 16 != 0 {
    return Err(Error::crypto(
      "WeChat refund notify ciphertext length is not a multiple of 16",
    ));
  }
  let key_hex = hex::encode(Md5::digest(api_key.as_bytes()));
  let key = key_hex.as_bytes();
  if key.len() != 32 {
    return Err(Error::crypto("invalid WeChat refund notify key length"));
  }
  let cipher = Aes256::new_from_slice(key).map_err(|e| Error::crypto(format!("AES key error: {e}")))?;
  let (chunks, _) = data.as_chunks_mut::<16>();
  for chunk in chunks {
    cipher.decrypt_block(chunk.into());
  }
  let pad = usize::from(*data.last().unwrap_or(&0));
  if pad == 0 || pad > 16 || data.len() < pad {
    return Err(Error::crypto("invalid WeChat refund notify padding"));
  }
  data.truncate(data.len() - pad);
  Ok(data)
}

#[cfg(test)]
mod tests {
  use super::*;

  const API_KEY: &str = "0123456789ABCDEF0123456789ABCDEF";

  // Reference vectors generated independently with Python's hashlib / hmac.
  const UNIFIED_SIGN: &str = "5825E0338E2D4D4C9E26A90DBD9A414C";
  const PROFIT_SIGN: &str = "D68E14B23F1B3BE15C1E25DFFB446A79A665E45ABE1CEAFB22332BCAF6EC0B16";
  const JSAPI_SIGN: &str = "B88330979448DC0914D97FEE2456DE1C";
  const APP_SIGN: &str = "7CBAC420B4DC13395A4D744799DC4B61";

  #[test]
  fn md5_sign_matches_reference() {
    let mut params = BTreeMap::new();
    params.insert("appid".into(), "wx1234567890abcdef".into());
    params.insert("mch_id".into(), "1900000001".into());
    params.insert("nonce_str".into(), "0123456789abcdef0123456789abcdef".into());
    params.insert("body".into(), "测试商品".into());
    params.insert("out_trade_no".into(), "ORDER_1".into());
    params.insert("total_fee".into(), "1".into());
    params.insert("spbill_create_ip".into(), "127.0.0.1".into());
    params.insert(
      "notify_url".into(),
      "https://merchant.example.com/wechat/notify".into(),
    );
    params.insert("trade_type".into(), "NATIVE".into());
    params.insert("sign_type".into(), "MD5".into());
    assert_eq!(
      canonicalize(&params, API_KEY),
      "appid=wx1234567890abcdef&body=测试商品&mch_id=1900000001&nonce_str=0123456789abcdef0123456789abcdef&notify_url=https://merchant.example.com/wechat/notify&out_trade_no=ORDER_1&sign_type=MD5&spbill_create_ip=127.0.0.1&total_fee=1&trade_type=NATIVE&key=0123456789ABCDEF0123456789ABCDEF"
    );
    assert_eq!(
      sign_params(&params, SignType::Md5, API_KEY).unwrap(),
      UNIFIED_SIGN
    );
    params.insert("sign".into(), UNIFIED_SIGN.into());
    verify_params(&params, API_KEY, SignType::Md5).unwrap();
    params.insert("total_fee".into(), "2".into());
    assert!(verify_params(&params, API_KEY, SignType::Md5).is_err());
  }

  #[test]
  fn hmac_sha256_sign_matches_reference() {
    let mut params = BTreeMap::new();
    params.insert("appid".into(), "wx1234567890abcdef".into());
    params.insert("mch_id".into(), "1900000001".into());
    params.insert("nonce_str".into(), "0123456789abcdef0123456789abcdef".into());
    params.insert("transaction_id".into(), "4200000001202401010000000001".into());
    params.insert("out_order_no".into(), "SETTLE_001".into());
    params.insert(
      "receivers".into(),
      r#"[{"type":"MERCHANT_ID","account":"190001001","amount":100,"description":"分账"}]"#.into(),
    );
    params.insert("sign_type".into(), "HMAC-SHA256".into());
    assert_eq!(
      sign_params(&params, SignType::HmacSha256, API_KEY).unwrap(),
      PROFIT_SIGN
    );
  }

  #[test]
  fn jsapi_and_app_pay_sign_match_reference() {
    let jsapi = jsapi_pay_params(
      "wx1234567890abcdef",
      "wx201410272009395522657a690389285100",
      SignType::Md5,
      "1700000000",
      "nonce123",
      API_KEY,
    )
    .unwrap();
    assert_eq!(jsapi.pay_sign, JSAPI_SIGN);
    assert_eq!(jsapi.package, "prepay_id=wx201410272009395522657a690389285100");
    assert_eq!(jsapi.sign_type, "MD5");

    let app = app_pay_params(
      "wx1234567890abcdef",
      "1900000001",
      "wx201410272009395522657a690389285100",
      SignType::Md5,
      "1700000000",
      "nonce123",
      API_KEY,
    )
    .unwrap();
    assert_eq!(app.sign, APP_SIGN);
    assert_eq!(app.package, "Sign=WXPay");
  }

  #[test]
  fn decrypt_refund_notify_matches_gopay_vector() {
    // Vector from go-pay/gopay wechat/notify_test.go; the expected plaintext
    // was verified independently with OpenSSL `enc -d -aes-256-ecb`.
    let key = "ziR0QKsTUfMOuochC9RfCdmfHECorQAP";
    let data = "YYwp8C48th0wnQzTqeI+41pflB26v+smFj9z6h9RPBgxTyZyxc+4YNEz7QEgZNWj/6rIb2MfyWMZmCc41CfjKSssoSZPXxOhUayb6KvNSZ1p6frOX1PDWzhyruXK7ouNND+gDsG4yZ0XXzsL4/pYNwLLba/71QrnkJ/BHcByk4EXnglju5DLup9pJQSnTxjomI9Rxu57m9jg5lLQFxMWXyeASZJNvof0ulnHlWJswS4OxKOkmW7VEyKyLGV6npoOm03Qsx2wkRxLsSa9gPpg4hdaReeUqh1FMbm7aWjyrVYT/MEZWg98p4GomEIYvz34XfDncTezX4bf/ZiSLXt79aE1/YTZrYfymXeCrGjlbe0rg/T2ezJHAC870u2vsVbY1/KcE2A443N+DEnAziXlBQ1AeWq3Rqk/O6/TMM0lomzgctAOiAMg+bh5+Gu1ubA9O3E+vehULydD5qx2o6i3+qA9ORbH415NyRrQdeFq5vmCiRikp5xYptWiGZA0tkoaLKMPQ4ndE5gWHqiBbGPfULZWokI+QjjhhBmwgbd6J0VqpRorwOuzC/BHdkP72DCdNcm7IDUpggnzBIy0+seWIkcHEryKjge3YDHpJeQCqrAH0CgxXHDt1xtbQbST1VqFyuhPhUjDXMXrknrGPN/oE1t0rLRq+78cI+k8xe5E6seeUXQsEe8r3358mpcDYSmXWSXVZxK6er9EF98APqHwcndyEJD2YyCh/mMVhERuX+7kjlRXSiNUWa/Cv/XAKFQuvUYA5ea2eYWtPRHa4DpyuF1SNsaqVKfgqKXZrJHfAgslVpSVqUpX4zkKszHF4kwMZO3M7J1P94Mxa7Tm9mTOJePOoHPXeEB+m9rX6pSfoi3mJDQ5inJ+Vc4gOkg/Wd/lqiy6TTyP/dHDN6/v+AuJx5AXBo/2NDD3fWhHjkqEKIuARr2ClZt9ZRQO4HkXdZo7CN06sGCHk48Tg8PmxnxKcMZm7Aoquv5yMIM2gWSWIRJhwJ8cUpafIHc+GesDlbF6Zbt+/KXkafJAQq2RklEN+WvZ/zFz113EPgWPjp16TwBoziq96MMekvWKY/vdhjol8VFtGH9F61Oy1Xwf6DJtPw==";
    let plain = decrypt_refund_notify_req_info(data, key).unwrap();
    let text = String::from_utf8(plain).unwrap();
    assert!(text.contains("<out_refund_no><![CDATA[50fd012ed1b311e7af7800163e32c503]]></out_refund_no>"));
    assert!(text.contains("<refund_status><![CDATA[SUCCESS]]></refund_status>"));
    assert!(text.contains("<out_trade_no><![CDATA[4893e76d8c8b434cb64e9cd536338e33]]></out_trade_no>"));
    assert!(text.contains("<total_fee><![CDATA[6]]></total_fee>"));
  }
}
