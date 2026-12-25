//! # rspay-meituan
//!
//! Meituan Pay (美团支付) channel for rspay:
//!
//! - JSON API with SHA-256 signing (`sorted k=v&...&key=APP_SECRET`)
//! - Precreate (Native / JSAPI / App / H5), barcode pay, query, refund,
//!   refund query, cancel and close
//! - Asynchronous notification verification (form or JSON) and parsing

#![doc(html_root_url = "https://docs.rs/rspay-meituan/0.1.0")]

mod client;
/// Client configuration.
pub mod config;
/// Wire models for Meituan Pay JSON APIs.
pub mod models;
/// Meituan Pay signing and verification.
pub mod sign;

pub use client::MeituanClient;
pub use config::{CASHIER_BASE_URL, MeituanConfig, PROD_BASE_URL, TEST_BASE_URL};
pub use models::*;
pub use sign::{canonicalize, sign, verify};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
