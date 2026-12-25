//! Meituan Pay signing and verification.
//!
//! Meituan Pay signs a sorted `k=v&...&key=APP_SECRET` string (excluding empty
//! values, `sign` and `key`) with SHA-256 and lower-case hex encodes the
//! result.

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use rspay_core::{Error, Result};

/// Build the canonical signing string for the given parameters.
pub fn canonicalize(params: &BTreeMap<String, String>, app_secret: &str) -> String {
  let mut out = String::new();
  for (key, value) in params {
    if key == "sign" || key == "key" || value.is_empty() {
      continue;
    }
    out.push_str(key);
    out.push('=');
    out.push_str(value);
    out.push('&');
  }
  out.push_str("key=");
  out.push_str(app_secret);
  out
}

/// Compute the Meituan Pay SHA-256 signature (lower-case hex).
pub fn sign(params: &BTreeMap<String, String>, app_secret: &str) -> String {
  let content = canonicalize(params, app_secret);
  hex::encode(Sha256::digest(content.as_bytes()))
}

/// Verify a signature value (case-insensitive hex comparison).
pub fn verify(params: &BTreeMap<String, String>, app_secret: &str, sign_value: &str) -> Result<()> {
  let expected = sign(params, app_secret);
  if expected.eq_ignore_ascii_case(sign_value.trim()) {
    Ok(())
  } else {
    Err(Error::signature(format!(
      "Meituan signature mismatch: expected {expected}, got {sign_value}"
    )))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sign_matches_reference_vector() {
    // Reference vector computed independently with Python hashlib:
    // sha256("appId=mt_app&body=测试商品&channel=wx_scan_pay&expireMinutes=5&merchantId=mt_mch&notifyUrl=https://merchant.example.com/meituan/notify&outTradeNo=ORDER_1&random=abc123&subject=测试商品&totalFee=100&tradeType=NATIVE&key=mt_secret")
    let mut params = BTreeMap::new();
    params.insert("appId".into(), "mt_app".into());
    params.insert("merchantId".into(), "mt_mch".into());
    params.insert("outTradeNo".into(), "ORDER_1".into());
    params.insert("totalFee".into(), "100".into());
    params.insert("subject".into(), "测试商品".into());
    params.insert("body".into(), "测试商品".into());
    params.insert("channel".into(), "wx_scan_pay".into());
    params.insert("expireMinutes".into(), "5".into());
    params.insert("tradeType".into(), "NATIVE".into());
    params.insert(
      "notifyUrl".into(),
      "https://merchant.example.com/meituan/notify".into(),
    );
    params.insert("random".into(), "abc123".into());
    params.insert("empty".into(), String::new());
    params.insert("sign".into(), "IGNORED".into());
    let signature = sign(&params, "mt_secret");
    assert_eq!(
      signature,
      "a9dae63bf2ea0f413367b3e01056441a779ad0f99cdc7d80be5a19541bb0e6c1"
    );
    verify(&params, "mt_secret", &signature).unwrap();
    assert!(verify(&params, "mt_secret", "bad").is_err());
  }

  #[test]
  fn canonicalize_skips_empty_and_sign_and_key() {
    let mut params = BTreeMap::new();
    params.insert("b".into(), "2".into());
    params.insert("a".into(), "1".into());
    params.insert("empty".into(), String::new());
    params.insert("sign".into(), "x".into());
    params.insert("key".into(), "y".into());
    assert_eq!(canonicalize(&params, "SECRET"), "a=1&b=2&key=SECRET");
  }
}
