//! Alipay openapi v2 signing and verification helpers.

use std::collections::BTreeMap;

use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};
use rspay_core::{Error, Result};

/// Signature algorithm used by Alipay openapi v2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SignType {
  /// `RSA` — RSASSA-PKCS1-v1_5 with SHA-1 (legacy).
  Rsa,
  /// `RSA2` — RSASSA-PKCS1-v1_5 with SHA-256 (recommended).
  #[default]
  Rsa2,
}

impl SignType {
  /// Parse from the `sign_type` parameter value.
  pub fn parse(value: &str) -> Result<Self> {
    match value.trim().to_ascii_uppercase().as_str() {
      "RSA" => Ok(Self::Rsa),
      "RSA2" | "" => Ok(Self::Rsa2),
      other => Err(Error::invalid_param(format!("unsupported sign_type: {other}"))),
    }
  }

  /// Wire name (`"RSA"` or `"RSA2"`).
  pub fn as_str(self) -> &'static str {
    match self {
      Self::Rsa => "RSA",
      Self::Rsa2 => "RSA2",
    }
  }

  /// Digest algorithm used by this signature scheme.
  pub fn hash(self) -> HashAlgorithm {
    match self {
      Self::Rsa => HashAlgorithm::Sha1,
      Self::Rsa2 => HashAlgorithm::Sha256,
    }
  }
}

impl std::fmt::Display for SignType {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(self.as_str())
  }
}

/// Build the canonical signing string from already-decoded parameters.
///
/// Keys are sorted lexicographically, parameters with empty values are
/// skipped, and pairs are joined as `k=v&k2=v2` without URL encoding.
/// Callers decide whether `sign` / `sign_type` are excluded:
///
/// - Request signing: exclude `sign` only (gopay includes `sign_type`).
/// - Async notify verification: exclude both `sign` and `sign_type`.
pub fn canonicalize(params: &BTreeMap<String, String>) -> String {
  let mut out = String::new();
  for (key, value) in params {
    if value.is_empty() {
      continue;
    }
    if !out.is_empty() {
      out.push('&');
    }
    out.push_str(key);
    out.push('=');
    out.push_str(value);
  }
  out
}

/// Sign canonical parameters with the merchant private key.
pub fn sign_params(
  signer: &RsaSigner,
  sign_type: SignType,
  params: &BTreeMap<String, String>,
) -> Result<String> {
  let content = canonicalize(params);
  signer.sign(sign_type.hash(), content.as_bytes())
}

/// Verify a signature over canonical parameters.
pub fn verify_params(
  verifier: &RsaVerifier,
  sign_type: SignType,
  params: &BTreeMap<String, String>,
  signature: &str,
) -> Result<()> {
  let content = canonicalize(params);
  verifier.verify(sign_type.hash(), content.as_bytes(), signature)
}

/// URL-encode parameters the way Go's `url.Values.Encode()` does: sorted keys,
/// `k=v` joined by `&`, spaces encoded as `+`.
pub fn encode_url_params(params: &BTreeMap<String, String>) -> String {
  let mut serializer = form_urlencoded::Serializer::new(String::new());
  for (key, value) in params {
    serializer.append_pair(key, value);
  }
  serializer.finish()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn canonicalize_sorts_and_skips_empty() {
    let mut params = BTreeMap::new();
    params.insert("b".into(), "2".into());
    params.insert("a".into(), "1".into());
    params.insert("empty".into(), String::new());
    params.insert("c".into(), "hello world".into());
    assert_eq!(canonicalize(&params), "a=1&b=2&c=hello world");
  }

  #[test]
  fn url_encoding_matches_go_style() {
    let mut params = BTreeMap::new();
    params.insert("subject".into(), "测试 商品".into());
    params.insert("app_id".into(), "2021".into());
    let encoded = encode_url_params(&params);
    assert_eq!(
      encoded,
      "app_id=2021&subject=%E6%B5%8B%E8%AF%95+%E5%95%86%E5%93%81"
    );
  }

  #[test]
  fn sign_type_parsing() {
    assert_eq!(SignType::parse("RSA").unwrap(), SignType::Rsa);
    assert_eq!(SignType::parse("rsa2").unwrap(), SignType::Rsa2);
    assert_eq!(SignType::parse("").unwrap(), SignType::Rsa2);
    assert!(SignType::parse("SM2").is_err());
  }
}
