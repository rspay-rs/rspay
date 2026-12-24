//! # rspay-alipay
//!
//! Alipay (支付宝) channel for rspay, covering openapi v2:
//!
//! - RSA2 / RSA request signing (public-key mode and public-key certificate mode)
//! - `alipay.trade.precreate`, `alipay.trade.create`, `alipay.trade.app.pay`,
//!   `alipay.trade.wap.pay`, `alipay.trade.page.pay`
//! - `alipay.trade.query`, `alipay.trade.close`, `alipay.trade.cancel`,
//!   `alipay.trade.refund`, `alipay.trade.page.refund`, `alipay.trade.fastpay.refund.query`
//! - Synchronous response signature verification (raw JSON node extraction)
//! - Asynchronous notification verification and parsing
//! - Alipay-compatible `app_cert_sn` / `alipay_root_cert_sn` computation
//!
//! ## Example
//!
//! ```no_run
//! use rspay_alipay::{AlipayClient, AlipayConfig};
//! use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
//!
//! # async fn demo() -> rspay_core::Result<()> {
//! let config = AlipayConfig::new(
//!   "2021000000000000",
//!   std::fs::read_to_string("app_private_key.pem").unwrap(),
//!   std::fs::read_to_string("alipay_public_key.pem").unwrap(),
//! )?;
//! let client = AlipayClient::new(config)?;
//!
//! let resp = client
//!   .create_payment(
//!     &CreatePaymentRequest::new(
//!       "ORDER_0001",
//!       Amount::from_yuan_str("0.01")?,
//!       "Demo order",
//!       PaymentScene::Native,
//!     )
//!     .with_notify_url("https://example.com/alipay/notify"),
//!   )
//!   .await?;
//! println!("{resp:?}");
//! # Ok(())
//! # }
//! ```

#![doc(html_root_url = "https://docs.rs/rspay-alipay/0.1.0")]

mod client;
/// Client configuration and certificate mode helpers.
pub mod config;
/// Wire models for the supported Alipay endpoints.
pub mod models;
/// Canonical signing and URL encoding helpers.
pub mod sign;

pub use client::AlipayClient;
pub use config::{AlipayConfig, PROD_GATEWAY, SANDBOX_GATEWAY};
pub use models::*;
pub use sign::{SignType, canonicalize, encode_url_params, sign_params, verify_params};
