//! # rspay-jdpay
//!
//! JD Pay (京东支付) V2.0 channel for rspay:
//!
//! - XML envelope with 3DES-ECB field encryption and raw RSA PKCS#1 v1.5
//!   SHA-256 signing (`RSA/ECB/PKCS1Padding` over the hex digest)
//! - Unified order (`uniorder`), barcode pay (`fkmPay`), query, refund,
//!   revoke, refund query, user relation
//! - PC / H5 `saveOrder` signed form generation
//! - Asynchronous notification decryption, verification and parsing

#![doc(html_root_url = "https://docs.rs/rspay-jdpay/0.1.0")]

mod client;
/// Client configuration.
pub mod config;
/// JD Pay 3DES encryption and raw RSA signing helpers.
pub mod crypto;
/// Wire models for JD Pay XML APIs.
pub mod models;
/// JD Pay signing and XML normalization.
pub mod sign;
/// Minimal XML helpers for the JD Pay protocol.
pub mod xml;

pub use client::JdpayClient;
pub use config::{H5_SAVE_ORDER_URL, JdpayConfig, PC_SAVE_ORDER_URL, PROD_BASE_URL};
pub use models::*;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
