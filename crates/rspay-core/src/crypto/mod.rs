//! Cryptographic primitives shared by payment channels.
//!
//! - `rsa`: RSASSA-PKCS1-v1_5 signing / verification and RSA-OAEP encryption
//! - `aes`: AES-256-GCM authenticated encryption (WeChat Pay notify payloads)
//! - `cert`: X.509 parsing and Alipay-compatible certificate serial numbers
//! - `hash`: digest helpers used by the signature schemes

/// AES-256-GCM authenticated encryption.
pub mod aes;
/// X.509 certificate parsing and serial number computation.
pub mod cert;
/// Digest helpers.
pub mod hash;
/// RSA signing, verification and OAEP encryption.
pub mod rsa;

pub use aes::{
  aes256_gcm_decrypt, aes256_gcm_decrypt_any_nonce, aes256_gcm_encrypt, aes256_gcm_encrypt_any_nonce,
};
pub use cert::{Certificate, is_rsa_signature_oid, root_cert_sn};
pub use hash::HashAlgorithm;
pub use rsa::{RsaSigner, RsaVerifier};
