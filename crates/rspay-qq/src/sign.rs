//! QQ Pay signing and verification.
//!
//! QQ Pay (like WeChat Pay v2) signs a sorted `k=v&...&key=API_KEY` string
//! with MD5 or HMAC-SHA256 and hex-encodes the result in uppercase.

use std::collections::BTreeMap;

use hmac::{Hmac, KeyInit as _, Mac};
use md5::{Digest as _, Md5};
use sha2::Sha256;

use rspay_core::{Error, Result};

/// Signature algorithm used by QQ Pay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SignType {
  /// `MD5` (legacy default).
  Md5,
  /// `HMAC-SHA256`.
  #[default]
  HmacSha256,
}

impl SignType {
  /// Parse from a `sign_type` field value.
  pub fn parse(value: &str) -> Result<Self> {
    match value.trim().to_ascii_uppercase().as_str() {
      "MD5" => Ok(Self::Md5),
      "HMAC-SHA256" | "HMAC_SHA256" | "" => Ok(Self::HmacSha256),
      other => Err(Error::invalid_param(format!("unsupported QQ sign_type: {other}"))),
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
/// The `sign` field is excluded, matching gopay's `EncodeWeChatSignParams`.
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
  match sign_type {
    SignType::Md5 => Ok(hex::encode_upper(Md5::digest(content.as_bytes()))),
    SignType::HmacSha256 => {
      let mut mac = Hmac::<Sha256>::new_from_slice(api_key.as_bytes())
        .map_err(|e| Error::crypto(format!("invalid QQ api_key: {e}")))?;
      mac.update(content.as_bytes());
      Ok(hex::encode_upper(mac.finalize().into_bytes()))
    }
  }
}

/// Verify the `sign` field of a parameter map.
///
/// When the map carries no `sign_type` field, `HMAC-SHA256` is assumed.
pub fn verify_params(params: &BTreeMap<String, String>, api_key: &str) -> Result<()> {
  verify_params_with_default(params, api_key, SignType::default())
}

/// Verify the `sign` field of a parameter map, falling back to
/// `default_sign_type` when the map carries no `sign_type` field.
pub fn verify_params_with_default(
  params: &BTreeMap<String, String>,
  api_key: &str,
  default_sign_type: SignType,
) -> Result<()> {
  let expected = params
    .get("sign")
    .filter(|s| !s.is_empty())
    .ok_or_else(|| Error::signature("QQ response missing sign field"))?;
  let sign_type = params
    .get("sign_type")
    .filter(|s| !s.is_empty())
    .map(|s| SignType::parse(s))
    .transpose()?
    .unwrap_or(default_sign_type);
  let actual = sign_params(params, sign_type, api_key)?;
  if actual.eq_ignore_ascii_case(expected) {
    Ok(())
  } else {
    Err(Error::signature(format!(
      "QQ signature mismatch: expected {expected}, got {actual}"
    )))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn sample_params() -> BTreeMap<String, String> {
    let mut params = BTreeMap::new();
    params.insert("appid".into(), "1000001".into());
    params.insert("mch_id".into(), "1368139502".into());
    params.insert("nonce_str".into(), "abc123".into());
    params.insert("total_fee".into(), "1".into());
    params.insert("empty".into(), String::new());
    params
  }

  #[test]
  fn canonicalize_sorts_and_excludes_sign_and_empty() {
    let mut params = sample_params();
    params.insert("sign".into(), "IGNORED".into());
    let canonical = canonicalize(&params, "APIKEY");
    assert_eq!(
      canonical,
      "appid=1000001&mch_id=1368139502&nonce_str=abc123&total_fee=1&key=APIKEY"
    );
  }

  #[test]
  fn md5_signature_is_uppercase_hex() {
    let params = sample_params();
    let sign = sign_params(&params, SignType::Md5, "APIKEY").unwrap();
    assert_eq!(sign.len(), 32);
    assert!(
      sign
        .chars()
        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_lowercase())
    );
    // Reference computed independently with Python hashlib.
    assert_eq!(sign, "00D0D659146E8B8C647301CE69BEF8A9");
  }

  #[test]
  fn hmac_signature_roundtrips() {
    let params = sample_params();
    let sign = sign_params(&params, SignType::HmacSha256, "APIKEY").unwrap();
    assert_eq!(
      sign,
      "F2CEF3330A9495D218C0C1B0DEFB1DDB59D1AD88B12AE9ECEC8FE54CC051F2C0"
    );
    let mut with_sign = params.clone();
    with_sign.insert("sign".into(), sign);
    verify_params(&with_sign, "APIKEY").unwrap();
    with_sign.insert("total_fee".into(), "2".into());
    assert!(verify_params(&with_sign, "APIKEY").is_err());
  }

  #[test]
  fn sign_type_parsing() {
    assert_eq!(SignType::parse("MD5").unwrap(), SignType::Md5);
    assert_eq!(SignType::parse("hmac-sha256").unwrap(), SignType::HmacSha256);
    assert!(SignType::parse("RSA").is_err());
  }
}
