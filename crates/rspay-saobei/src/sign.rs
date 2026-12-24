//! Saobei (扫呗) signing and verification.
//!
//! Signature string: sorted non-empty `k=v` pairs joined by `&`, followed by
//! `&access_token={access_token}`, hashed with MD5 and lower-case hex encoded.

use std::collections::BTreeMap;

use md5::{Digest, Md5};

use rspay_core::{Error, Result};

/// Build the canonical signing string.
pub fn canonicalize(params: &BTreeMap<String, String>, access_token: &str) -> String {
  let mut out = String::new();
  for (key, value) in params {
    if key == "key_sign" || value.is_empty() {
      continue;
    }
    out.push_str(key);
    out.push('=');
    out.push_str(value);
    out.push('&');
  }
  out.push_str("access_token=");
  out.push_str(access_token);
  out
}

/// Compute the Saobei MD5 signature (lower-case hex).
pub fn sign(params: &BTreeMap<String, String>, access_token: &str) -> String {
  let content = canonicalize(params, access_token);
  hex::encode(Md5::digest(content.as_bytes()))
}

/// Verify a signature value.
pub fn verify(params: &BTreeMap<String, String>, access_token: &str, sign_value: &str) -> Result<()> {
  let expected = sign(params, access_token);
  if expected.eq_ignore_ascii_case(sign_value.trim()) {
    Ok(())
  } else {
    Err(Error::signature(format!(
      "Saobei signature mismatch: expected {expected}, got {sign_value}"
    )))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sign_is_md5_with_access_token() {
    let mut params = BTreeMap::new();
    params.insert("pay_ver".into(), "201".into());
    params.insert("service_id".into(), "015".into());
    params.insert("merchant_no".into(), "123".into());
    params.insert("terminal_id".into(), "456".into());
    params.insert("empty".into(), String::new());
    params.insert("key_sign".into(), "IGNORED".into());
    let canonical = canonicalize(&params, "TOKEN");
    assert_eq!(
      canonical,
      "merchant_no=123&pay_ver=201&service_id=015&terminal_id=456&access_token=TOKEN"
    );
    let signature = sign(&params, "TOKEN");
    assert_eq!(signature.len(), 32);
    assert!(
      signature
        .chars()
        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    );
    verify(&params, "TOKEN", &signature).unwrap();
    assert!(verify(&params, "TOKEN", "bad").is_err());
  }
}
