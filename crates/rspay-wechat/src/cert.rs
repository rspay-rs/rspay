//! WeChat Pay platform certificate download and decryption.
//!
//! WeChat publishes its platform certificates at `GET /v3/certificates`. Each
//! certificate is encrypted with the merchant's APIv3 key (AES-256-GCM), so the
//! response itself cannot be verified before the keys are known — this mirrors
//! the official SDK behaviour.

use chrono::{DateTime, Utc};
use rspay_core::crypto::{Certificate, aes256_gcm_decrypt};
use rspay_core::{Error, Result};
use serde::{Deserialize, Serialize};

/// A decrypted WeChat Pay platform certificate.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformCertificate {
  /// Certificate serial number (`Wechatpay-Serial` header value).
  pub serial_no: String,
  /// Time the certificate became effective (RFC 3339).
  #[serde(default)]
  pub effective_time: String,
  /// Time the certificate expires (RFC 3339).
  #[serde(default)]
  pub expire_time: String,
  /// PEM encoded X.509 certificate.
  pub public_key_pem: String,
}

impl PlatformCertificate {
  /// Returns true when `expire_time` is in the past.
  pub fn is_expired(&self) -> bool {
    parse_time(&self.expire_time).is_some_and(|t| t <= Utc::now())
  }

  /// Parse the certificate and extract its RSA public key verifier.
  pub fn verifier(&self) -> Result<rspay_core::crypto::RsaVerifier> {
    rspay_core::crypto::RsaVerifier::from_pem(&self.public_key_pem)
  }

  /// Parse the embedded X.509 certificate metadata.
  pub fn certificate(&self) -> Result<Certificate> {
    Certificate::from_pem(self.public_key_pem.as_bytes())
  }
}

fn parse_time(value: &str) -> Option<DateTime<Utc>> {
  if value.is_empty() {
    return None;
  }
  DateTime::parse_from_rfc3339(value)
    .ok()
    .map(|dt| dt.with_timezone(&Utc))
}

/// Wire model of `GET /v3/certificates`.
#[derive(Debug, Deserialize)]
struct CertificatesResponse {
  #[serde(default)]
  data: Vec<CertData>,
}

#[derive(Debug, Deserialize)]
struct CertData {
  serial_no: String,
  #[serde(default)]
  effective_time: String,
  #[serde(default)]
  expire_time: String,
  encrypt_certificate: EncryptCertificate,
}

#[derive(Debug, Deserialize)]
struct EncryptCertificate {
  #[serde(default)]
  algorithm: String,
  #[serde(default)]
  nonce: String,
  #[serde(default)]
  associated_data: String,
  ciphertext: String,
}

/// Decrypt a `GET /v3/certificates` response body with the merchant APIv3 key.
pub fn decrypt_certificates_response(api_v3_key: &[u8], body: &str) -> Result<Vec<PlatformCertificate>> {
  let response: CertificatesResponse = serde_json::from_str(body)?;
  let mut certs = Vec::with_capacity(response.data.len());
  for item in response.data {
    let enc = item.encrypt_certificate;
    if !enc.algorithm.is_empty() && enc.algorithm != "AEAD_AES_256_GCM" {
      return Err(Error::crypto(format!(
        "unsupported certificate encryption algorithm: {}",
        enc.algorithm
      )));
    }
    let ciphertext =
      base64::Engine::decode(&base64::engine::general_purpose::STANDARD, enc.ciphertext.trim())
        .map_err(|e| Error::crypto(format!("invalid certificate ciphertext: {e}")))?;
    let plaintext = aes256_gcm_decrypt(
      api_v3_key,
      enc.nonce.as_bytes(),
      enc.associated_data.as_bytes(),
      &ciphertext,
    )?;
    let public_key_pem = String::from_utf8(plaintext)
      .map_err(|_| Error::crypto("decrypted platform certificate is not valid UTF-8"))?;
    certs.push(PlatformCertificate {
      serial_no: item.serial_no,
      effective_time: item.effective_time,
      expire_time: item.expire_time,
      public_key_pem,
    });
  }
  Ok(certs)
}

/// Select the newest non-expired certificate (by `effective_time`).
pub fn select_newest(certs: &[PlatformCertificate]) -> Option<&PlatformCertificate> {
  let now = Utc::now();
  certs
    .iter()
    .filter(|cert| parse_time(&cert.expire_time).is_none_or(|expire| expire > now))
    .max_by_key(|cert| parse_time(&cert.effective_time))
}
