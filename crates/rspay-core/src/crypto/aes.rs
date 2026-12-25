use aes::Aes256;
use aes::cipher::{Array, BlockCipherEncrypt, InnerIvInit, KeyInit, StreamCipherCore, consts::U16};
use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use ctr::{CtrCore, flavors::Ctr32BE};
use ghash::GHash;
use ghash::universal_hash::UniversalHash;
use subtle::ConstantTimeEq;

use crate::error::{Error, Result};

/// AES-256-GCM key length in bytes.
pub const AES_256_KEY_LEN: usize = 32;
/// Standard AES-GCM nonce length in bytes.
pub const AES_GCM_NONCE_LEN: usize = 12;
/// AES-GCM authentication tag length in bytes.
pub const AES_GCM_TAG_LEN: usize = 16;

type Block = Array<u8, U16>;

fn validate_key(key: &[u8]) -> Result<()> {
  if key.len() != AES_256_KEY_LEN {
    return Err(Error::crypto(format!(
      "AES-256-GCM requires a {AES_256_KEY_LEN}-byte key, got {} bytes",
      key.len()
    )));
  }
  Ok(())
}

fn validate(key: &[u8], nonce: &[u8]) -> Result<()> {
  validate_key(key)?;
  if nonce.len() != AES_GCM_NONCE_LEN {
    return Err(Error::crypto(format!(
      "AES-GCM requires a {AES_GCM_NONCE_LEN}-byte nonce, got {} bytes",
      nonce.len()
    )));
  }
  Ok(())
}

/// Encrypt `plaintext` with AES-256-GCM, authenticating `aad` as additional data.
///
/// The returned buffer is `ciphertext || 16-byte tag`.
pub fn aes256_gcm_encrypt(key: &[u8], nonce: &[u8], aad: &[u8], plaintext: &[u8]) -> Result<Vec<u8>> {
  validate(key, nonce)?;
  let cipher = Aes256Gcm::new_from_slice(key).map_err(|e| Error::crypto(e.to_string()))?;
  let nonce = Nonce::try_from(nonce).map_err(|_| Error::crypto("invalid AES-GCM nonce length"))?;
  cipher
    .encrypt(&nonce, Payload { msg: plaintext, aad })
    .map_err(|_| Error::crypto("AES-256-GCM encryption failed"))
}

/// Decrypt `ciphertext` (`ciphertext || 16-byte tag`) with AES-256-GCM, authenticating
/// `aad` as additional data.
pub fn aes256_gcm_decrypt(key: &[u8], nonce: &[u8], aad: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>> {
  validate(key, nonce)?;
  let cipher = Aes256Gcm::new_from_slice(key).map_err(|e| Error::crypto(e.to_string()))?;
  let nonce = Nonce::try_from(nonce).map_err(|_| Error::crypto("invalid AES-GCM nonce length"))?;
  cipher
    .decrypt(&nonce, Payload { msg: ciphertext, aad })
    .map_err(|_| Error::crypto("AES-256-GCM decryption failed (bad key, nonce, aad or ciphertext)"))
}

fn gcm_cipher(key: &[u8]) -> Result<(Aes256, GHash)> {
  validate_key(key)?;
  let cipher = Aes256::new_from_slice(key).map_err(|e| Error::crypto(e.to_string()))?;
  let mut ghash_key = Block::default();
  cipher.encrypt_block(&mut ghash_key);
  let ghash = GHash::new(&ghash_key);
  Ok((cipher, ghash))
}

/// Compute the initial counter block `J0` per NIST SP 800-38D §7.1.
///
/// For a 96-bit nonce this is `nonce || 0^31 || 1`; otherwise `J0 = GHASH_H(nonce || 0^s || len(nonce)_64)`.
fn gcm_j0(ghash: &GHash, nonce: &[u8]) -> Block {
  if nonce.len() == AES_GCM_NONCE_LEN {
    let mut block = Block::default();
    block[..AES_GCM_NONCE_LEN].copy_from_slice(nonce);
    block[15] = 1;
    return block;
  }
  let mut hasher = ghash.clone();
  hasher.update_padded(nonce);
  let mut length_block = Block::default();
  length_block[8..].copy_from_slice(&((nonce.len() as u64) * 8).to_be_bytes());
  hasher.update(&[length_block]);
  hasher.finalize()
}

fn gcm_tag(ghash: &GHash, mask: &Block, aad: &[u8], ciphertext: &[u8]) -> Block {
  let mut hasher = ghash.clone();
  hasher.update_padded(aad);
  hasher.update_padded(ciphertext);
  let mut length_block = Block::default();
  length_block[..8].copy_from_slice(&((aad.len() as u64) * 8).to_be_bytes());
  length_block[8..].copy_from_slice(&((ciphertext.len() as u64) * 8).to_be_bytes());
  hasher.update(&[length_block]);
  let mut tag = hasher.finalize();
  for (a, b) in tag.iter_mut().zip(mask.iter()) {
    *a ^= *b;
  }
  tag
}

/// Encrypt with AES-256-GCM using a nonce of any non-empty length (not just 12 bytes).
///
/// The returned buffer is `ciphertext || 16-byte tag`. This is needed for channels
/// such as Douyin Pay whose notification payloads may carry nonces of arbitrary length.
pub fn aes256_gcm_encrypt_any_nonce(
  key: &[u8],
  nonce: &[u8],
  aad: &[u8],
  plaintext: &[u8],
) -> Result<Vec<u8>> {
  if nonce.is_empty() {
    return Err(Error::crypto("AES-GCM nonce must not be empty"));
  }
  let (cipher, ghash) = gcm_cipher(key)?;
  let j0 = gcm_j0(&ghash, nonce);
  let mut ctr = CtrCore::<&Aes256, Ctr32BE>::inner_iv_init(&cipher, &j0);
  let mut mask = Block::default();
  ctr.write_keystream_block(&mut mask);

  let mut out = plaintext.to_vec();
  ctr.apply_keystream_partial(out.as_mut_slice().into());
  let tag = gcm_tag(&ghash, &mask, aad, &out);
  out.extend_from_slice(&tag);
  Ok(out)
}

/// Decrypt `ciphertext` (`ciphertext || 16-byte tag`) with AES-256-GCM using a nonce
/// of any non-empty length.
pub fn aes256_gcm_decrypt_any_nonce(
  key: &[u8],
  nonce: &[u8],
  aad: &[u8],
  ciphertext: &[u8],
) -> Result<Vec<u8>> {
  if nonce.is_empty() {
    return Err(Error::crypto("AES-GCM nonce must not be empty"));
  }
  if ciphertext.len() < AES_GCM_TAG_LEN {
    return Err(Error::crypto(
      "AES-256-GCM ciphertext is shorter than the 16-byte tag",
    ));
  }
  let (cipher, ghash) = gcm_cipher(key)?;
  let j0 = gcm_j0(&ghash, nonce);
  let mut ctr = CtrCore::<&Aes256, Ctr32BE>::inner_iv_init(&cipher, &j0);
  let mut mask = Block::default();
  ctr.write_keystream_block(&mut mask);

  let (data, tag) = ciphertext.split_at(ciphertext.len() - AES_GCM_TAG_LEN);
  let expected = gcm_tag(&ghash, &mask, aad, data);
  if !bool::from(expected.as_slice().ct_eq(tag)) {
    return Err(Error::crypto(
      "AES-256-GCM decryption failed (bad key, nonce, aad or ciphertext)",
    ));
  }
  let mut out = data.to_vec();
  ctr.apply_keystream_partial(out.as_mut_slice().into());
  Ok(out)
}

#[cfg(test)]
mod tests {
  use super::*;

  fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
      .step_by(2)
      .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
      .collect()
  }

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

  /// Vectors generated with Node's `crypto.createCipheriv('aes-256-gcm', ...)`.
  #[test]
  fn any_nonce_matches_reference_vectors() {
    let key = [7u8; 32];
    let aad = b"additional";
    let plaintext = b"hello world, this is a gcm test";
    let vectors: [(usize, &str); 4] = [
      (
        12,
        "4d9bcf6f3508292d082c2770cb2397659e1c899c94f4b4174cb3a7c586963469b90ca290e782bbf58f669f7c6826d7",
      ),
      (
        16,
        "691a292c15be92f2957accc6b79ebf2f6f0c5311619b3a1cd88499fd630a23cddad6507d328058acd174af0ae3a9fd",
      ),
      (
        8,
        "a1f77c3c7ecc6bb80601291254a0cd01b12fad3d3e09469f92306cc84c781dfaf64a21e9222e568eeaed7ab6b21497",
      ),
      (
        13,
        "954ff7ea0aebfb7c7fbdfe48f9acb37677906ddf59b7f46d006be1b184dc9f525bf1dd702f3125b00df237a5cfb4a2",
      ),
    ];
    for (nonce_len, expected_hex) in vectors {
      let nonce = vec![3u8; nonce_len];
      let ciphertext = hex(expected_hex);
      let decrypted = aes256_gcm_decrypt_any_nonce(&key, &nonce, aad, &ciphertext).unwrap();
      assert_eq!(decrypted, plaintext);
      let encrypted = aes256_gcm_encrypt_any_nonce(&key, &nonce, aad, plaintext).unwrap();
      assert_eq!(encrypted, ciphertext);
    }
  }

  #[test]
  fn any_nonce_handles_empty_plaintext_and_aad() {
    let key = [7u8; 32];
    let nonce = [3u8; 12];
    let expected = hex("66f85cb15b138ae4109615ab4103a622");
    let encrypted = aes256_gcm_encrypt_any_nonce(&key, &nonce, b"additional", b"").unwrap();
    assert_eq!(encrypted, expected);
    assert_eq!(
      aes256_gcm_decrypt_any_nonce(&key, &nonce, b"additional", &expected).unwrap(),
      b""
    );
  }

  #[test]
  fn any_nonce_rejects_tampering() {
    let key = [7u8; 32];
    let nonce = [3u8; 16];
    let mut ct = aes256_gcm_encrypt_any_nonce(&key, &nonce, b"aad", b"payload").unwrap();
    ct[0] ^= 1;
    assert!(aes256_gcm_decrypt_any_nonce(&key, &nonce, b"aad", &ct).is_err());
    assert!(aes256_gcm_decrypt_any_nonce(&key, b"", b"aad", &ct).is_err());
  }

  #[test]
  fn standard_and_any_nonce_agree_for_96_bit_nonces() {
    let key = [9u8; 32];
    let nonce = [5u8; 12];
    let standard = aes256_gcm_encrypt(&key, &nonce, b"aad", b"payload").unwrap();
    let any = aes256_gcm_encrypt_any_nonce(&key, &nonce, b"aad", b"payload").unwrap();
    assert_eq!(standard, any);
  }
}
