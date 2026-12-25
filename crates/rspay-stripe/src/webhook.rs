//! Stripe webhook signature verification (`Stripe-Signature` header).
//!
//! Stripe signs every webhook request with HMAC-SHA256 over
//! `{timestamp}.{raw_body}` using the endpoint's signing secret
//! (`whsec_...`). The header looks like:
//!
//! ```text
//! t=1492774577,v1=88a022085c6bdb887b02cb26ff76dd681234d9675c0f22844059f55552a8883a
//! ```
//!
//! Multiple `v1` entries may be present while a signing secret is being
//! rotated; any matching `v1` validates the request. Unknown entries (`v0`,
//! `secret`, `destination`, `payload`) are ignored for authentication.

use std::time::{SystemTime, UNIX_EPOCH};

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

use rspay_core::{Error, Result};

/// Default tolerance for webhook timestamps (5 minutes), matching Stripe's
/// `WebhookDefaultTolerance`.
pub const DEFAULT_TOLERANCE_SECONDS: i64 = 300;

/// Parsed `Stripe-Signature` header.
#[derive(Debug, Clone, Default)]
pub struct SignatureHeader {
  /// Unix timestamp from the `t=` entry.
  pub timestamp: i64,
  /// Raw `v1` signature values (lower-case hex strings).
  pub signatures: Vec<String>,
}

/// Compute the HMAC-SHA256 signature over `{timestamp}.{payload}` and return
/// lower-case hex.
pub fn compute_signature(timestamp: i64, payload: &[u8], secret: &str) -> String {
  let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length");
  mac.update(timestamp.to_string().as_bytes());
  mac.update(b".");
  mac.update(payload);
  hex::encode(mac.finalize().into_bytes())
}

/// Build a `Stripe-Signature` header value (`t=...,v1=...`).
///
/// Useful for tests and for services that forward signed Stripe webhooks.
pub fn sign_payload(timestamp: i64, payload: &[u8], secret: &str) -> String {
  format!(
    "t={timestamp},v1={}",
    compute_signature(timestamp, payload, secret)
  )
}

/// Parse a `Stripe-Signature` header.
pub fn parse_signature_header(header: &str) -> Result<SignatureHeader> {
  if header.trim().is_empty() {
    return Err(Error::signature("Stripe-Signature header is missing"));
  }
  let mut parsed = SignatureHeader::default();
  let mut seen_timestamp = false;
  for pair in header.split(',') {
    let Some((key, value)) = pair.trim().split_once('=') else {
      return Err(Error::signature(
        "invalid Stripe-Signature header: malformed entry",
      ));
    };
    match key.trim() {
      "t" => {
        parsed.timestamp = value
          .trim()
          .parse::<i64>()
          .map_err(|_| Error::signature("invalid Stripe-Signature header: bad timestamp"))?;
        seen_timestamp = true;
      }
      "v1" => {
        let signature = value.trim();
        if !signature.is_empty() && hex::decode(signature).is_ok() {
          parsed.signatures.push(signature.to_ascii_lowercase());
        }
      }
      _ => {}
    }
  }
  if !seen_timestamp {
    return Err(Error::signature(
      "invalid Stripe-Signature header: missing timestamp",
    ));
  }
  if parsed.signatures.is_empty() {
    return Err(Error::signature("Stripe webhook has no valid v1 signature"));
  }
  Ok(parsed)
}

/// Verify a Stripe webhook signature against `payload` and `secret`.
///
/// - `tolerance_seconds`: reject signatures whose timestamp is older than this
///   many seconds; pass `0` to disable the freshness check.
/// - Multiple `v1` signatures are accepted (secret rotation).
/// - An empty or whitespace-only secret is rejected.
pub fn verify_webhook_signature(
  payload: &[u8],
  header: &str,
  secret: &str,
  tolerance_seconds: i64,
) -> Result<SignatureHeader> {
  if secret.trim().is_empty() {
    return Err(Error::config("Stripe webhook secret must not be empty"));
  }
  let parsed = parse_signature_header(header)?;
  if tolerance_seconds > 0 {
    let now = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .map_or(0, |elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX));
    if now - parsed.timestamp > tolerance_seconds {
      return Err(Error::signature(
        "Stripe webhook timestamp is outside the tolerance window",
      ));
    }
  }
  let expected = compute_signature(parsed.timestamp, payload, secret);
  let expected_bytes = expected.as_bytes();
  let matched = parsed
    .signatures
    .iter()
    .any(|candidate| candidate.as_bytes().ct_eq(expected_bytes).into());
  if matched {
    Ok(parsed)
  } else {
    Err(Error::signature("Stripe webhook signature mismatch"))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const PAYLOAD: &[u8] = br#"{"id":"evt_test_webhook","object":"event"}"#;
  const SECRET: &str = "whsec_test_secret";
  const TIMESTAMP: i64 = 1_492_774_577;
  // Reference vector from Stripe's webhook signature documentation.
  const EXPECTED: &str = "88a022085c6bdb887b02cb26ff76dd681234d9675c0f22844059f55552a8883a";

  #[test]
  fn computes_reference_signature() {
    assert_eq!(compute_signature(TIMESTAMP, PAYLOAD, SECRET), EXPECTED);
  }

  #[test]
  fn signs_and_verifies_header() {
    let header = sign_payload(TIMESTAMP, PAYLOAD, SECRET);
    assert_eq!(header, format!("t={TIMESTAMP},v1={EXPECTED}"));
    let parsed = verify_webhook_signature(PAYLOAD, &header, SECRET, 0).unwrap();
    assert_eq!(parsed.timestamp, TIMESTAMP);
    assert_eq!(parsed.signatures, vec![EXPECTED.to_string()]);
  }

  #[test]
  fn accepts_any_matching_v1_during_secret_rotation() {
    let header = format!(
      "t={TIMESTAMP},v1={},v1={EXPECTED},v0=deadbeef,secret=ignored",
      "00".repeat(32)
    );
    verify_webhook_signature(PAYLOAD, &header, SECRET, 0).unwrap();
  }

  #[test]
  fn rejects_mismatched_or_tampered_payload() {
    let header = sign_payload(TIMESTAMP, PAYLOAD, SECRET);
    assert!(verify_webhook_signature(PAYLOAD, &header, "whsec_other", 0).is_err());
    assert!(verify_webhook_signature(br#"{"id":"evt_other"}"#, &header, SECRET, 0).is_err());
  }

  #[test]
  fn rejects_stale_timestamp_when_tolerance_is_enabled() {
    let header = sign_payload(TIMESTAMP, PAYLOAD, SECRET);
    let err = verify_webhook_signature(PAYLOAD, &header, SECRET, DEFAULT_TOLERANCE_SECONDS).unwrap_err();
    assert!(err.to_string().contains("tolerance"));
  }

  #[test]
  fn rejects_empty_secret_and_malformed_header() {
    let header = sign_payload(TIMESTAMP, PAYLOAD, SECRET);
    assert!(verify_webhook_signature(PAYLOAD, &header, "  ", 0).is_err());
    assert!(verify_webhook_signature(PAYLOAD, "", SECRET, 0).is_err());
    assert!(verify_webhook_signature(PAYLOAD, &format!("v1={EXPECTED}"), SECRET, 0).is_err());
    assert!(verify_webhook_signature(PAYLOAD, &format!("t={TIMESTAMP}"), SECRET, 0).is_err());
    assert!(verify_webhook_signature(PAYLOAD, &format!("t=abc,v1={EXPECTED}"), SECRET, 0).is_err());
    assert!(verify_webhook_signature(PAYLOAD, &format!("t={TIMESTAMP},v1=zzzz"), SECRET, 0).is_err());
  }
}
