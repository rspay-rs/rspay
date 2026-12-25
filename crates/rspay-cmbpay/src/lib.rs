//! # rspay-cmbpay
//!
//! CMB (招商银行) aggregated payment channel for rspay:
//!
//! - SM2/SM3 signing and verification (default distinguishing identifier)
//! - SM4-ECB sensitive-field encryption and SM2 digital envelope
//! - QR code apply / online pay / barcode pay / order query / refund / close
//! - Service window pay, Alipay native / APP / WAP, order QR code, WeChat mini
//!   program order, UnionPay cloud pay, e-CNY unified order / payment / sub-wallet,
//!   WeChat PAP query, OpenID query, statement URL
//! - Bill record (对账文件) query with its dedicated host and signing protocol
//! - Notification verification, parsing and signed acknowledgement
//! - Unified `PaymentChannel` and `BillChannel` implementations

#![doc(html_root_url = "https://docs.rs/rspay-cmbpay/0.2.0")]

mod client;
/// Client configuration.
pub mod config;
/// SM2/SM3/SM4 cryptography and envelope helpers.
pub mod crypto;
/// Endpoint paths, hosts and protocol constants.
pub mod endpoints;
/// Wire models for CMB aggregated payment APIs.
pub mod models;
/// Extended wire models for additional CMB aggregated payment APIs.
pub mod models_ext;

pub use client::{CmbpayClient, is_system_error};
pub use config::CmbpayConfig;
pub use crypto::{
  DEFAULT_DIST_ID, ENVELOPE_ENCODING, ENVELOPE_VERSION, Encryptor, SIGN_METHOD, build_sign_string,
  header_sign, load_private_key_hex, load_public_key_base64, random_sm4_key, sign_base64, sign_hex,
  sm2_decrypt_der_base64, sm2_encrypt_der_base64, sm4_decrypt_base64, sm4_encrypt_base64, verify_base64,
  verify_hex,
};
pub use endpoints::*;
pub use models::*;
pub use models_ext::*;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
