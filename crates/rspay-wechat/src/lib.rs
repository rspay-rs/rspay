//! # rspay-wechat
//!
//! WeChat Pay v3 (微信支付 API v3) channel for rspay:
//!
//! - `WECHATPAY2-SHA256-RSA2048` request signing
//! - JSAPI / 小程序、Native、H5、App 下单
//! - 订单查询、关单、退款、退款查询
//! - 微信平台证书自动下载、解密、选择与定时刷新（`GET /v3/certificates`）
//! - 响应与回调验签（微信平台证书 / 微信支付公钥）
//! - 回调解密（AES-256-GCM）
//! - 敏感字段 RSA-OAEP 加密与解密
//!
//! ## Example
//!
//! ```no_run
//! use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
//! use rspay_wechat::{WechatClient, WechatConfig};
//!
//! # async fn demo() -> rspay_core::Result<()> {
//! let config = WechatConfig::new(
//!   "1900000001",
//!   "wx1234567890abcdef",
//!   "MERCHANT_CERT_SERIAL",
//!   "0123456789ABCDEF0123456789ABCDEF",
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

#![doc(html_root_url = "https://docs.rs/rspay-wechat/0.1.0")]

/// Platform certificate download, decryption and selection.
pub mod cert;
mod client;
/// Client configuration and platform key registration.
pub mod config;
/// Wire models for profit sharing and merchant transfer APIs.
pub mod models;
/// API v3 signing, verification, SDK parameter generation and notify decryption.
pub mod sign;

pub use cert::{PlatformCertificate, decrypt_certificates_response, select_newest};
pub use client::WechatClient;
pub use config::{PROD_BASE_URL, WechatConfig};
pub use sign::{
  AUTH_SCHEMA, AppPayParams, JsapiPayParams, NotifyResource, SignatureHeaders, app_pay_params,
  authorization_header, decrypt_notify_resource, jsapi_pay_params, verify_signature,
};
