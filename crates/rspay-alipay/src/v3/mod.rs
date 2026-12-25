//! Alipay OpenAPI v3 channel.
//!
//! OpenAPI v3 uses a REST-style JSON protocol:
//!
//! - Request signing: `Authorization: ALIPAY-SHA256withRSA app_id=...,app_cert_sn=...,nonce=...,timestamp=...,sign=...`
//! - Response verification: `alipay-timestamp`, `alipay-nonce`, `alipay-signature` headers
//! - Base URL: `https://openapi.alipay.com` (sandbox: `https://openapi-sandbox.dl.alipaydev.com`)
//! - Endpoints under `/v3/alipay/trade/*`, `/v3/alipay/fund/trans/*` and
//!   `/v3/alipay/data/dataservice/bill/*`
//!
//! App / H5 / Page payments still use the v2 `gateway.do` signed URL format;
//! [`AlipayV3Client`] builds those URLs with the same keys and certificates.
//!
//! ## Example
//!
//! ```no_run
//! use rspay_alipay::v3::{AlipayV3Client, TradePrecreateRequest};
//! use rspay_alipay::AlipayConfig;
//!
//! # async fn demo() -> rspay_core::Result<()> {
//! let config = AlipayConfig::new(
//!   "2021000000000000",
//!   std::fs::read_to_string("app_private_key.pem").unwrap(),
//!   std::fs::read_to_string("alipay_public_key.pem").unwrap(),
//! )?;
//! let client = AlipayV3Client::new(config)?;
//! let resp = client
//!   .trade_precreate(&TradePrecreateRequest {
//!     out_trade_no: "ORDER_0001".into(),
//!     total_amount: "0.01".into(),
//!     subject: "Demo order".into(),
//!     ..TradePrecreateRequest::default()
//!   })
//!   .await?;
//! println!("{resp:?}");
//! # Ok(())
//! # }
//! ```

mod client;
/// Wire models for the Alipay OpenAPI v3 endpoints.
pub mod models;
/// OpenAPI v3 request signing and response verification.
pub mod sign;

pub use client::{
  AlipayV3Client, PATH_BILL_DOWNLOAD_URL_QUERY, PATH_FUND_TRANS_COMMON_QUERY, PATH_FUND_TRANS_UNI_TRANSFER,
  PATH_TRADE_CANCEL, PATH_TRADE_CLOSE, PATH_TRADE_CREATE, PATH_TRADE_FASTPAY_REFUND_QUERY,
  PATH_TRADE_ORDER_SETTLE, PATH_TRADE_ORDER_SETTLE_QUERY, PATH_TRADE_PAY, PATH_TRADE_PRECREATE,
  PATH_TRADE_QUERY, PATH_TRADE_REFUND,
};
pub use models::*;
pub use sign::{
  AUTH_SCHEMA, Authorization, HEADER_APP_AUTH_TOKEN, HEADER_AUTHORIZATION, HEADER_NONCE, HEADER_REQUEST_ID,
  HEADER_SDK_VERSION, HEADER_SIGNATURE, HEADER_TIMESTAMP, authorization_header, response_sign_content,
  verify_response,
};
