//! JD Pay cryptography: 3DES-ECB field encryption and raw RSA PKCS#1 v1.5 signing.
//!
//! JD Pay V2.0 encrypts the business fields (and the inner XML document) with
//! 3DES-ECB using the merchant DES key, and signs the document by encrypting
//! its lowercase SHA-256 hex digest with the merchant RSA private key
//! (`RSA/ECB/PKCS1Padding`, without a `DigestInfo` prefix).

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use des::TdesEde3;
use des::cipher::{BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};
use rspay_core::{Error, Result};

/// Maximum plaintext length accepted when decrypting a 3DES field.
const MAX_PLAIN_LEN: usize = 16 * 1024;

/// Decode the base64 DES key into the 24-byte 3DES key.
pub fn decode_des_key(des_key_b64: &str) -> Result<[u8; 24]> {
  let bytes = BASE64
    .decode(des_key_b64.trim())
    .map_err(|e| Error::crypto(format!("invalid JD Pay des_key base64: {e}")))?;
  let key: [u8; 24] = bytes
    .try_into()
    .map_err(|v: Vec<u8>| Error::crypto(format!("JD Pay des_key must be 24 bytes, got {}", v.len())))?;
  Ok(key)
}

fn tdes(key: &[u8; 24]) -> Result<TdesEde3> {
  TdesEde3::new_from_slice(key).map_err(|e| Error::crypto(format!("invalid 3DES key: {e}")))
}

fn pad_plaintext(plain: &[u8]) -> Result<Vec<u8>> {
  let len =
    u32::try_from(plain.len()).map_err(|_| Error::crypto("JD Pay 3DES plaintext is too long".to_string()))?;
  let total = plain.len() + 4;
  let pad = (8 - (total % 8)) % 8;
  let mut out = Vec::with_capacity(total + pad);
  out.extend_from_slice(&len.to_be_bytes());
  out.extend_from_slice(plain);
  out.resize(total + pad, 0);
  Ok(out)
}

fn unpad_plaintext(data: &[u8]) -> Result<Vec<u8>> {
  if data.len() < 4 {
    return Err(Error::crypto("JD Pay 3DES ciphertext is too short".to_string()));
  }
  let len = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as usize;
  if len > MAX_PLAIN_LEN || len > data.len() - 4 {
    return Err(Error::crypto(format!(
      "invalid JD Pay 3DES plaintext length: {len}"
    )));
  }
  Ok(data[4..4 + len].to_vec())
}

/// Encrypt `plaintext` with 3DES-ECB and return the lowercase hex ciphertext.
///
/// The wire format prefixes the plaintext with its 4-byte big-endian length
/// and zero-pads to an 8-byte block boundary before encryption.
pub fn encrypt_3des_hex(key: &[u8; 24], plaintext: &[u8]) -> Result<String> {
  let mut data = pad_plaintext(plaintext)?;
  let cipher = tdes(key)?;
  let (blocks, _) = data.as_chunks_mut::<8>();
  for block in blocks {
    cipher.encrypt_block(block.into());
  }
  Ok(hex::encode(data))
}

/// Decrypt a lowercase hex 3DES-ECB ciphertext into its original plaintext.
pub fn decrypt_3des_hex(key: &[u8; 24], ciphertext_hex: &str) -> Result<Vec<u8>> {
  let mut data = hex::decode(ciphertext_hex.trim())
    .map_err(|e| Error::crypto(format!("invalid JD Pay 3DES hex ciphertext: {e}")))?;
  if data.is_empty() || data.len() % 8 != 0 {
    return Err(Error::crypto(
      "JD Pay 3DES ciphertext length must be a non-zero multiple of 8",
    ));
  }
  let cipher = tdes(key)?;
  let (blocks, _) = data.as_chunks_mut::<8>();
  for block in blocks {
    cipher.decrypt_block(block.into());
  }
  unpad_plaintext(&data)
}

/// Encrypt `plaintext` with 3DES-ECB and base64-encode the hex ciphertext.
///
/// This is the wrapping used by the outer `<encrypt>` element of JD Pay
/// request / response envelopes.
pub fn encrypt_envelope(key: &[u8; 24], plaintext: &[u8]) -> Result<String> {
  let hex_cipher = encrypt_3des_hex(key, plaintext)?;
  Ok(BASE64.encode(hex_cipher.as_bytes()))
}

/// Decode the base64 `<encrypt>` envelope and decrypt its hex 3DES payload.
pub fn decrypt_envelope(key: &[u8; 24], envelope_b64: &str) -> Result<Vec<u8>> {
  let hex_bytes = BASE64
    .decode(envelope_b64.trim())
    .map_err(|e| Error::crypto(format!("invalid JD Pay encrypt base64: {e}")))?;
  let hex_str = String::from_utf8(hex_bytes)
    .map_err(|_| Error::crypto("JD Pay encrypt envelope is not UTF-8 hex".to_string()))?;
  decrypt_3des_hex(key, &hex_str)
}

/// Sign `data` with the merchant RSA private key (raw PKCS#1 v1.5 over the
/// lowercase SHA-256 hex digest) and return the base64 signature.
pub fn sign(signer: &RsaSigner, data: &[u8]) -> Result<String> {
  signer.sign_raw_pkcs1v15_b64(HashAlgorithm::Sha256, data)
}

/// Verify a base64 JD Pay signature with the platform RSA public key.
pub fn verify(verifier: &RsaVerifier, data: &[u8], signature_b64: &str) -> Result<()> {
  verifier.verify_raw_pkcs1v15(HashAlgorithm::Sha256, data, signature_b64)
}

/// Compute the JD Pay APP SDK `signData`: lowercase MD5 of
/// `merchant={merchant}&orderId={order_id}&key={md5_key}`.
pub fn app_sign_data(merchant: &str, order_id: &str, md5_key: &str) -> String {
  use md5::{Digest as _, Md5};
  let content = format!("merchant={merchant}&orderId={order_id}&key={md5_key}");
  hex::encode(Md5::digest(content.as_bytes()))
}

#[cfg(test)]
mod tests {
  use super::*;

  // Reference vector from the Ruby jdpay gem (`test/jd_pay/des_test.rb`):
  // DES key `ta4E/aspLA3lgFGKmNDNRYU92RkZ4w2t`, merchant `22294531`.
  const DES_KEY: &str = "ta4E/aspLA3lgFGKmNDNRYU92RkZ4w2t";

  #[test]
  fn decrypts_reference_envelope_vector() {
    let key = decode_des_key(DES_KEY).unwrap();
    let envelope = "ZDg2ZmU3YTk5YmM2MGQxYzhjNjc0YmY1ZWJlY2QyODU0YTc5NmQ3ZWQxMWU1NzE3MWQ0OTUwOGI5NzllYmE4ZjM1YzRiZjlmYWE1M2ZiYjVjYTg5YjA4NTdhMjg3NTBhNzQxM2ZjOWFlN2U3YTNlYzM5ZTI5OTBkZDczNzQ5MjhjM2UxMjhkYWJhMGM0NWY2MWFjYjg2YWFlZDBjOTQ1Y2UyOWNlMDg2MmViOTQ3ZDUyZTczOTMxYjM0NGQwZTNjZGVjZTNkY2EwZmZlYzZlODE1Njc3YWMzODcyNTRhYTcyZDc5MjNhYzc5YWIzZGM0ZGIwYWE4NTc3ZTRhNmE3YmMxMjIwMmEyZmRjMDgxNjhlZjQ5ODVlNGIwNmU2ZTVjZjk3MWRlMmQ5NWYxMmJjNjQ3ZTY3MzhhNzRlOGJlMThmMGU3NDhmMmFiMWIwNDlmMGE5NmRjZWU5YTRiZDdkZGVjMDI2YjE2ZDI0M2MzMzEzNWI5ZDkyYzQ3OTU4OTc2NmQ0NmEyMGU2MTU3YTc4ZTUxY2UyMTYxMWNhMGFlMmIxZGJiOTEwZWM1OGJkMjU0ODA3NTYxYjI1N2EzYjFhNzVmMDI2ZTkxMmQ1ZGZiOGY2ZGQ2NDQwODBmMjM4ZGI2MjNkOTUxY2NhNzRjN2ZhMDg5M2EzM2I0ZmU4MTA0MjAyZmVjNGVkNjIzNjk2ODBkNWYwYzZmYzA1YjIwYmU3MDY2Y2E5NjI0N2I1MGE4MTlhM2U0MThmMDQ1MWU3ZjhkMzQwOGQ5MmZkM2RlN2FjODhiODEyODEwMzY0NjVhYjBmMTk1MjVjNzc5YTQ5Y2Q5ZjliNWViODRjOTEyNjQyYTFkZGQ5MzRiYjc3YjAzMTY5YTdkNGQ4ZDEzYjk3OGY0NmNiZjFmNjM3NzM4NGYwMDExNTIwODM0MWEyYTg1ZGYxNDdjZGRmMTk0ZjlmNDQ0ODM0MzQ2NjgzYmFlNzg4NjE0MWViODUwYTdjNjYyZjdjY2QyNGFlM2Q3ZmQ4NDkwNzZmMWNiMWFmODczNDNhZDcwN2M1NTE2ODFhZDA3NzE3OTU3NDg0Yzk4NTIzNTQ5YTM4YzI1MDIxZTJmNmIxODE1NDA0YTczZjMzMGEzMTgzMGNjYzQ1YjI2ZTUzNzFiODMzMjU1ZjllZjNmYjVhNzIwNDc5Y2UzNTM2OGQ0ZWQ5ZDRlYjllOTE2MTQ0OTdiN2Y3Njc2M2E5ZjRlY2I4ZGNhYWFlNTE3MjJhYTBmM2Y4YjAwZWRkYTFhODI1ZTAxYzBhZTkzM2NiMTYwM2ExZmJmYjc5OTZhYjM5ZjA3YmVkYTgxNDQyODkxNDEyYWZjZjhiODA3YmQyNDc4Mzg1MGZlNGE5ZDc1NzlmOGU4MjIzZDEwYjhkNzI0ZmVmNmU4YzQyZDNkNDUxYTI3MWVmMw==";
    let plain = decrypt_envelope(&key, envelope).unwrap();
    let text = String::from_utf8(plain).unwrap();
    assert!(text.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?><jdpay>"));
    assert!(text.contains("<tradeNum>1494236491939_r</tradeNum>"));
    assert!(text.contains("<status>1</status>"));
    // Round-trip.
    let re = encrypt_envelope(&key, text.as_bytes()).unwrap();
    assert_eq!(decrypt_envelope(&key, &re).unwrap(), text.as_bytes());
  }

  #[test]
  fn encrypts_reference_field_vector() {
    // `test/jd_pay/service_test.rb`: tradeTime 20170718101010 encrypts to
    // d9668085c69c2ecb73421627b78590400135be4ad908a2a7.
    let key = decode_des_key(DES_KEY).unwrap();
    assert_eq!(
      encrypt_3des_hex(&key, b"20170718101010").unwrap(),
      "d9668085c69c2ecb73421627b78590400135be4ad908a2a7"
    );
    assert_eq!(
      decrypt_3des_hex(&key, "d9668085c69c2ecb73421627b78590400135be4ad908a2a7").unwrap(),
      b"20170718101010"
    );
  }

  // Reference keypair and XML signature vectors from the official jdpay2.0
  // demo (`seller_rsa_private_key.pem` / `wy_rsa_public_key.pem`) and the Ruby
  // jdpay gem (`test/jd_pay/sign_test.rb`).
  const REF_PRIVATE: &str = include_str!("../tests/fixtures/reference_private.pem");
  const REF_PUBLIC: &str = include_str!("../tests/fixtures/reference_public.pem");

  #[test]
  fn signs_reference_xml_vector() {
    let signer = RsaSigner::from_pem(REF_PRIVATE).unwrap();
    let xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><jdpay><amount>1</amount><currency>CNY</currency><merchant>22294531</merchant><note></note><notifyUrl>http://10.13.81.116:63917/AsynNotifyHandler.ashx</notifyUrl><oTradeNum>1494236491939</oTradeNum><tradeNum>1494236491939_r</tradeNum><tradeTime>20170508174906</tradeTime><version>V2.0</version></jdpay>";
    let expected = "UlcPzSqTH+E/zCqZFUFsY+zZ7mj7sS1XF9By2HEb9a0v6s0px6cUjTMU8J5YmJ521DkePRDiA3XXISls9XDISsZvRXJBfBe9pOLf09HzJza45x4iMuuSyxeaGEGLHo5b9bAGslcwFPNZ14yxbGcptQ4tcvO30yNDbsWroTMzGZo=";
    assert_eq!(sign(&signer, xml.as_bytes()).unwrap(), expected);
  }

  #[test]
  fn verifies_reference_xml_signature_vector() {
    let verifier = RsaVerifier::from_pem(REF_PUBLIC).unwrap();
    let xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><jdpay><version>V2.0</version><merchant>22294531</merchant><result><code>000000</code><desc>成功</desc></result><tradeNum>1494236491939_r</tradeNum><oTradeNum>1494236491939</oTradeNum><amount>1</amount><currency>CNY</currency><tradeTime>20170508180239</tradeTime><note></note><status>1</status></jdpay>";
    let signature = "W4g4PwHlh7OM60uz72MYH4+5PW1lJyFoHiKGFczOGDHdATqAAqbRy4p+sXU04FlsA29UpEfY3Fsct1IAhL5D7y1/tgZDRB+tGe1Tm0zTeFcKQjV8UU7bfRC+Mi3OdQgQvJ2JIIJcsxpXyQmeG2Vr/77aPhCY8hNEQObDp8fDDFc=";
    verify(&verifier, xml.as_bytes(), signature).unwrap();
    assert!(verify(&verifier, b"tampered", signature).is_err());
  }

  #[test]
  fn app_sign_data_matches_reference() {
    // `test/jd_pay/sign_test.rb` test_md5_sign.
    assert_eq!(
      app_sign_data("22294531", "12345678", "pvmkZFhudHnwblIxgWsnvFqDHRrVDmfU"),
      "807a189bdd3362c7e2cb78901a008a2c"
    );
  }
}
