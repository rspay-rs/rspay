//! # rspay-cmbpay
//!
//! CMB (招商银行) aggregated payment channel for rspay:
//!
//! - SM2/SM3 signing and verification (default distinguishing identifier)
//! - SM4-ECB sensitive-field encryption and SM2 digital envelope
//! - QR code apply / online pay / barcode pay / order query / refund / close
//! - Notification verification, parsing and signed acknowledgement

#![doc(html_root_url = "https://docs.rs/rspay-cmbpay/0.1.0")]

mod client;
/// Client configuration.
pub mod config;
/// SM2/SM3/SM4 cryptography and envelope helpers.
pub mod crypto;
/// Wire models for CMB aggregated payment APIs.
pub mod models;

pub use client::CmbpayClient;
pub use config::{CmbpayConfig, HOST_PROD, HOST_UAT};
pub use crypto::{
  DEFAULT_DIST_ID, ENVELOPE_ENCODING, ENVELOPE_VERSION, SIGN_METHOD, build_sign_string, header_sign,
  load_private_key_hex, load_public_key_base64, random_sm4_key, sign_base64, sign_hex, sm4_decrypt_base64,
  sm4_encrypt_base64, verify_base64, verify_hex,
};
pub use models::*;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
