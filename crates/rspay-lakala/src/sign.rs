//! Lakala (拉卡拉) signing and verification.
//!
//! Signature string: `{partner_code}&{time}&{nonce_str}&{credential_code}`,
//! hashed with SHA-256 and lower-case hex encoded.

use sha2::{Digest, Sha256};

use rspay_core::{Error, Result};

/// Compute the Lakala signature for the given public parameters.
pub fn sign(partner_code: &str, time: &str, nonce_str: &str, credential_code: &str) -> String {
  let content = format!("{partner_code}&{time}&{nonce_str}&{credential_code}");
  hex::encode(Sha256::digest(content.as_bytes()))
}

/// Verify a notification signature (lower-case hex comparison, case-insensitive).
pub fn verify(
  partner_code: &str,
  time: &str,
  nonce_str: &str,
  credential_code: &str,
  sign_value: &str,
) -> Result<()> {
  let expected = sign(partner_code, time, nonce_str, credential_code);
  if expected.eq_ignore_ascii_case(sign_value.trim()) {
    Ok(())
  } else {
    Err(Error::signature(format!(
      "Lakala signature mismatch: expected {expected}, got {sign_value}"
    )))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sign_matches_reference() {
    // Independently computed: sha256("PARTNER123&1700000000000&nonce123&cred123")
    let expected = {
      use sha2::Digest as _;
      hex::encode(sha2::Sha256::digest(b"PARTNER123&1700000000000&nonce123&cred123"))
    };
    assert_eq!(
      sign("PARTNER123", "1700000000000", "nonce123", "cred123"),
      expected
    );
    verify("PARTNER123", "1700000000000", "nonce123", "cred123", &expected).unwrap();
    assert!(verify("PARTNER123", "1700000000000", "nonce123", "cred123", "bad").is_err());
  }

  #[test]
  fn sign_is_lowercase_hex() {
    let sig = sign("P", "1", "n", "c");
    assert_eq!(sig.len(), 64);
    assert!(
      sig
        .chars()
        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    );
  }
}
