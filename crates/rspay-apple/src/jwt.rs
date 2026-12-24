//! ES256 JWT generation and JWS verification for Apple App Store Server APIs.

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use p256::ecdsa::signature::{Signer, Verifier};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use p256::pkcs8::{DecodePrivateKey, DecodePublicKey};
use sec1::DecodeEcPrivateKey;
use serde_json::{Value, json};

use rspay_core::{Error, Result};

/// JWT claims used for the App Store Server API bearer token.
#[derive(Debug, Clone)]
pub struct AppleJwtClaims {
  /// Issuer ID from App Store Connect.
  pub iss: String,
  /// Bundle ID.
  pub bid: String,
  /// Key ID (`kid` header).
  pub kid: String,
  /// Issued-at timestamp (seconds).
  pub iat: i64,
  /// Expiry timestamp (seconds).
  pub exp: i64,
  /// Audience (`appstoreconnect-v1`).
  pub aud: String,
}

/// Parse a P-256 private key from PEM (PKCS#8 or SEC1).
pub fn parse_ec_private_key(pem: &str) -> Result<SigningKey> {
  let trimmed = pem.trim();
  if trimmed.is_empty() {
    return Err(Error::crypto("Apple private key is empty"));
  }
  if let Ok(key) = SigningKey::from_pkcs8_pem(trimmed) {
    return Ok(key);
  }
  if let Ok(key) = SigningKey::from_sec1_pem(trimmed) {
    return Ok(key);
  }
  Err(Error::crypto(
    "failed to parse Apple EC private key (expected PKCS#8 or SEC1 PEM)",
  ))
}

/// Generate an ES256 JWT for the App Store Server API.
///
/// The header is `{"alg":"ES256","kid":kid,"typ":"JWT"}` and the payload
/// contains `iss`, `iat`, `exp`, `aud`, `bid`.
pub fn generate_token(key: &SigningKey, claims: &AppleJwtClaims) -> Result<String> {
  let header = json!({
    "alg": "ES256",
    "kid": claims.kid,
    "typ": "JWT",
  });
  let payload = json!({
    "iss": claims.iss,
    "iat": claims.iat,
    "exp": claims.exp,
    "aud": claims.aud,
    "bid": claims.bid,
  });
  let header_b64 = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&header)?);
  let payload_b64 = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&payload)?);
  let signing_input = format!("{header_b64}.{payload_b64}");
  let signature: Signature = key.sign(signing_input.as_bytes());
  let signature_b64 = URL_SAFE_NO_PAD.encode(signature.to_bytes());
  Ok(format!("{signing_input}.{signature_b64}"))
}

/// Decode a JWS compact serialization into its header, payload and signature.
pub fn decode_jws(token: &str) -> Result<(Value, Value, Vec<u8>)> {
  let mut parts = token.split('.');
  let header_b64 = parts
    .next()
    .ok_or_else(|| Error::invalid_param("invalid JWS: missing header"))?;
  let payload_b64 = parts
    .next()
    .ok_or_else(|| Error::invalid_param("invalid JWS: missing payload"))?;
  let signature_b64 = parts
    .next()
    .ok_or_else(|| Error::invalid_param("invalid JWS: missing signature"))?;
  if parts.next().is_some() {
    return Err(Error::invalid_param("invalid JWS: too many segments"));
  }
  let header: Value = serde_json::from_slice(
    &URL_SAFE_NO_PAD
      .decode(header_b64)
      .map_err(|e| Error::invalid_param(format!("invalid JWS header: {e}")))?,
  )?;
  let payload: Value = serde_json::from_slice(
    &URL_SAFE_NO_PAD
      .decode(payload_b64)
      .map_err(|e| Error::invalid_param(format!("invalid JWS payload: {e}")))?,
  )?;
  let signature = URL_SAFE_NO_PAD
    .decode(signature_b64)
    .map_err(|e| Error::invalid_param(format!("invalid JWS signature: {e}")))?;
  Ok((header, payload, signature))
}

/// Verify a JWS signature against a P-256 public key (already trusted).
pub fn verify_jws_with_key(token: &str, key: &VerifyingKey) -> Result<Value> {
  let (header, payload, signature) = decode_jws(token)?;
  if header.get("alg").and_then(Value::as_str) != Some("ES256") {
    return Err(Error::signature(
      "unsupported Apple JWS algorithm (expected ES256)",
    ));
  }
  let mut parts = token.split('.');
  let header_b64 = parts.next().unwrap_or_default();
  let payload_b64 = parts.next().unwrap_or_default();
  let signing_input = format!("{header_b64}.{payload_b64}");
  let signature = Signature::from_slice(&signature)
    .map_err(|e| Error::signature(format!("invalid Apple JWS signature encoding: {e}")))?;
  key
    .verify(signing_input.as_bytes(), &signature)
    .map_err(|_| Error::signature("Apple JWS signature mismatch"))?;
  Ok(payload)
}

/// Parse an X.509 certificate (DER bytes) into a P-256 verifying key.
pub fn verifying_key_from_cert_der(der: &[u8]) -> Result<VerifyingKey> {
  let (_, cert) = x509_parser::parse_x509_certificate(der)
    .map_err(|e| Error::signature(format!("invalid Apple certificate: {e}")))?;
  let spki = cert.public_key();
  VerifyingKey::from_public_key_der(spki.raw)
    .map_err(|e| Error::signature(format!("invalid Apple certificate public key: {e}")))
}

/// Extract the x5c certificate chain from a JWS header (base64 DER, leaf first).
pub fn header_x5c(header: &Value) -> Result<Vec<Vec<u8>>> {
  let chain = header
    .get("x5c")
    .and_then(Value::as_array)
    .ok_or_else(|| Error::signature("Apple JWS header missing x5c chain"))?;
  let mut out = Vec::with_capacity(chain.len());
  for item in chain {
    let b64 = item
      .as_str()
      .ok_or_else(|| Error::signature("Apple JWS x5c entry is not a string"))?;
    let der = STANDARD
      .decode(b64)
      .map_err(|e| Error::signature(format!("invalid Apple x5c certificate: {e}")))?;
    out.push(der);
  }
  Ok(out)
}

/// Verify an Apple JWS and return its payload, checking the leaf certificate
/// against a caller-supplied trust anchor (the Apple Root CA - G3).
///
/// The leaf certificate must be signed by the intermediate (x5c index 1) and the
/// intermediate must be signed by `root_der`; the JWS signature must verify
/// against the leaf's public key.
pub fn verify_jws_with_root(token: &str, root_der: &[u8]) -> Result<Value> {
  let (header, payload, signature) = decode_jws(token)?;
  if header.get("alg").and_then(Value::as_str) != Some("ES256") {
    return Err(Error::signature(
      "unsupported Apple JWS algorithm (expected ES256)",
    ));
  }
  let chain = header_x5c(&header)?;
  if chain.len() < 2 {
    return Err(Error::signature(
      "Apple JWS x5c chain must contain at least a leaf and an intermediate certificate",
    ));
  }
  let leaf_der = &chain[0];
  let inter_der = &chain[1];
  // Verify the intermediate certificate is signed by the trusted root.
  let (_, inter) = x509_parser::parse_x509_certificate(inter_der)
    .map_err(|e| Error::signature(format!("invalid Apple intermediate certificate: {e}")))?;
  let (_, root) = x509_parser::parse_x509_certificate(root_der)
    .map_err(|e| Error::signature(format!("invalid Apple root certificate: {e}")))?;
  inter
    .verify_signature(Some(root.public_key()))
    .map_err(|_| Error::signature("Apple intermediate certificate is not signed by the root"))?;
  // Verify the leaf certificate is signed by the intermediate.
  let (_, leaf) = x509_parser::parse_x509_certificate(leaf_der)
    .map_err(|e| Error::signature(format!("invalid Apple leaf certificate: {e}")))?;
  leaf
    .verify_signature(Some(inter.public_key()))
    .map_err(|_| Error::signature("Apple leaf certificate is not signed by the intermediate"))?;
  // Verify the JWS signature with the leaf public key.
  let key = verifying_key_from_cert_der(leaf_der)?;
  let mut parts = token.split('.');
  let header_b64 = parts.next().unwrap_or_default();
  let payload_b64 = parts.next().unwrap_or_default();
  let signing_input = format!("{header_b64}.{payload_b64}");
  let signature = Signature::from_slice(&signature)
    .map_err(|e| Error::signature(format!("invalid Apple JWS signature encoding: {e}")))?;
  key
    .verify(signing_input.as_bytes(), &signature)
    .map_err(|_| Error::signature("Apple JWS signature mismatch"))?;
  Ok(payload)
}

#[cfg(test)]
mod tests {
  use super::*;
  use chrono::Utc;

  #[test]
  fn parses_pkcs8_and_sec1_keys_and_signs() {
    // Generated with: openssl ecparam -name prime256v1 -genkey -noout
    let sec1 = include_str!("../tests/fixtures/apple_key_sec1.pem");
    let pkcs8 = include_str!("../tests/fixtures/apple_key_pkcs8.pem");
    let k1 = parse_ec_private_key(sec1).unwrap();
    let k2 = parse_ec_private_key(pkcs8).unwrap();
    assert_eq!(
      k1.verifying_key().to_encoded_point(true).as_bytes(),
      k2.verifying_key().to_encoded_point(true).as_bytes()
    );
    let claims = AppleJwtClaims {
      iss: "issuer-1".into(),
      bid: "com.example.app".into(),
      kid: "KID123".into(),
      iat: Utc::now().timestamp(),
      exp: Utc::now().timestamp() + 300,
      aud: "appstoreconnect-v1".into(),
    };
    let token = generate_token(&k1, &claims).unwrap();
    let (header, payload, sig) = decode_jws(&token).unwrap();
    assert_eq!(header["alg"], "ES256");
    assert_eq!(header["kid"], "KID123");
    assert_eq!(payload["bid"], "com.example.app");
    assert_eq!(payload["aud"], "appstoreconnect-v1");
    assert_eq!(sig.len(), 64);
    verify_jws_with_key(&token, k1.verifying_key()).unwrap();
    assert!(verify_jws_with_key(&token, k2.verifying_key()).is_ok());
  }
}
