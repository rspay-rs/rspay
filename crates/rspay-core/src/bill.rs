//! Bill (对账单) file helpers: GZIP decompression and hash verification.

use std::io::Read;

use sha1::{Digest, Sha1};
use sha2::Sha256;

use crate::error::{Error, Result};

/// Maximum decompressed bill size (default 64 MiB) to guard against zip bombs.
pub const DEFAULT_MAX_BILL_BYTES: usize = 64 * 1024 * 1024;

/// Returns true when `data` starts with the GZIP magic bytes (`1f 8b`).
pub fn is_gzip(data: &[u8]) -> bool {
  data.len() >= 2 && data[0] == 0x1f && data[1] == 0x8b
}

/// Decompress GZIP bill bytes. Plain (already decompressed) data is returned as-is.
pub fn ungzip(data: &[u8]) -> Result<Vec<u8>> {
  ungzip_with_limit(data, DEFAULT_MAX_BILL_BYTES)
}

/// Decompress GZIP bill bytes with an explicit size limit.
pub fn ungzip_with_limit(data: &[u8], max_bytes: usize) -> Result<Vec<u8>> {
  if data.is_empty() {
    return Err(Error::invalid_param("bill data is empty"));
  }
  if !is_gzip(data) {
    return Ok(data.to_vec());
  }
  let decoder = flate2::read::GzDecoder::new(data);
  let mut out = Vec::new();
  let mut limited = decoder.take(max_bytes as u64 + 1);
  limited
    .read_to_end(&mut out)
    .map_err(|e| Error::UnexpectedResponse(format!("failed to decompress bill: {e}")))?;
  if out.len() > max_bytes {
    return Err(Error::invalid_param(format!(
      "decompressed bill exceeds the {max_bytes}-byte limit"
    )));
  }
  Ok(out)
}

/// Compute the lowercase hex digest of `data` using `hash_type` (`SHA1`, `SHA256`, `MD5`).
pub fn bill_hash(hash_type: &str, data: &[u8]) -> Result<String> {
  match hash_type.trim().to_ascii_uppercase().as_str() {
    "SHA1" | "SHA-1" => Ok(hex::encode(Sha1::digest(data))),
    "SHA256" | "SHA-256" => Ok(hex::encode(Sha256::digest(data))),
    "MD5" => {
      use md5::Digest as _;
      Ok(hex::encode(md5::Md5::digest(data)))
    }
    other => Err(Error::invalid_param(format!(
      "unsupported bill hash type: {other}"
    ))),
  }
}

/// Verify the hash of a bill file (case-insensitive comparison).
pub fn verify_bill_hash(hash_type: &str, data: &[u8], expected_hash: &str) -> Result<()> {
  let actual = bill_hash(hash_type, data)?;
  if actual.eq_ignore_ascii_case(expected_hash.trim()) {
    Ok(())
  } else {
    Err(Error::signature(format!(
      "bill hash mismatch: expected {expected_hash}, got {actual}"
    )))
  }
}

/// Decode a downloaded bill: decompress GZIP (if needed), verify the hash (if
/// provided), and return the plain bill bytes.
pub fn decode_bill(
  downloaded: &[u8],
  hash_type: Option<&str>,
  expected_hash: Option<&str>,
) -> Result<Vec<u8>> {
  let plain = ungzip(downloaded)?;
  if let (Some(hash_type), Some(expected)) = (hash_type, expected_hash)
    && !hash_type.is_empty()
    && !expected.is_empty()
  {
    verify_bill_hash(hash_type, &plain, expected)?;
  }
  Ok(plain)
}

#[cfg(test)]
mod tests {
  use super::*;
  use flate2::Compression;
  use flate2::write::GzEncoder;
  use std::io::Write;

  fn gzip(data: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
  }

  #[test]
  fn roundtrips_gzip_and_plain() {
    let plain = b"trade_no,out_trade_no,amount\n2024,ORDER_1,0.01\n";
    let compressed = gzip(plain);
    assert!(is_gzip(&compressed));
    assert_eq!(ungzip(&compressed).unwrap(), plain);
    assert_eq!(ungzip(plain).unwrap(), plain);
  }

  #[test]
  fn computes_and_verifies_hashes() {
    let data = b"hello bill";
    assert_eq!(
      bill_hash("SHA1", data).unwrap(),
      "0278b3b391157c8a4077fbd50ec03875ba9bee79"
    );
    assert_eq!(
      bill_hash("SHA256", data).unwrap(),
      "2829ae8312737ba8cec3f53fa8842b03fd2a96f72c2c11334a35e5988f09a995"
    );
    assert_eq!(
      bill_hash("MD5", data).unwrap(),
      "2469f11e6b4a970db5c5e3db7767ace2"
    );
    verify_bill_hash("SHA1", data, "0278B3B391157C8A4077FBD50EC03875BA9BEE79").unwrap();
    assert!(verify_bill_hash("SHA1", data, "deadbeef").is_err());
    assert!(bill_hash("CRC32", data).is_err());
  }

  #[test]
  fn decode_bill_decompresses_and_checks_hash() {
    let plain = b"bill,content
";
    let compressed = gzip(plain);
    let digest = bill_hash("SHA1", plain).unwrap();
    assert_eq!(
      decode_bill(&compressed, Some("SHA1"), Some(&digest)).unwrap(),
      plain
    );
    assert!(decode_bill(&compressed, Some("SHA1"), Some("bad")).is_err());
    assert_eq!(decode_bill(plain, None, None).unwrap(), plain);
  }

  #[test]
  fn ungzip_respects_size_limit() {
    let big = vec![b'a'; 4096];
    let compressed = gzip(&big);
    assert!(ungzip_with_limit(&compressed, 1024).is_err());
    assert_eq!(ungzip_with_limit(&compressed, 4096).unwrap().len(), 4096);
  }
}
