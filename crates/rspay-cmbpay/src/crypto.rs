//! CMB (招商银行) SM2/SM3/SM4 cryptography.
//!
//! - SM2 signing uses the standard default distinguishing identifier
//!   `1234567812345678` and produces a 64-byte `r || s` signature.
//! - SM4 encryption is ECB mode with PKCS#7 padding (matching the bank's
//!   reference implementation).
//! - The digital envelope encrypts a random 16-byte SM4 key with the bank's
//!   SM2 public key.

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use md5::{Digest as _, Md5};
use rand::Rng;
use sm2::dsa::signature::{Signer, Verifier};
use sm2::dsa::{Signature, SigningKey, VerifyingKey};
use sm2::pkcs8::DecodePublicKey;
use sm2::pke::{DecryptingKey, EncryptingKey, Mode};
use sm4::Sm4;
use sm4::cipher::{Array, BlockCipherDecrypt, BlockCipherEncrypt, KeyInit, consts::U16};

use rspay_core::{Error, Result};

/// Default SM2 distinguishing identifier required by CMB.
pub const DEFAULT_DIST_ID: &str = "1234567812345678";

/// CMB envelope version.
pub const ENVELOPE_VERSION: &str = "0.0.1";
/// Encoding value in the request envelope.
pub const ENVELOPE_ENCODING: &str = "UTF-8";
/// Sign method value in the request envelope (`02` = SM2).
pub const SIGN_METHOD: &str = "02";

/// Parse a 64-character hex SM2 private key.
pub fn load_private_key_hex(hex_key: &str) -> Result<SigningKey> {
  let bytes =
    hex::decode(hex_key.trim()).map_err(|e| Error::crypto(format!("invalid CMB private key hex: {e}")))?;
  SigningKey::from_slice(DEFAULT_DIST_ID, &bytes)
    .map_err(|e| Error::crypto(format!("invalid CMB SM2 private key: {e}")))
}

/// Parse a base64-encoded ASN.1 (SPKI) SM2 public key.
pub fn load_public_key_base64(b64_key: &str) -> Result<VerifyingKey> {
  let der = BASE64
    .decode(b64_key.trim())
    .map_err(|e| Error::crypto(format!("invalid CMB public key base64: {e}")))?;
  let public_key = sm2::PublicKey::from_public_key_der(&der)
    .map_err(|e| Error::crypto(format!("invalid CMB SM2 public key: {e}")))?;
  VerifyingKey::new(DEFAULT_DIST_ID, public_key)
    .map_err(|e| Error::crypto(format!("invalid CMB SM2 verifying key: {e}")))
}

/// Sign `data` with the merchant private key (SM2withSM3), returning base64.
pub fn sign_base64(key: &SigningKey, data: &str) -> Result<String> {
  let signature: Signature = key.sign(data.as_bytes());
  Ok(BASE64.encode(signature.to_bytes()))
}

/// Sign `data` and return the 64-byte signature hex (for bill check APIs).
pub fn sign_hex(key: &SigningKey, data: &str) -> Result<String> {
  let signature: Signature = key.sign(data.as_bytes());
  Ok(hex::encode(signature.to_bytes()))
}

/// Verify a base64 SM2 signature over `data`.
pub fn verify_base64(key: &VerifyingKey, data: &str, signature_b64: &str) -> Result<()> {
  let signature_bytes = BASE64
    .decode(signature_b64.trim())
    .map_err(|e| Error::signature(format!("invalid CMB signature base64: {e}")))?;
  let signature = Signature::from_slice(&signature_bytes)
    .map_err(|e| Error::signature(format!("invalid CMB SM2 signature: {e}")))?;
  key
    .verify(data.as_bytes(), &signature)
    .map_err(|_| Error::signature("CMB SM2 signature mismatch"))
}

/// Verify a hex SM2 signature over `data`.
pub fn verify_hex(key: &VerifyingKey, data: &str, signature_hex: &str) -> Result<()> {
  let signature_bytes = hex::decode(signature_hex.trim())
    .map_err(|e| Error::signature(format!("invalid CMB signature hex: {e}")))?;
  let signature = Signature::from_slice(&signature_bytes)
    .map_err(|e| Error::signature(format!("invalid CMB SM2 signature: {e}")))?;
  key
    .verify(data.as_bytes(), &signature)
    .map_err(|_| Error::signature("CMB SM2 signature mismatch"))
}

/// SM4-ECB encrypt with PKCS#7 padding, returning base64.
pub fn sm4_encrypt_base64(key: &[u8], plaintext: &[u8]) -> Result<String> {
  if key.len() != 16 {
    return Err(Error::crypto(format!(
      "CMB SM4 key must be 16 bytes, got {}",
      key.len()
    )));
  }
  let cipher = Sm4::new_from_slice(key).map_err(|e| Error::crypto(format!("invalid SM4 key: {e}")))?;
  let mut data = plaintext.to_vec();
  let pad = 16 - (data.len() % 16);
  let pad_byte = u8::try_from(pad).map_err(|_| Error::crypto("invalid SM4 padding length"))?;
  data.extend(std::iter::repeat_n(pad_byte, pad));
  let (chunks, _) = data.as_chunks_mut::<16>();
  for chunk in chunks {
    let block: &mut Array<u8, U16> = chunk.into();
    cipher.encrypt_block(block);
  }
  Ok(BASE64.encode(data))
}

/// SM4-ECB decrypt a base64 ciphertext with PKCS#7 unpadding.
pub fn sm4_decrypt_base64(key: &[u8], ciphertext_b64: &str) -> Result<Vec<u8>> {
  if key.len() != 16 {
    return Err(Error::crypto(format!(
      "CMB SM4 key must be 16 bytes, got {}",
      key.len()
    )));
  }
  let mut data = BASE64
    .decode(ciphertext_b64.trim())
    .map_err(|e| Error::crypto(format!("invalid CMB SM4 ciphertext: {e}")))?;
  if data.is_empty() || data.len() % 16 != 0 {
    return Err(Error::crypto("CMB SM4 ciphertext length is not a multiple of 16"));
  }
  let cipher = Sm4::new_from_slice(key).map_err(|e| Error::crypto(format!("invalid SM4 key: {e}")))?;
  let (chunks, _) = data.as_chunks_mut::<16>();
  for chunk in chunks {
    let block: &mut Array<u8, U16> = chunk.into();
    cipher.decrypt_block(block);
  }
  let pad = *data.last().unwrap_or(&0) as usize;
  if pad == 0 || pad > 16 || data.len() < pad {
    return Err(Error::crypto("invalid CMB SM4 padding"));
  }
  data.truncate(data.len() - pad);
  Ok(data)
}

/// Generate a random 16-byte SM4 key for one request.
pub fn random_sm4_key() -> [u8; 16] {
  let mut key = [0u8; 16];
  rand::rng().fill_bytes(&mut key);
  key
}

/// Encrypt `plaintext` with the bank's SM2 public key and return the base64
/// ASN.1 DER ciphertext (C1C3C2, matching CMB's `encryptKey` envelope format).
pub fn sm2_encrypt_der_base64(key: &VerifyingKey, plaintext: &[u8]) -> Result<String> {
  if plaintext.is_empty() {
    return Err(Error::crypto("CMB SM2 envelope plaintext must not be empty"));
  }
  let public_key = sm2::PublicKey::from(key);
  let encrypting = EncryptingKey::new_with_mode(public_key, Mode::C1C3C2);
  let ciphertext = encrypting
    .encrypt_der(&mut rand::rng(), plaintext)
    .map_err(|e| Error::crypto(format!("CMB SM2 envelope encryption failed: {e}")))?;
  Ok(BASE64.encode(ciphertext))
}

/// Decrypt a base64 ASN.1 DER SM2 ciphertext with a private key.
///
/// Primarily useful for tests and for callers that need to open an envelope
/// encrypted for the merchant key.
pub fn sm2_decrypt_der_base64(key: &SigningKey, ciphertext_b64: &str) -> Result<Vec<u8>> {
  let ciphertext = BASE64
    .decode(ciphertext_b64.trim())
    .map_err(|e| Error::crypto(format!("invalid CMB SM2 ciphertext base64: {e}")))?;
  let decrypting = DecryptingKey::new_with_mode(*key.as_nonzero_scalar(), Mode::C1C3C2);
  decrypting
    .decrypt_der(&ciphertext)
    .map_err(|e| Error::crypto(format!("CMB SM2 envelope decryption failed: {e}")))
}

/// Per-request SM4 key holder used to encrypt sensitive fields.
///
/// All sensitive fields in a single request must share one [`Encryptor`]; the
/// same SM4 key is wrapped into the `encryptKey` digital envelope by the client
/// when calling an `*_encrypted` method or [`crate::CmbpayClient::execute_encrypted`].
#[derive(Clone)]
pub struct Encryptor {
  sm4_key: [u8; 16],
}

impl std::fmt::Debug for Encryptor {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("Encryptor")
      .field("sm4_key", &"[redacted]")
      .finish()
  }
}

impl Default for Encryptor {
  fn default() -> Self {
    Self::new()
  }
}

impl Encryptor {
  /// Create an encryptor with a random 16-byte SM4 key.
  pub fn new() -> Self {
    Self {
      sm4_key: random_sm4_key(),
    }
  }

  /// Create an encryptor with a caller-supplied 16-byte SM4 key.
  pub fn with_key(key: &[u8]) -> Result<Self> {
    if key.len() != 16 {
      return Err(Error::crypto(format!(
        "CMB SM4 key must be 16 bytes, got {}",
        key.len()
      )));
    }
    let mut sm4_key = [0u8; 16];
    sm4_key.copy_from_slice(key);
    Ok(Self { sm4_key })
  }

  /// Encrypt a sensitive field with SM4-ECB and return the base64 ciphertext
  /// to place into `encryptIdentity`, `encryptTerminalInfo`, etc.
  pub fn encrypt(&self, plaintext: &str) -> Result<String> {
    sm4_encrypt_base64(&self.sm4_key, plaintext.as_bytes())
  }

  /// Decrypt a base64 SM4 ciphertext produced with this encryptor's key.
  pub fn decrypt(&self, ciphertext_b64: &str) -> Result<String> {
    let bytes = sm4_decrypt_base64(&self.sm4_key, ciphertext_b64)?;
    String::from_utf8(bytes).map_err(|e| Error::crypto(format!("CMB SM4 plaintext is not UTF-8: {e}")))
  }

  /// Wrap the SM4 key with the bank's SM2 public key, producing the
  /// `encryptKey` digital envelope (base64 ASN.1 DER).
  pub fn envelope(&self, cmb_public_key: &VerifyingKey) -> Result<String> {
    sm2_encrypt_der_base64(cmb_public_key, &self.sm4_key)
  }
}

/// Build the `apisign` header value: MD5 of
/// `appid=..&secret=..&sign=..&timestamp=..` (lower-case hex).
pub fn header_sign(app_id: &str, app_secret: &str, body_sign: &str, timestamp: &str) -> String {
  let raw = format!("appid={app_id}&secret={app_secret}&sign={body_sign}&timestamp={timestamp}");
  hex::encode(Md5::digest(raw.as_bytes()))
}

/// Build the body signing string: sorted `k=v` joined by `&`, excluding `sign`.
pub fn build_sign_string(params: &std::collections::BTreeMap<String, String>) -> String {
  let mut out = String::new();
  for (key, value) in params {
    if key == "sign" {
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

#[cfg(test)]
mod tests {
  use super::*;

  const PRIVATE_HEX: &str = "3945208f7b2144b13f36e38ac6d39f95889393692860b51a42fb81ef4df7c5b8";

  #[test]
  fn sm2_sign_verify_roundtrip() {
    let key = load_private_key_hex(PRIVATE_HEX).unwrap();
    let signature = sign_base64(&key, "hello cmb").unwrap();
    verify_base64(key.verifying_key(), "hello cmb", &signature).unwrap();
    assert!(verify_base64(key.verifying_key(), "tampered", &signature).is_err());
    let hex_sig = sign_hex(&key, "hello cmb").unwrap();
    assert_eq!(hex_sig.len(), 128);
    verify_hex(key.verifying_key(), "hello cmb", &hex_sig).unwrap();
  }

  #[test]
  fn sm4_roundtrip_with_padding() {
    let key = [7u8; 16];
    for len in [0usize, 1, 15, 16, 17, 100] {
      let plaintext = vec![b'a'; len];
      let ciphertext = sm4_encrypt_base64(&key, &plaintext).unwrap();
      let decrypted = sm4_decrypt_base64(&key, &ciphertext).unwrap();
      assert_eq!(decrypted, plaintext, "len={len}");
    }
  }

  #[test]
  fn header_sign_matches_reference() {
    let expected = hex::encode(Md5::digest(
      b"appid=APP&secret=SEC&sign=BODY&timestamp=1700000000",
    ));
    assert_eq!(header_sign("APP", "SEC", "BODY", "1700000000"), expected);
  }

  #[test]
  fn sign_string_sorted_and_excludes_sign() {
    let mut params = std::collections::BTreeMap::new();
    params.insert("b".into(), "2".into());
    params.insert("a".into(), "1".into());
    params.insert("sign".into(), "IGNORED".into());
    assert_eq!(build_sign_string(&params), "a=1&b=2");
  }

  #[test]
  fn sm2_envelope_roundtrip_der() {
    let key = load_private_key_hex(PRIVATE_HEX).unwrap();
    let envelope = sm2_encrypt_der_base64(key.verifying_key(), b"0123456789abcdef").unwrap();
    assert_ne!(envelope, "");
    let decrypted = sm2_decrypt_der_base64(&key, &envelope).unwrap();
    assert_eq!(decrypted, b"0123456789abcdef");
    // Randomized: two envelopes over the same plaintext must differ.
    let again = sm2_encrypt_der_base64(key.verifying_key(), b"0123456789abcdef").unwrap();
    assert_ne!(envelope, again);
    assert!(sm2_decrypt_der_base64(&key, "not-base64!!").is_err());
  }
}
