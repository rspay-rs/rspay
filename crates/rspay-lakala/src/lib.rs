//! # rspay-lakala
//!
//! Lakala (拉卡拉) payment channel for rspay:
//!
//! - SHA-256 signing (`{partner_code}&{time}&{nonce_str}&{credential_code}`)
//! - QR code / Native / H5 / JSAPI / mini program / Native JSAPI / retail /
//!   web gateway / SDK orders
//! - Jump pages: QR code, H5, Alipay+ H5, WeChat / Alipay / Alipay+ JSAPI
//! - Customs reports (报关): single / separate create, status, modify and resend
//! - Order status query, close, refund and refund query
//! - Exchange rate, encryption key, order list, transaction list, settlements, coupons
//! - Notification verification and parsing

#![doc(html_root_url = "https://docs.rs/rspay-lakala/0.2.0")]

mod client;
/// Client configuration.
pub mod config;
/// Endpoint path templates.
pub mod endpoints;
/// Wire models for Lakala APIs.
pub mod models;
/// Lakala signing and verification.
pub mod sign;

pub use client::LakalaClient;
pub use config::{LakalaConfig, PROD_BASE_URL};
pub use endpoints::*;
pub use models::*;
pub use sign::{sign, verify};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
