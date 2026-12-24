use sha1::Sha1;
use sha2::{Digest, Sha256};

/// Digest algorithms used by Alipay / WeChat Pay RSA signatures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HashAlgorithm {
  /// SHA-1, used by Alipay `RSA` (legacy) signatures.
  Sha1,
  /// SHA-256, used by Alipay `RSA2` and WeChat Pay v3.
  Sha256,
}

impl HashAlgorithm {
  /// Compute the digest of `data`.
  pub fn digest(self, data: &[u8]) -> Vec<u8> {
    match self {
      Self::Sha1 => Sha1::digest(data).to_vec(),
      Self::Sha256 => Sha256::digest(data).to_vec(),
    }
  }
}
