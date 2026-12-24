use md5::{Digest, Md5};
use x509_parser::asn1_rs::{Tag, ToDer};
use x509_parser::certificate::X509Certificate;
use x509_parser::pem::Pem;
use x509_parser::prelude::FromDer;
use x509_parser::x509::X509Name;

use super::rsa::RsaVerifier;
use crate::error::{Error, Result};

/// Signature algorithm OIDs that Go's `x509.SignatureAlgorithm.String()` maps to
/// the RSA family accepted by Alipay when computing `alipay_root_cert_sn`.
const ALLOWED_RSA_SIGNATURE_OIDS: &[&str] = &[
  "1.2.840.113549.1.1.2",  // md2WithRSAEncryption
  "1.2.840.113549.1.1.4",  // md5WithRSAEncryption
  "1.2.840.113549.1.1.5",  // sha1WithRSAEncryption
  "1.2.840.113549.1.1.11", // sha256WithRSAEncryption
  "1.2.840.113549.1.1.12", // sha384WithRSAEncryption
  "1.2.840.113549.1.1.13", // sha512WithRSAEncryption
  "1.2.840.113549.1.1.10", // RSASSA-PSS
];

/// Returns true when `oid` is an RSA signature algorithm accepted by Alipay's
/// root certificate serial-number calculation.
pub fn is_rsa_signature_oid(oid: &str) -> bool {
  ALLOWED_RSA_SIGNATURE_OIDS.contains(&oid)
}

fn rdn_type_name(oid: &str) -> &str {
  match oid {
    "2.5.4.6" => "C",
    "2.5.4.10" => "O",
    "2.5.4.11" => "OU",
    "2.5.4.3" => "CN",
    "2.5.4.5" => "SERIALNUMBER",
    "2.5.4.7" => "L",
    "2.5.4.8" => "ST",
    "2.5.4.9" => "STREET",
    "2.5.4.17" => "POSTALCODE",
    other => other,
  }
}

fn decode_utf16_be(bytes: &[u8]) -> String {
  let units: Vec<u16> = bytes
    .as_chunks::<2>()
    .0
    .iter()
    .map(|c| u16::from_be_bytes([c[0], c[1]]))
    .collect();
  String::from_utf16_lossy(&units)
}

fn decode_utf32_be(bytes: &[u8]) -> String {
  let units: Vec<u32> = bytes
    .as_chunks::<4>()
    .0
    .iter()
    .map(|c| u32::from_be_bytes([c[0], c[1], c[2], c[3]]))
    .collect();
  units
    .into_iter()
    .map(char::from_u32)
    .collect::<Option<String>>()
    .unwrap_or_default()
}

fn attribute_value_string(value: &x509_parser::asn1_rs::Any<'_>) -> String {
  match value.tag() {
    Tag::Utf8String
    | Tag::PrintableString
    | Tag::Ia5String
    | Tag::VisibleString
    | Tag::TeletexString
    | Tag::NumericString
    | Tag::GeneralString => String::from_utf8_lossy(value.as_bytes()).into_owned(),
    Tag::BmpString => decode_utf16_be(value.as_bytes()),
    Tag::UniversalString => decode_utf32_be(value.as_bytes()),
    _ => match value.to_der_vec() {
      Ok(der) => format!("#{}", hex::encode(der)),
      Err(_) => format!("#{}", hex::encode(value.as_bytes())),
    },
  }
}

fn escape_rfc2253(value: &str) -> String {
  let chars: Vec<char> = value.chars().collect();
  let mut out = String::with_capacity(value.len());
  for (idx, &c) in chars.iter().enumerate() {
    let is_first = idx == 0;
    let is_last = idx + 1 == chars.len();
    let escape = matches!(c, ',' | '+' | '"' | '\\' | '<' | '>' | ';')
      || (c == ' ' && (is_first || is_last))
      || (c == '#' && is_first);
    if escape {
      out.push('\\');
    }
    out.push(c);
  }
  out
}

/// Format an X.509 distinguished name exactly like Go's `pkix.Name.String()`.
///
/// Alipay computes certificate serial numbers as
/// `md5(Issuer.String() + SerialNumber.String())` using the Go SDK, so this
/// implementation must match Go's ordering (RDN sequence reversed, RDNs joined
/// by `,`, multi-valued RDNs joined by `+`, RFC 2253 escaping).
fn go_rdn_string(name: &X509Name<'_>) -> String {
  let mut out = String::new();
  let rdns: Vec<_> = name.iter().collect();
  for (i, rdn) in rdns.iter().rev().enumerate() {
    if i > 0 {
      out.push(',');
    }
    for (j, attr) in rdn.iter().enumerate() {
      if j > 0 {
        out.push('+');
      }
      let oid = attr.attr_type().to_id_string();
      out.push_str(rdn_type_name(&oid));
      out.push('=');
      let raw = attribute_value_string(attr.attr_value());
      if raw.starts_with('#') {
        // Already DER hex encoded by attribute_value_string.
        out.push_str(&raw);
      } else {
        out.push_str(&escape_rfc2253(&raw));
      }
    }
  }
  out
}

/// A parsed X.509 certificate with Alipay-compatible serial-number helpers.
#[derive(Debug, Clone)]
pub struct Certificate {
  /// The DER encoded certificate.
  pub der: Vec<u8>,
  /// Issuer DN formatted the way Go's `pkix.Name.String()` does.
  pub issuer: String,
  /// Subject DN formatted the same way.
  pub subject: String,
  /// Serial number as a decimal string.
  pub serial_decimal: String,
  /// Unix timestamp of `notBefore`.
  pub not_before: i64,
  /// Unix timestamp of `notAfter`.
  pub not_after: i64,
  /// Signature algorithm OID string.
  pub signature_algorithm_oid: String,
  /// SubjectPublicKeyInfo DER bytes.
  pub spki_der: Vec<u8>,
}

impl Certificate {
  /// Parse the first certificate from a PEM buffer.
  pub fn from_pem(pem: &[u8]) -> Result<Self> {
    let mut certs = Self::all_from_pem(pem)?;
    if certs.is_empty() {
      return Err(Error::crypto("no certificate found in PEM data"));
    }
    Ok(certs.remove(0))
  }

  /// Parse every certificate in a PEM bundle. Invalid blocks are skipped,
  /// matching gopay's tolerance for root certificate bundles.
  pub fn all_from_pem(pem: &[u8]) -> Result<Vec<Self>> {
    let mut certs = Vec::new();
    for item in Pem::iter_from_buffer(pem) {
      let Ok(pem_block) = item else { continue };
      let Ok((_, cert)) = X509Certificate::from_der(&pem_block.contents) else {
        continue;
      };
      certs.push(Self::from_x509(&cert, pem_block.contents.clone()));
    }
    Ok(certs)
  }

  fn from_x509(cert: &X509Certificate<'_>, der: Vec<u8>) -> Self {
    let validity = cert.validity();
    Self {
      der,
      issuer: go_rdn_string(cert.issuer()),
      subject: go_rdn_string(cert.subject()),
      serial_decimal: cert.tbs_certificate.serial.to_str_radix(10),
      not_before: validity.not_before.to_datetime().unix_timestamp(),
      not_after: validity.not_after.to_datetime().unix_timestamp(),
      signature_algorithm_oid: cert.signature_algorithm.algorithm.to_id_string(),
      spki_der: cert.public_key().raw.to_vec(),
    }
  }

  /// Alipay certificate serial number: `hex(md5(issuer + serial_decimal))`.
  pub fn cert_sn(&self) -> String {
    let mut hasher = Md5::new();
    hasher.update(self.issuer.as_bytes());
    hasher.update(self.serial_decimal.as_bytes());
    hex::encode(hasher.finalize())
  }

  /// Returns true if the certificate was signed with an RSA-family algorithm.
  pub fn is_rsa_signature(&self) -> bool {
    is_rsa_signature_oid(&self.signature_algorithm_oid)
  }

  /// Extract the certificate's RSA public key as a verifier.
  pub fn rsa_public_key(&self) -> Result<RsaVerifier> {
    RsaVerifier::from_spki_der(&self.spki_der)
  }
}

/// Compute Alipay's `alipay_root_cert_sn` from a root certificate bundle.
///
/// Only certificates signed with RSA-family algorithms participate, and their
/// serial numbers are joined with `_` in bundle order.
pub fn root_cert_sn(pem: &[u8]) -> Result<String> {
  let certs = Certificate::all_from_pem(pem)?;
  let sns: Vec<String> = certs
    .iter()
    .filter(|cert| cert.is_rsa_signature())
    .map(Certificate::cert_sn)
    .collect();
  if sns.is_empty() {
    return Err(Error::crypto(
      "failed to compute alipay_root_cert_sn: no RSA root certificate found",
    ));
  }
  Ok(sns.join("_"))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn computes_cert_sn_for_fixture() {
    let pem = std::fs::read(concat!(
      env!("CARGO_MANIFEST_DIR"),
      "/tests/fixtures/test_cert.pem"
    ))
    .unwrap();
    let cert = Certificate::from_pem(&pem).unwrap();
    assert_eq!(cert.issuer, "CN=rspay-test");
    assert_eq!(cert.subject, "CN=rspay-test");
    assert_eq!(cert.signature_algorithm_oid, "1.2.840.113549.1.1.11");
    assert!(cert.is_rsa_signature());
    // md5("CN=rspay-test" + serial_decimal)
    let expected = {
      let mut h = Md5::new();
      h.update(cert.issuer.as_bytes());
      h.update(cert.serial_decimal.as_bytes());
      hex::encode(h.finalize())
    };
    assert_eq!(cert.cert_sn(), expected);
    assert_eq!(cert.cert_sn().len(), 32);
    assert!(cert.rsa_public_key().is_ok());
  }
}
