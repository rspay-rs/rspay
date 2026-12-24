//! Compatibility tests for Alipay certificate serial number computation.
//!
//! The fixture certificates under `tests/fixtures/gopay_*` are the public test
//! certificates shipped with go-pay/gopay; the expected values were derived
//! independently with OpenSSL and match gopay's `GetRootCertSN` output.

use rspay_core::crypto::{Certificate, root_cert_sn};

const GOPAY_PUBLIC_CERT: &[u8] = include_bytes!("fixtures/gopay_alipay_public_cert.pem");
const GOPAY_ROOT_CERT: &[u8] = include_bytes!("fixtures/gopay_alipay_root_cert.pem");

#[test]
fn public_cert_sn_matches_go_sdk_algorithm() {
  let cert = Certificate::from_pem(GOPAY_PUBLIC_CERT).unwrap();
  assert_eq!(
    cert.issuer,
    "CN=Ant Financial Certification Authority Class 2 R1 test,OU=Certification Authority test,O=Ant Financial test,C=CN"
  );
  assert_eq!(cert.serial_decimal, "42717148703310028089966079920726168707");
  assert_eq!(cert.cert_sn(), "b09baa7d1d5b198c713b230c5a6ec8e7");
  assert!(cert.is_rsa_signature());
}

#[test]
fn root_cert_sn_filters_non_rsa_certificates() {
  // The bundle contains SM2, RSA-SHA256, ECDSA-SHA384 and RSA-SHA1 certificates;
  // only the two RSA-signed ones contribute to alipay_root_cert_sn.
  assert_eq!(
    root_cert_sn(GOPAY_ROOT_CERT).unwrap(),
    "687b59193f3f462dd5336e5abf83c5d8_02941eef3187dddf3d3b83462e1dfcf6"
  );
}

#[test]
fn generated_certificate_sn_is_stable() {
  let cert = Certificate::from_pem(include_bytes!("fixtures/app_cert.pem")).unwrap();
  assert_eq!(cert.issuer, "CN=Rspay Test Root CA,O=Rspay Test,C=CN");
  assert_eq!(cert.cert_sn().len(), 32);
  assert!(cert.rsa_public_key().is_ok());
}
