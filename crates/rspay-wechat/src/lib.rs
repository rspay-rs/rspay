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
//! - 微信平台证书自动下载、解密、选择与定时刷新（`GET /v3/certificates`）
//! - 响应与回调验签（微信平台证书 / 微信支付公钥）
//! - 回调解密（AES-256-GCM）
//! - 敏感字段 RSA-OAEP 加密与解密
//!
//! ## API v2 XML ([`v2::WechatV2Client`])
//!
//! - MD5 / HMAC-SHA256 signing (`k=v&...&key=API_KEY`, uppercase hex)
//! - 统一下单、付款码支付、订单查询、关单、撤销
//! - 退款、退款查询、交易账单 / 资金账单下载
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

#![doc(html_root_url = "https://docs.rs/rspay-wechat/0.1.0")]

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
/// Fapiao (电子发票) APIs.
mod fapiao;
/// Marketing (营销) APIs: 代金券, 商家券 and 点金计划.
mod marketing;
/// Merchant applyment (特约商户进件) and transfer authorization APIs.
mod merchant;
/// Wire models for profit sharing and merchant transfer APIs.
pub mod models;
/// Papay scheduled deduction (委托代扣) APIs.
mod papay;
/// Pay score (支付分) APIs.
mod payscore;
/// API v3 signing, verification, SDK parameter generation and notify decryption.
pub mod sign;
/// WeChat Pay v2 (XML protocol) client, models, signing and notify helpers.
pub mod v2;

pub use cert::{PlatformCertificate, decrypt_certificates_response, select_newest};
pub use client::WechatClient;
pub use config::{PROD_BASE_URL, WechatConfig};
pub use models::{
  CombineAmount, CombinePayerInfo, CombineQueryResponse, CombineSubOrderInfo, CombineSubOrderRequest,
  CombineTransactionRequest, ComplaintAdditionalInfo, ComplaintCompleteRequest, ComplaintDetailResponse,
  ComplaintImmediateServiceRequest, ComplaintImmediateServiceResponse, ComplaintItem, ComplaintListResponse,
  ComplaintMedia, ComplaintMediaUploadResponse, ComplaintNegotiationHistoryItem,
  ComplaintNegotiationHistoryResponse, ComplaintNotifyUrlResponse, ComplaintOrderInfo,
  ComplaintResponseRequest, ComplaintReturnAddressInfo, ComplaintServiceOrderInfo, ComplaintSharePowerInfo,
  ComplaintUpdateRefundProgressRequest, EcommerceAccountValidation, EcommerceApplyRequest,
  EcommerceApplyResponse, EcommerceApplyStatusResponse, EcommerceAuditDetail, EcommerceBalanceResponse,
  EcommerceBalanceWithdrawRequest, EcommerceIncomeRecord, EcommerceIncomeRecordResponse,
  EcommercePlatformWithdrawStatusResponse, EcommerceProfitShareFinishRequest,
  EcommerceProfitShareFinishResponse, EcommerceProfitShareRequest, EcommerceProfitShareResponse,
  EcommerceProfitShareReturnRequest, EcommerceProfitShareReturnResponse, EcommerceReceiverRequest,
  EcommerceReceiverRequest2, EcommerceReceiverResponse, EcommerceReceiverResult,
  EcommerceRefundAdvanceResponse, EcommerceRefundAmount, EcommerceRefundQueryResponse,
  EcommerceRefundRequest, EcommerceRefundResponse, EcommerceSubsidiesCancelRequest,
  EcommerceSubsidiesCancelResponse, EcommerceSubsidiesRequest, EcommerceSubsidiesResponse,
  EcommerceSubsidiesReturnRequest, EcommerceSubsidiesReturnResponse, EcommerceUnsplitAmountResponse,
  EcommerceWithdrawCreateResponse, EcommerceWithdrawRequest, EcommerceWithdrawResponse,
  EcommerceWithdrawStatusResponse, FavorAvailableRegion, FavorBatch, FavorBatchCreateResponse,
  FavorBatchGrantResponse, FavorBatchListResponse, FavorBatchStartResponse, FavorBatchTimeResponse,
  FavorCallbackUrlResponse, FavorCallbackUrlSetResponse, FavorConsumeInfo, FavorCutToMessage, FavorDetail,
  FavorFixedNormalCoupon, FavorFlowDownloadResponse, FavorListResponse, FavorNormalCouponInfo,
  FavorStockUseRule, FavorUserCoupon, FavorUserCouponsResponse, GoldPlanManageResponse, H5Response,
  InvoiceBuyerInfo, InvoiceCardInfo, InvoiceCardTemplateResponse, InvoiceExtraInfo, InvoiceFapiaoNumbers,
  InvoiceFileDownloadInfo, InvoiceFileUrlResponse, InvoiceInfo, InvoiceItemInfo, InvoiceMerchantBaseInfo,
  InvoiceMerchantDevConfig, InvoiceMerchantTaxCodesResponse, InvoiceQueryResponse, InvoiceSellerInfo,
  InvoiceTaxCode, InvoiceUploadFileResponse, InvoiceUserTitleResponse, InvoiceUserTitleUrlResponse,
  MerchantBalanceResponse, NativeResponse, PapayAmount, PapayApplyRequest, PapayApplyResponse, PapayContract,
  PapayContractTerminateInfo, PapayDeductSchedule, PapayDeductScheduleDetail, PapayPreSignAppResponse,
  PapayPreSignMiniProgramResponse, PapayPreSignRedirectResponse, PapayPreSignRequest, PapayScheduleRequest,
  PapayScheduleResponse, PartnerPayer, PartnerQueryResponse, PartnerTransactionRequest,
  PayGiftActivityAdvancedSetting, PayGiftActivityAvailableDayTime, PayGiftActivityAvailablePeriods,
  PayGiftActivityAvailableTime, PayGiftActivityAward, PayGiftActivityAwardSendRule, PayGiftActivityBaseInfo,
  PayGiftActivityCreateResponse, PayGiftActivityDetailResponse, PayGiftActivityFullSendRule,
  PayGiftActivityGoodsItem, PayGiftActivityGoodsResponse, PayGiftActivityInvalidMerchant,
  PayGiftActivityItem, PayGiftActivityListResponse, PayGiftActivityMerchantAddResponse,
  PayGiftActivityMerchantDeleteResponse, PayGiftActivityMerchantItem, PayGiftActivityMerchantResponse,
  PayGiftActivityPaymentMethodInfo, PayGiftActivityPaymentMode, PayGiftActivityTerminateResponse,
  PrepayResponse, ScoreCollection, ScoreCollectionDetail, ScoreLocation, ScoreOrderCompleteRequest,
  ScoreOrderCreateRequest, ScoreOrderModifyRequest, ScoreOrderResponse, ScoreOrderSyncRequest,
  ScorePermissionQueryResponse, ScorePermissionRequest, ScorePermissionResponse, ScorePostDiscount,
  ScorePostPayment, ScoreRiskFund, ScoreTimeRange, TransferAuthCloseInfo,
  TransferPreTransferWithAuthResponse, TransferUserConfirmAuthCloseResponse,
  TransferUserConfirmAuthQueryResponse, TransferUserConfirmAuthResponse, WxAmount,
};
pub use sign::{
  AUTH_SCHEMA, AppPayParams, JsapiPayParams, NotifyResource, SignatureHeaders, app_pay_params,
  authorization_header, decrypt_notify_resource, jsapi_pay_params, verify_signature,
};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
