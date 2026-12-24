use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};

use crate::error::{Error, Result};

/// AES-256-GCM key length in bytes.
pub const AES_256_KEY_LEN: usize = 32;
/// Standard AES-GCM nonce length in bytes.
pub const AES_GCM_NONCE_LEN: usize = 12;

fn validate(key: &[u8], nonce: &[u8]) -> Result<()> {
  if key.len() != AES_256_KEY_LEN {
    return Err(Error::crypto(format!(
      "AES-256-GCM requires a {AES_256_KEY_LEN}-byte key, got {} bytes",
      key.len()
    )));
  }
  if nonce.len() != AES_GCM_NONCE_LEN {
    return Err(Error::crypto(format!(
      "AES-GCM requires a {AES_GCM_NONCE_LEN}-byte nonce, got {} bytes",
      nonce.len()
    )));
  }
  Ok(())
}

/// Encrypt `plaintext` with AES-256-GCM, authenticating `aad` as additional data.
pub fn aes256_gcm_encrypt(key: &[u8], nonce: &[u8], aad: &[u8], plaintext: &[u8]) -> Result<Vec<u8>> {
  validate(key, nonce)?;
  let cipher = Aes256Gcm::new_from_slice(key).map_err(|e| Error::crypto(e.to_string()))?;
  cipher
    .encrypt(Nonce::from_slice(nonce), Payload { msg: plaintext, aad })
    .map_err(|_| Error::crypto("AES-256-GCM encryption failed"))
}

/// Decrypt `ciphertext` with AES-256-GCM, authenticating `aad` as additional data.
pub fn aes256_gcm_decrypt(key: &[u8], nonce: &[u8], aad: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>> {
  validate(key, nonce)?;
  let cipher = Aes256Gcm::new_from_slice(key).map_err(|e| Error::crypto(e.to_string()))?;
  cipher
    .decrypt(Nonce::from_slice(nonce), Payload { msg: ciphertext, aad })
    .map_err(|_| Error::crypto("AES-256-GCM decryption failed (bad key, nonce, aad or ciphertext)"))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn roundtrip_with_aad() {
    let key = [7u8; 32];
    let nonce = [3u8; 12];
    let ct = aes256_gcm_encrypt(&key, &nonce, b"transaction", b"hello").unwrap();
    let pt = aes256_gcm_decrypt(&key, &nonce, b"transaction", &ct).unwrap();
    assert_eq!(pt, b"hello");
  }

  #[test]
  fn tampered_aad_fails() {
    let key = [7u8; 32];
    let nonce = [3u8; 12];
    let ct = aes256_gcm_encrypt(&key, &nonce, b"transaction", b"hello").unwrap();
    assert!(aes256_gcm_decrypt(&key, &nonce, b"other", &ct).is_err());
  }

  #[test]
  fn rejects_wrong_lengths() {
    assert!(aes256_gcm_encrypt(&[0u8; 16], &[0u8; 12], b"", b"x").is_err());
    assert!(aes256_gcm_encrypt(&[0u8; 32], &[0u8; 8], b"", b"x").is_err());
  }
}
