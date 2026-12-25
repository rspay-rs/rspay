use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use rsa::pkcs1::{DecodeRsaPrivateKey, DecodeRsaPublicKey};
use rsa::pkcs1v15::Pkcs1v15Sign;
use rsa::pkcs8::{DecodePrivateKey, DecodePublicKey};
use rsa::traits::PublicKeyParts;
use rsa::{BoxedUint, PrivateKey, PublicKey};
use sha1::Sha1;

use super::cert::Certificate;
use super::hash::HashAlgorithm;
use crate::error::{Error, Result};

/// Wrap bare base64 key material into a PEM document with the given label.
///
/// Alipay console often hands out keys as a single base64 blob without PEM
/// armour; this helper accepts both forms.
fn wrap_bare_base64(key: &str, label: &str) -> String {
  let body: String = key.chars().filter(|c| !c.is_whitespace()).collect();
  let mut out = String::with_capacity(body.len() + body.len() / 64 + label.len() + 40);
  out.push_str("-----BEGIN ");
  out.push_str(label);
  out.push_str("-----\n");
  for chunk in body.as_bytes().chunks(64) {
    out.push_str(std::str::from_utf8(chunk).unwrap_or_default());
    out.push('\n');
  }
  out.push_str("-----END ");
  out.push_str(label);
  out.push_str("-----\n");
  out
}

fn parse_private_key(key: &str) -> Result<PrivateKey> {
  let trimmed = key.trim();
  if trimmed.is_empty() {
    return Err(Error::crypto("private key is empty"));
  }
  let has_pem_header = trimmed.contains("-----BEGIN");
  if has_pem_header {
    if let Ok(k) = PrivateKey::from_pkcs8_pem(trimmed) {
      return Ok(k);
    }
    if let Ok(k) = PrivateKey::from_pkcs1_pem(trimmed) {
      return Ok(k);
    }
  } else {
    let pkcs8 = wrap_bare_base64(trimmed, "PRIVATE KEY");
    if let Ok(k) = PrivateKey::from_pkcs8_pem(&pkcs8) {
      return Ok(k);
    }
    let pkcs1 = wrap_bare_base64(trimmed, "RSA PRIVATE KEY");
    if let Ok(k) = PrivateKey::from_pkcs1_pem(&pkcs1) {
      return Ok(k);
    }
  }
  Err(Error::crypto(
    "failed to parse RSA private key (expected PKCS#1 or PKCS#8 PEM/DER)",
  ))
}

fn parse_public_key(key: &str) -> Result<PublicKey> {
  let trimmed = key.trim();
  if trimmed.is_empty() {
    return Err(Error::crypto("public key is empty"));
  }
  let has_pem_header = trimmed.contains("-----BEGIN");
  if has_pem_header {
    if trimmed.contains("-----BEGIN CERTIFICATE-----") {
      // WeChat Pay platform certificates are X.509 certificates; extract the
      // embedded RSA public key.
      let cert = Certificate::from_pem(trimmed.as_bytes())?;
      return Ok(cert.rsa_public_key()?.key);
    }
    if let Ok(k) = PublicKey::from_public_key_pem(trimmed) {
      return Ok(k);
    }
    if let Ok(k) = PublicKey::from_pkcs1_pem(trimmed) {
      return Ok(k);
    }
  } else {
    let spki = wrap_bare_base64(trimmed, "PUBLIC KEY");
    if let Ok(k) = PublicKey::from_public_key_pem(&spki) {
      return Ok(k);
    }
    let pkcs1 = wrap_bare_base64(trimmed, "RSA PUBLIC KEY");
    if let Ok(k) = PublicKey::from_pkcs1_pem(&pkcs1) {
      return Ok(k);
    }
  }
  Err(Error::crypto(
    "failed to parse RSA public key (expected SPKI or PKCS#1 PEM/DER)",
  ))
}

fn padding(alg: HashAlgorithm) -> Pkcs1v15Sign {
  match alg {
    HashAlgorithm::Sha1 => Pkcs1v15Sign::new::<Sha1>(),
    HashAlgorithm::Sha256 => Pkcs1v15Sign::new::<sha2::Sha256>(),
  }
}

/// An RSA private key capable of signing data (RSASSA-PKCS1-v1_5).
#[derive(Clone)]
pub struct RsaSigner {
  key: PrivateKey,
}

impl std::fmt::Debug for RsaSigner {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("RsaSigner").field("bits", &self.bits()).finish()
  }
}

impl RsaSigner {
  /// Parse a PKCS#1 or PKCS#8 RSA private key from PEM (or bare base64).
  pub fn from_pem(pem: &str) -> Result<Self> {
    Ok(Self {
      key: parse_private_key(pem)?,
    })
  }

  /// Modulus size in bits.
  pub fn bits(&self) -> usize {
    usize::try_from(self.key.n().bit_width()).unwrap_or(0)
  }

  /// Sign `data` and return the raw signature bytes.
  pub fn sign_bytes(&self, alg: HashAlgorithm, data: &[u8]) -> Result<Vec<u8>> {
    let digest = alg.digest(data);
    self
      .key
      .sign(padding(alg), &digest)
      .map_err(|e| Error::crypto(format!("RSA sign failed: {e}")))
  }

  /// Sign `data` and return the standard base64 signature string.
  pub fn sign(&self, alg: HashAlgorithm, data: &[u8]) -> Result<String> {
    Ok(BASE64.encode(self.sign_bytes(alg, data)?))
  }

  /// Sign `data` with raw PKCS#1 v1.5 padding (no `DigestInfo` prefix).
  ///
  /// This is the legacy "private-key encrypt the hex digest" scheme used by
  /// JD Pay: `RSA/ECB/PKCS1Padding` over the lowercase hex digest of the
  /// signed string. Prefer [`Self::sign_bytes`] for standard signatures.
  pub fn sign_raw_pkcs1v15(&self, alg: HashAlgorithm, data: &[u8]) -> Result<Vec<u8>> {
    let digest_hex = hex::encode(alg.digest(data));
    self
      .key
      .sign(Pkcs1v15Sign::new_unprefixed(), digest_hex.as_bytes())
      .map_err(|e| Error::crypto(format!("RSA raw PKCS#1 v1.5 sign failed: {e}")))
  }

  /// Sign `data` with raw PKCS#1 v1.5 padding and return the base64 signature.
  pub fn sign_raw_pkcs1v15_b64(&self, alg: HashAlgorithm, data: &[u8]) -> Result<String> {
    Ok(BASE64.encode(self.sign_raw_pkcs1v15(alg, data)?))
  }

  /// Derive the corresponding public key verifier.
  pub fn verifier(&self) -> RsaVerifier {
    RsaVerifier {
      key: self.key.to_public_key(),
    }
  }

  /// Decrypt data encrypted with RSA-OAEP (SHA-1, MGF1-SHA-1, no label).
  ///
  /// WeChat Pay uses this scheme for sensitive-field encryption.
  pub fn decrypt_oaep_sha1(&self, ciphertext_b64: &str) -> Result<Vec<u8>> {
    let ciphertext = BASE64
      .decode(ciphertext_b64.trim())
      .map_err(|e| Error::crypto(format!("invalid base64 ciphertext: {e}")))?;
    self
      .key
      .oaep_decrypt::<Sha1>(&ciphertext)
      .map_err(|e| Error::crypto(format!("RSA-OAEP decrypt failed: {e}")))
  }

  /// Decrypt data encrypted with RSAES-PKCS1-v1_5.
  ///
  /// Douyin Pay uses this scheme for sensitive-field encryption.
  pub fn decrypt_pkcs1v15(&self, ciphertext_b64: &str) -> Result<Vec<u8>> {
    let ciphertext = BASE64
      .decode(ciphertext_b64.trim())
      .map_err(|e| Error::crypto(format!("invalid base64 ciphertext: {e}")))?;
    // rsa 0.10 uses implicit rejection: malformed padding yields a deterministic
    // synthetic plaintext rather than an error. Callers must authenticate the
    // decrypted value (Douyin sensitive fields are validated as UTF-8).
    self
      .key
      .pkcs1v15_decrypt(&ciphertext)
      .map_err(|e| Error::crypto(format!("RSA PKCS#1 v1.5 decrypt failed: {e}")))
  }
}

/// An RSA public key capable of verifying RSASSA-PKCS1-v1_5 signatures.
#[derive(Clone)]
pub struct RsaVerifier {
  key: PublicKey,
}

impl std::fmt::Debug for RsaVerifier {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("RsaVerifier").field("bits", &self.bits()).finish()
  }
}

impl RsaVerifier {
  /// Parse an SPKI or PKCS#1 RSA public key from PEM (or bare base64).
  pub fn from_pem(pem: &str) -> Result<Self> {
    Ok(Self {
      key: parse_public_key(pem)?,
    })
  }

  /// Parse a public key from a SubjectPublicKeyInfo DER blob.
  pub fn from_spki_der(der: &[u8]) -> Result<Self> {
    let key = PublicKey::from_public_key_der(der)
      .map_err(|e| Error::crypto(format!("invalid SPKI public key: {e}")))?;
    Ok(Self { key })
  }

  /// Construct a public key from raw modulus / exponent big-endian bytes.
  pub fn from_components(modulus: &[u8], exponent: &[u8]) -> Result<Self> {
    let n = BoxedUint::from_be_slice_vartime(modulus);
    let e = BoxedUint::from_be_slice_vartime(exponent);
    let key = PublicKey::new(n, e).map_err(|err| Error::crypto(format!("invalid RSA public key: {err}")))?;
    Ok(Self { key })
  }

  /// Modulus size in bits.
  pub fn bits(&self) -> usize {
    usize::try_from(self.key.n().bit_width()).unwrap_or(0)
  }

  /// Verify a raw signature over `data`.
  pub fn verify_bytes(&self, alg: HashAlgorithm, data: &[u8], signature: &[u8]) -> Result<()> {
    let digest = alg.digest(data);
    self
      .key
      .verify(padding(alg), &digest, signature)
      .map_err(|_| Error::signature("RSA signature mismatch"))
  }

  /// Verify a base64 encoded signature over `data`.
  pub fn verify(&self, alg: HashAlgorithm, data: &[u8], signature_b64: &str) -> Result<()> {
    let signature = BASE64
      .decode(signature_b64.trim())
      .map_err(|e| Error::signature(format!("invalid base64 signature: {e}")))?;
    self.verify_bytes(alg, data, &signature)
  }

  /// Verify a raw PKCS#1 v1.5 signature (no `DigestInfo` prefix) over `data`.
  ///
  /// JD Pay signs the lowercase hex digest of the signed string by encrypting
  /// it with the merchant private key; verification decrypts the signature
  /// with the platform public key and compares the recovered digest.
  pub fn verify_raw_pkcs1v15_bytes(&self, alg: HashAlgorithm, data: &[u8], signature: &[u8]) -> Result<()> {
    let digest_hex = hex::encode(alg.digest(data));
    self
      .key
      .verify(Pkcs1v15Sign::new_unprefixed(), digest_hex.as_bytes(), signature)
      .map_err(|_| Error::signature("RSA raw PKCS#1 v1.5 signature mismatch"))
  }

  /// Verify a base64 raw PKCS#1 v1.5 signature over `data`.
  pub fn verify_raw_pkcs1v15(&self, alg: HashAlgorithm, data: &[u8], signature_b64: &str) -> Result<()> {
    let signature = BASE64
      .decode(signature_b64.trim())
      .map_err(|e| Error::signature(format!("invalid base64 signature: {e}")))?;
    self.verify_raw_pkcs1v15_bytes(alg, data, &signature)
  }

  /// Encrypt `plaintext` with RSA-OAEP (SHA-1, MGF1-SHA-1, no label) and return base64.
  pub fn encrypt_oaep_sha1(&self, plaintext: &[u8]) -> Result<String> {
    let ciphertext = self
      .key
      .oaep_encrypt::<Sha1>(plaintext)
      .map_err(|e| Error::crypto(format!("RSA-OAEP encrypt failed: {e}")))?;
    Ok(BASE64.encode(ciphertext))
  }

  /// Encrypt `plaintext` with RSAES-PKCS1-v1_5 and return base64.
  ///
  /// Douyin Pay uses this scheme for sensitive-field encryption.
  pub fn encrypt_pkcs1v15(&self, plaintext: &[u8]) -> Result<String> {
    let ciphertext = self
      .key
      .pkcs1v15_encrypt(plaintext)
      .map_err(|e| Error::crypto(format!("RSA PKCS#1 v1.5 encrypt failed: {e}")))?;
    Ok(BASE64.encode(ciphertext))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn test_key() -> RsaSigner {
    // 1024-bit key generated once for unit tests only.
    RsaSigner::from_pem(include_str!("../../tests/fixtures/test_private.pem")).unwrap()
  }

  #[test]
  fn sign_and_verify() {
    let signer = test_key();
    let verifier = signer.verifier();
    for alg in [HashAlgorithm::Sha1, HashAlgorithm::Sha256] {
      let sig = signer.sign(alg, b"hello rspay").unwrap();
      verifier.verify(alg, b"hello rspay", &sig).unwrap();
      assert!(verifier.verify(alg, b"tampered", &sig).is_err());
    }
  }

  #[test]
  fn accepts_bare_base64_public_key() {
    let signer = test_key();
    let pem = std::fs::read_to_string(concat!(
      env!("CARGO_MANIFEST_DIR"),
      "/tests/fixtures/test_public.pem"
    ))
    .unwrap();
    let bare: String = pem
      .lines()
      .filter(|line| !line.starts_with("-----"))
      .collect::<Vec<_>>()
      .join("");
    let verifier = RsaVerifier::from_pem(&bare).unwrap();
    assert_eq!(verifier.bits(), signer.bits());
  }

  #[test]
  fn raw_pkcs1v15_sign_and_verify() {
    let signer = test_key();
    let verifier = signer.verifier();
    for alg in [HashAlgorithm::Sha1, HashAlgorithm::Sha256] {
      let sig = signer.sign_raw_pkcs1v15(alg, b"jdpay raw").unwrap();
      verifier
        .verify_raw_pkcs1v15_bytes(alg, b"jdpay raw", &sig)
        .unwrap();
      assert!(
        verifier
          .verify_raw_pkcs1v15_bytes(alg, b"tampered", &sig)
          .is_err()
      );
      // Standard PKCS#1 v1.5 signatures carry a DigestInfo prefix and must not
      // verify as raw signatures.
      let standard = signer.sign_bytes(alg, b"jdpay raw").unwrap();
      assert!(
        verifier
          .verify_raw_pkcs1v15_bytes(alg, b"jdpay raw", &standard)
          .is_err()
      );
    }
    let b64 = signer
      .sign_raw_pkcs1v15_b64(HashAlgorithm::Sha256, b"jdpay raw")
      .unwrap();
    verifier
      .verify_raw_pkcs1v15(HashAlgorithm::Sha256, b"jdpay raw", &b64)
      .unwrap();
  }

  #[test]
  fn oaep_roundtrip() {
    let signer = test_key();
    let verifier = signer.verifier();
    let ct = verifier.encrypt_oaep_sha1(b"sensitive").unwrap();
    assert_eq!(signer.decrypt_oaep_sha1(&ct).unwrap(), b"sensitive");
  }

  #[test]
  fn pkcs1v15_roundtrip() {
    let signer = test_key();
    let verifier = signer.verifier();
    let ct = verifier.encrypt_pkcs1v15(b"sensitive pkcs1").unwrap();
    assert_eq!(signer.decrypt_pkcs1v15(&ct).unwrap(), b"sensitive pkcs1");
  }

  #[test]
  fn parses_public_key_from_certificate_pem() {
    let signer = test_key();
    let cert_pem = std::fs::read_to_string(concat!(
      env!("CARGO_MANIFEST_DIR"),
      "/tests/fixtures/test_cert.pem"
    ))
    .unwrap();
    let verifier = RsaVerifier::from_pem(&cert_pem).unwrap();
    assert_eq!(verifier.bits(), signer.bits());
    let sig = signer.sign(HashAlgorithm::Sha256, b"from cert").unwrap();
    verifier
      .verify(HashAlgorithm::Sha256, b"from cert", &sig)
      .unwrap();
  }
}
