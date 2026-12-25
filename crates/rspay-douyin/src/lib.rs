//! # rspay-douyin
//!
//! Douyin Pay (抖音支付) channel for rspay:
//!
//! - `DouyinPay-RSA` request signing (5-line signed message)
//! - App / JSAPI / Native / H5 下单
//! - 订单查询、关单、退款、退款查询
//! - 响应与回调验签（`Douyinpay-Timestamp` 时间窗校验 + 平台证书）
//! - 回调解密（AES-256-GCM，支持任意长度 nonce）与强类型解析
//!   （`parse_notify` + `decrypt_notify_pay` / `refund` / `profit_result` /
//!   `profit_dynamic` / `transfer`）
//! - 敏感字段 RSA PKCS#1 v1.5 加解密
//! - 账单申请与下载（交易 / 资金 / 分账账单）
//! - 分账（申请 / 查询 / 回退 / 完结 / 剩余待分 / 接收方管理）
//! - 商家转账（转账 / 商户单号查询 / 抖音单号查询）
//!
//! ## Example
//!
//! ```no_run
//! use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
//! use rspay_douyin::{DouyinClient, DouyinConfig};
//!
//! # async fn demo() -> rspay_core::Result<()> {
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

#![doc(html_root_url = "https://docs.rs/rspay-douyin/0.2.0")]

mod client;
/// Client configuration and platform certificate registration.
pub mod config;
/// Wire models for Douyin Pay APIs.
pub mod models;
/// Request signing, verification, SDK parameters and notify decryption.
pub mod sign;

pub use client::DouyinClient;
pub use config::{DEFAULT_TIMESTAMP_WINDOW, DouyinConfig, PROD_BASE_URL};
pub use sign::{
  APP_PACKAGE, AUTH_SCHEMA, AppPayParams, JsapiPayParams, NotifyResource, SIGN_TYPE_RSA, SignatureHeaders,
  app_pay_params, authorization_header, decrypt_notify_resource, decrypt_notify_resource_to, decrypt_text,
  encrypt_text, jsapi_pay_params, verify_signature,
};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
