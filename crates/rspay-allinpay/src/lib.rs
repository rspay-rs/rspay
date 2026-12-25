//! # rspay-allinpay
//!
//! Allinpay (通联支付) payment channel for rspay:
//!
//! - RSA-SHA1 signing (`{cusid, appid, signtype, version, randomstr, ...}`)
//! - Unified pay / scan pay / native pay / native close
//! - Query / query confirm / refund / cancel / close
//! - Notification verification and parsing (`parse_notify` / `parse_notify_data`)

#![doc(html_root_url = "https://docs.rs/rspay-allinpay/0.2.0")]

mod client;
/// Client configuration.
pub mod config;
/// Wire models for Allinpay APIs.
pub mod models;

pub use client::{AllinpayClient, canonicalize};
pub use config::{AllinpayConfig, PROD_BASE_URL, SANDBOX_BASE_URL};
pub use models::*;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
