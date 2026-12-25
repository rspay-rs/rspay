//! # rspay-wechat
//!
//! WeChat Pay (微信支付) channel for rspay, covering API v3 and the legacy v2
//! XML protocol:
//!
//! ## API v3 ([`WechatClient`])
//!
//! - `WECHATPAY2-SHA256-RSA2048` request signing
//! - JSAPI / 小程序、Native、H5、App 下单
//! - 订单查询、关单、退款、退款查询
//! - 分账、商家转账、对账单
//! - 合单支付（Native / JSAPI / App / H5、查询、关单）与服务商支付（Native / JSAPI / App / H5、查询、关单）
//! - 委托代扣（预签约、协议查询 / 解约、预约扣费创建 / 查询、受理扣款）
//! - 电商收付通（二级商户进件、分账、补差、退款、余额 / 来账、提现）
//! - 支付分（商户预授权、授权查询 / 解除、服务订单创建 / 查询 / 取消 / 修改 / 完结 / 催收 / 同步、创单结单合并）
//! - 消费者投诉（通知回调地址管理、投诉列表 / 详情 / 协商历史、回复 / 完结 / 更新退款审批 / 即时服务、图片上传下载）
//! - 营销：代金券（批次创建 / 激活 / 暂停 / 重启 / 列表 / 详情 / 发放、券详情 / 可用商户 / 可用单品 / 用户券、核销与退款明细、回调地址）、
//!   商家券（批次创建 / 详情 / 预算与信息修改、核销、用户券、预存 code、关联 / 取消关联、发放 / 退券 / 失效、补差付款、回调地址）、
//!   支付有礼（活动创建 / 列表 / 详情 / 指定商品 / 终止 / 发券商户增删查）、
//!   点金计划（开关、商家小票、同业过滤、广告展示）
//! - 电子发票：发票卡券模板、开发选项配置、抬头填写链接 / 用户抬头、商户开票基础信息 / 税收分类编码、
//!   开具 / 冲红 / 查询 / 下载信息 / 上传文件 / 插入卡包
//! - 特约商户进件：提交申请单 / 查询申请状态、修改 / 查询结算账户、查询结算账户修改申请状态
//! - 免确认收款授权：转账并授权、单独授权、查询授权结果、解除授权
//! - 扩展服务：付款码支付 / 撤销（直连与服务商）、异常退款、支付分服务商模式、先享卡、支付即服务、
//!   QQ 小程序 H5 / 合单 H5 下单、新版商家转账电子回单、支付调起签名参数（JSAPI / App / 小程序）、
//!   智慧商圈、停车服务、合作营销、违规通知回调地址、特约商户管控查询、媒体上传下载、营销图片上传、
//!   银行组件、掌纹支付、医保自费混合支付、分账补充、特约商户资金账单 / 商户来账 / 提现异常文件、
//!   服务商批量转账、代扣预扣费通知
//! - 微信平台证书自动下载、解密、选择与定时刷新（`GET /v3/certificates`）
//! - 响应与回调验签（微信平台证书 / 微信支付公钥）
//! - 直连商户强类型交易 / 退款（`native_prepay` / `jsapi_prepay` / `app_prepay` / `h5_prepay`、
//!   `query_order_*`、`close_order`、`refund_order` / `refund_query`）与支付分签名别名
//! - 回调解密（AES-256-GCM）与强类型解析（`parse_notify` + `decrypt_notify_*`）
//! - 敏感字段 RSA-OAEP 加密与解密（`encrypt_sensitive` / `decrypt_sensitive`、`encrypt_text` / `decrypt_text`）
//!
//! ## API v2 XML ([`v2::WechatV2Client`])
//!
//! - MD5 / HMAC-SHA256 signing (`k=v&...&key=API_KEY`, uppercase hex)
//! - 统一下单、付款码支付、订单查询、关单、撤销
//! - 退款、退款查询、交易账单 / 资金账单下载、交易保障上报
//! - 企业付款、企业付款查询、付款到银行卡、RSA 公钥获取
//! - 分账（单次 / 多次 / 查询 / 完结 / 回退 / 接收方管理）
//! - 现金红包 / 裂变红包 / 小程序红包
//! - 支付回调验签、退款回调解密（AES-256-ECB）
//! - JSAPI / App `paySign` 计算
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

#![doc(html_root_url = "https://docs.rs/rspay-wechat/0.2.0")]

/// Platform certificate download, decryption and selection.
pub mod cert;
mod client;
/// Combine and partner (service-provider) payment APIs.
mod combine;
/// Consumer complaint (消费者投诉) APIs.
mod complaint;
/// Client configuration and platform key registration.
pub mod config;
/// Ecommerce (电商收付通) APIs.
mod ecommerce;
/// Extended service APIs (付款码 / 异常退款 / 支付分服务商 / 先享卡 / 服务人员 / 商圈 /
/// 停车 / 合作营销 / 违规通知 / 媒体 / 银行组件 / 掌纹 / 医保 / 分账补充 / 账单 / 服务商转账).
mod extended;
/// Fapiao (电子发票) APIs.
mod fapiao;
/// Marketing (营销) APIs: 代金券, 商家券 and 点金计划.
mod marketing;
/// Merchant applyment (特约商户进件) and transfer authorization APIs.
mod merchant;
/// Wire models for WeChat Pay v3 APIs.
pub mod models;
/// Typed notification parsing and decryption.
pub mod notify;
/// Papay scheduled deduction (委托代扣) APIs.
mod papay;
/// Pay score (支付分) APIs.
mod payscore;
/// API v3 signing, verification, SDK parameter generation and notify decryption.
pub mod sign;
mod transactions;
/// WeChat Pay v2 (XML protocol) client, models, signing and notify helpers.
pub mod v2;

pub use cert::{PlatformCertificate, decrypt_certificates_response, select_newest};
pub use client::WechatClient;
pub use config::{PROD_BASE_URL, WechatConfig};
pub use extended::decrypt_ecommerce_bill_detail_key;
pub use models::*;
pub use notify::*;
pub use sign::{
  AUTH_SCHEMA, AppPayParams, JsapiPayParams, NotifyResource, ScorePayParams, SignatureHeaders,
  app_pay_params, authorization_header, decrypt_notify_resource, decrypt_text, encrypt_text,
  jsapi_pay_params, score_pay_params, verify_signature, verify_signature_bytes,
};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
