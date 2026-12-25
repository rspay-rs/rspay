//! WeChat Pay v2 (XML protocol) channel.
//!
//! WeChat Pay v2 exchanges flat `<xml>` documents signed with MD5 or
//! HMAC-SHA256 (`k=v&...&key=API_KEY`, uppercase hex). This module mirrors
//! gopay's `wechat` package:
//!
//! - Unified order, micropay, order query, close order, reverse
//! - Refund, refund query, trade bill / fund flow bill download
//! - Enterprise transfers, bank card transfers, RSA public key fetch
//! - Profit sharing (single / multi / query / finish / return / receivers)
//! - Cash / group / mini program red packets
//! - Customs declaration submit / query / re-declare
//! - Papay (代扣): pure signing URLs, pre-signing, contract signing during
//!   payment, deduction, termination and contract query
//! - WeChat Open Platform OAuth2 helpers (`WechatOauth2Client`)
//! - Payment notify verification and refund notify decryption (AES-256-ECB)
//! - JSAPI / App `paySign` helpers
//!
//! Most APIs use MD5 signing by default; profit sharing and fund flow APIs
//! require HMAC-SHA256. Refund, reverse, transfer, profit-sharing and red
//! packet APIs require the merchant client certificate
//! (`apiclient_cert.pem` + `apiclient_key.pem`).
//!
//! ## Example
//!
//! ```no_run
//! use rspay_wechat::v2::{UnifiedOrderRequest, WechatV2Client, WechatV2Config};
//!
//! # async fn demo() -> rspay_core::Result<()> {
//! let config = WechatV2Config::new("wx1234567890abcdef", "1900000001", "API_KEY_32_CHARS")?;
//! let client = WechatV2Client::new(config)?;
//! let resp = client
//!   .unified_order(&UnifiedOrderRequest {
//!     out_trade_no: "ORDER_0001".into(),
//!     body: "Demo order".into(),
//!     total_fee: 1,
//!     spbill_create_ip: "127.0.0.1".into(),
//!     notify_url: "https://example.com/wechat/notify".into(),
//!     trade_type: "NATIVE".into(),
//!     ..UnifiedOrderRequest::default()
//!   })
//!   .await?;
//! println!("code_url = {}", resp.code_url);
//! # Ok(())
//! # }
//! ```

mod client;
/// WeChat Pay v2 client configuration.
pub mod config;
/// Customs declaration (海关申报) APIs.
mod customs;
/// Wire models for the WeChat Pay v2 XML endpoints.
pub mod models;
/// WeChat Open Platform OAuth2 helpers.
mod oauth2;
/// Papay (代扣 / 签约) APIs.
mod papay;
/// WeChat Pay v2 signing, paySign helpers and refund notify decryption.
pub mod sign;
/// Flat XML parsing and serialization helpers.
pub mod xml;

pub use client::{WechatV2Client, endpoints};
pub use config::{
  FRAUD_BASE_URL, HK_BASE_URL, OAUTH2_BASE_URL, PROD_BASE_URL, PROD_BASE_URL_2, SANDBOX_SIGN_KEY_URL,
  US_BASE_URL, WechatV2Config,
};
pub use models::*;
pub use oauth2::WechatOauth2Client;
pub use sign::{
  AppPayParams, JsapiPayParams, SignType, app_pay_params, canonicalize, decrypt_refund_notify_req_info,
  jsapi_pay_params, sign_content, sign_params, verify_params, verify_params_with_default,
};
pub use xml::{cdata, parse_xml, to_xml};
