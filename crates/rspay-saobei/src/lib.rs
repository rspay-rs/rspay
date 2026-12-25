//! # rspay-saobei
//!
//! Saobei (扫呗) payment channel for rspay:
//!
//! - MD5 signing (`sorted k=v&...&access_token=...`)
//! - Mini program pay / barcode pay / query / refund / refund query
//! - Notification verification and parsing (`parse_notify` / `parse_notify_data`)

#![doc(html_root_url = "https://docs.rs/rspay-saobei/0.2.0")]

mod client;
/// Client configuration.
pub mod config;
/// Wire models for Saobei APIs.
pub mod models;
/// Saobei signing and verification.
pub mod sign;

pub use client::SaobeiClient;
pub use config::{PROD_BASE_URL, SANDBOX_BASE_URL, SaobeiConfig};
pub use models::*;
pub use sign::{sign, verify};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
