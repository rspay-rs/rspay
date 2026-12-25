//! # rspay-qq
//!
//! QQ Pay (QQ支付) channel for rspay:
//!
//! - XML protocol with MD5 / HMAC-SHA256 signing (sorted `k=v&...&key=API_KEY`)
//! - MicroPay / UnifiedOrder (APP / JSAPI / NATIVE / MINIAPP) / OrderQuery /
//!   CloseOrder / Reverse / Refund / RefundQuery
//! - Trade bill / fund bill (statement) requests
//! - Red packet APIs (create / query / bill download)
//! - Asynchronous notification parsing, signature verification and XML ack

#![doc(html_root_url = "https://docs.rs/rspay-qq/0.2.0")]

mod client;
/// Client configuration.
pub mod config;
/// Wire models for QQ Pay XML responses.
pub mod models;
/// QQ Pay signing and verification.
pub mod sign;
/// Minimal XML helpers for the QQ Pay protocol.
pub mod xml;

pub use client::QqClient;
pub use config::{PROD_BASE_URL, PROD_TLS_BASE_URL, QqConfig};
pub use sign::{SignType, canonicalize, sign_params, verify_params, verify_params_with_default};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
