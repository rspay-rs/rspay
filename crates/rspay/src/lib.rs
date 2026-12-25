//! # rspay
//!
//! A Rust payment SDK comparable to [`go-pay/gopay`](https://github.com/go-pay/gopay).
//!
//! `rspay` is split into focused crates:
//!
//! | Crate | Purpose |
//! |-------|---------|
//! | [`rspay_core`] | Shared types, cryptography, HTTP client, [`PaymentChannel`] trait |
//! | `rspay-alipay` | Alipay openapi v2 & OpenAPI v3 (RSA2, public-key and certificate modes) |
//! | `rspay-wechat` | WeChat Pay v3 & v2 XML (API v3 signing, AEAD notify decryption, XML MD5/HMAC signing) |
//! | `rspay-douyin` | Douyin Pay (DouyinPay-RSA signing, AEAD notify decryption) |
//! | `rspay-qq` | QQ Pay (XML protocol, MD5 / HMAC-SHA256 signing) |
//! | `rspay-apple` | Apple App Store Server API & notification v2 verification (subscription/notification client, not a `PaymentChannel`) |
//! | `rspay-paypal` | PayPal REST API (OAuth2, Orders v2, Payments v2, Payouts, Webhooks) |
//! | `rspay-stripe` | Stripe REST API (form-encoded PaymentIntents, Checkout Sessions, Refunds, Payouts, webhooks, reporting) |
//! | `rspay-lakala` | Lakala (拉卡拉) — SHA-256 signing, QR/H5/JSAPI orders |
//! | `rspay-allinpay` | Allinpay (通联支付) — RSA signing, unified/scan/native pay |
//! | `rspay-saobei` | Saobei (扫呗) — MD5 signing, mini program/barcode pay |
//! | `rspay-cmbpay` | CMB (招商银行) — SM2/SM3/SM4 signing, aggregated payment |
//! | `rspay-jdpay` | JD Pay (京东支付) — XML envelope, 3DES field encryption, raw RSA PKCS#1 v1.5 signing |
//! | `rspay-meituan` | Meituan Pay (美团支付) — SHA-256 JSON API signing, precreate/query/refund |
//! | `rspay-notify` | Unified notification HTTP dispatch (`NotifyRouter`, desirable integration) |
//!
//! This umbrella crate re-exports everything behind feature flags:
//!
//! ```toml
//! [dependencies]
//! rspay = { version = "0.2", features = ["alipay", "wechat"] }
//! ```
//!
//! ## Quick start (Alipay)
//!
//! ```no_run
//! use rspay::alipay::{AlipayClient, AlipayConfig};
//! use rspay::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
//!
//! # async fn demo() -> rspay::Result<()> {
//! let config = AlipayConfig::sandbox(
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
//!
//! ## Quick start (WeChat Pay v3)
//!
//! ```no_run
//! use rspay::wechat::{WechatClient, WechatConfig};
//! use rspay::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
//!
//! # async fn demo() -> rspay::Result<()> {
//! let config = WechatConfig::new(
//!   "1900000001",
//!   "APPID_123456",
//!   "MERCHANT_SERIAL_NO",
//!   "32_BYTE_API_V3_KEY_0123456789ABCD",
//!   std::fs::read_to_string("apiclient_key.pem").unwrap(),
//! )?;
//! let client = WechatClient::new(config)?;
//!
//! let resp = client
//!   .create_payment(
//!     &CreatePaymentRequest::new(
//!       "ORDER_0001",
//!       Amount::from_cents(1),
//!       "Demo order",
//!       PaymentScene::Native,
//!     )
//!     .with_notify_url("https://example.com/wechat/notify"),
//!   )
//!   .await?;
//! println!("{resp:?}");
//! # Ok(())
//! # }
//! ```
//!
//! ## Quick start (Douyin Pay)
//!
//! ```no_run
//! use rspay::douyin::{DouyinClient, DouyinConfig};
//! use rspay::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
//!
//! # async fn demo() -> rspay::Result<()> {
//! let config = DouyinConfig::new(
//!   "1900000001",
//!   "MERCHANT_CERT_SERIAL",
//!   "0123456789ABCDEF0123456789ABCDEF",
//!   std::fs::read_to_string("apiclient_key.pem").unwrap(),
//! )?
//! .app_id("dy1234567890abcdef")
//! .with_platform_key(
//!   "PLATFORM_SERIAL",
//!   std::fs::read_to_string("douyin_platform_cert.pem").unwrap(),
//! )?;
//! let client = DouyinClient::new(config)?;
//!
//! let resp = client
//!   .create_payment(
//!     &CreatePaymentRequest::new(
//!       "ORDER_0001",
//!       Amount::from_cents(1),
//!       "Demo order",
//!       PaymentScene::Native,
//!     )
//!     .with_notify_url("https://example.com/douyin/notify"),
//!   )
//!   .await?;
//! println!("{resp:?}");
//! # Ok(())
//! # }
//! ```

#![doc(html_root_url = "https://docs.rs/rspay/0.2.0")]

pub use rspay_core::*;

#[cfg(feature = "alipay")]
pub use rspay_alipay as alipay;

#[cfg(feature = "wechat")]
pub use rspay_wechat as wechat;

#[cfg(feature = "douyin")]
pub use rspay_douyin as douyin;

#[cfg(feature = "qq")]
pub use rspay_qq as qq;

#[cfg(feature = "apple")]
pub use rspay_apple as apple;

#[cfg(feature = "paypal")]
pub use rspay_paypal as paypal;

#[cfg(feature = "stripe")]
pub use rspay_stripe as stripe;

#[cfg(feature = "lakala")]
pub use rspay_lakala as lakala;

#[cfg(feature = "allinpay")]
pub use rspay_allinpay as allinpay;

#[cfg(feature = "saobei")]
pub use rspay_saobei as saobei;

#[cfg(feature = "cmbpay")]
pub use rspay_cmbpay as cmbpay;

#[cfg(feature = "jdpay")]
pub use rspay_jdpay as jdpay;

#[cfg(feature = "meituan")]
pub use rspay_meituan as meituan;

#[cfg(feature = "notify")]
pub use rspay_notify as notify;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
