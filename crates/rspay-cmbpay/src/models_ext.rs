//! Extended wire models for CMB (招商银行) aggregated payment APIs.
//!
//! Covers service-window pay, Alipay native / APP / WAP, order QR code,
//! WeChat mini program order, UnionPay cloud pay, e-CNY, PAP query, OpenID
//! query, statement download URL and bill record (对账文件).

use serde::{Deserialize, Serialize};

use crate::models::PubResp;

/// Request body of `mchorders/servpay` (服务窗支付, 4.11).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServPayReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Sub merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subMerId")]
  pub sub_mer_id: Option<String>,
  /// Sub store id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subStoreId")]
  pub sub_store_id: Option<String>,
  /// Device info.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "deviceInfo")]
  pub device_info: Option<String>,
  /// Merchant order id.
  #[serde(rename = "orderId")]
  pub order_id: String,
  /// Cashier id.
  #[serde(rename = "userId")]
  pub user_id: String,
  /// Description.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Item discount.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "itemDiscount")]
  pub item_discount: Option<String>,
  /// Merchant reserved field.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "mchReserved")]
  pub mch_reserved: Option<String>,
  /// Timeout express.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "timeoutExpress")]
  pub timeout_express: Option<String>,
  /// Notification URL.
  #[serde(rename = "notifyUrl")]
  pub notify_url: String,
  /// Amount in cents.
  #[serde(rename = "txnAmt")]
  pub txn_amt: String,
  /// Currency code.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "currencyCode")]
  pub currency_code: Option<String>,
  /// Original order amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderOrigAmt")]
  pub order_orig_amt: Option<String>,
  /// Order coupon amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderCouponAmt")]
  pub order_coupon_amt: Option<String>,
  /// Disabled pay channels.
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "disablePayChannels"
  )]
  pub disable_pay_channels: Option<String>,
  /// Buyer login id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "buyerLogonId")]
  pub buyer_logon_id: Option<String>,
  /// Buyer id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "buyerId")]
  pub buyer_id: Option<String>,
  /// Encrypted identity (SM4).
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "encryptIdentity")]
  pub encrypt_identity: Option<String>,
  /// Policy number.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "policyNo")]
  pub policy_no: Option<String>,
  /// Region code.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub region: Option<String>,
  /// Payment number.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "paymentNo")]
  pub payment_no: Option<String>,
  /// Alipay extend params.
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "alipayExtendParams"
  )]
  pub alipay_extend_params: Option<String>,
  /// Encrypted terminal info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTerminalInfo"
  )]
  pub encrypt_terminal_info: Option<String>,
  /// Business params.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "businessParams")]
  pub business_params: Option<String>,
  /// Encrypted trade address info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTradeAddressInfo"
  )]
  pub encrypt_trade_address: Option<String>,
  /// Return URL.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "returnUrl")]
  pub return_url: Option<String>,
}

/// Business content of the service-window pay response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServPayBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// Error description.
  #[serde(default, rename = "errDescription")]
  pub err_description: String,
  /// Pay info used to invoke Alipay.
  #[serde(default, rename = "payInfo")]
  pub pay_info: String,
  /// CMB order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
}

/// Response of `mchorders/servpay`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServPayResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: ServPayBiz,
}

/// Request body of `mchorders/zfbqrcode` (支付宝 native 码支付, 4.12).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZfbNativeReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Sub merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subMerId")]
  pub sub_mer_id: Option<String>,
  /// Sub store id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subStoreId")]
  pub sub_store_id: Option<String>,
  /// Device info.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "deviceInfo")]
  pub device_info: Option<String>,
  /// Merchant order id.
  #[serde(rename = "orderId")]
  pub order_id: String,
  /// Cashier id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "userId")]
  pub user_id: Option<String>,
  /// Description.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Goods detail.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "goodsDetail")]
  pub goods_detail: Option<String>,
  /// Merchant reserved field.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "mchReserved")]
  pub mch_reserved: Option<String>,
  /// Timeout express.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "timeoutExpress")]
  pub timeout_express: Option<String>,
  /// QR code timeout express.
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "qrCodeTimeoutExpress"
  )]
  pub qr_code_timeout_express: Option<String>,
  /// Notification URL.
  #[serde(rename = "notifyUrl")]
  pub notify_url: String,
  /// Amount in cents.
  #[serde(rename = "txnAmt")]
  pub txn_amt: String,
  /// Original order amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderOrigAmt")]
  pub order_orig_amt: Option<String>,
  /// Order coupon amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderCouponAmt")]
  pub order_coupon_amt: Option<String>,
  /// Currency code.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "currencyCode")]
  pub currency_code: Option<String>,
  /// Disabled pay channels.
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "disablePayChannels"
  )]
  pub disable_pay_channels: Option<String>,
  /// Buyer login id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "buyerLogonId")]
  pub buyer_logon_id: Option<String>,
  /// Encrypted identity (SM4).
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "encryptIdentity")]
  pub encrypt_identity: Option<String>,
  /// Policy number.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "policyNo")]
  pub policy_no: Option<String>,
  /// Region code.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub region: Option<String>,
  /// Payment number.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "paymentNo")]
  pub payment_no: Option<String>,
  /// Alipay extend params.
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "alipayExtendParams"
  )]
  pub alipay_extend_params: Option<String>,
  /// Encrypted terminal info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTerminalInfo"
  )]
  pub encrypt_terminal_info: Option<String>,
  /// Business params.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "businessParams")]
  pub business_params: Option<String>,
  /// Encrypted trade address info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTradeAddressInfo"
  )]
  pub encrypt_trade_address: Option<String>,
}

/// Business content of the Alipay native QR pay response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZfbNativeBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// Response message.
  #[serde(default, rename = "respMsg")]
  pub resp_msg: String,
  /// Error description.
  #[serde(default, rename = "errDescription")]
  pub err_description: String,
  /// QR code string.
  #[serde(default, rename = "qrCode")]
  pub qr_code: String,
  /// CMB order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
}

/// Response of `mchorders/zfbqrcode`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZfbNativeResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: ZfbNativeBiz,
}

/// Request body of `mchorders/statementurl` (对账单下载地址获取, 4.13).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StatementUrlReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Bill date, `YYYYMMDD`.
  #[serde(rename = "billDate")]
  pub bill_date: String,
  /// Bill type (`zip` for packaged statements).
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "billType")]
  pub bill_type: Option<String>,
  /// URL type (`inner` for intranet download).
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "urlType")]
  pub url_type: Option<String>,
}

/// Business content of the statement download URL response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StatementUrlBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Statement file download URL.
  #[serde(default, rename = "fileDownloadUrl")]
  pub file_download_url: String,
}

/// Response of `mchorders/statementurl`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StatementUrlResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: StatementUrlBiz,
}

/// Request body of `mchorders/orderqrcodeapply` (订单二维码申请, 4.14).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderQrCodeApplyReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Sub merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subMerId")]
  pub sub_mer_id: Option<String>,
  /// Sub store id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subStoreId")]
  pub sub_store_id: Option<String>,
  /// Merchant order id.
  #[serde(rename = "orderId")]
  pub order_id: String,
  /// Cashier id.
  #[serde(rename = "userId")]
  pub user_id: String,
  /// Terminal id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "termId")]
  pub term_id: Option<String>,
  /// Payment validity in seconds (default 1200).
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "payValidTime")]
  pub pay_valid_time: Option<String>,
  /// Notification URL.
  #[serde(rename = "notifyUrl")]
  pub notify_url: String,
  /// Amount in cents.
  #[serde(rename = "txnAmt")]
  pub txn_amt: String,
  /// Currency code.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "currencyCode")]
  pub currency_code: Option<String>,
  /// Description.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Merchant reserved field.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "mchReserved")]
  pub mch_reserved: Option<String>,
  /// Encrypted terminal info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTerminalInfo"
  )]
  pub encrypt_terminal_info: Option<String>,
  /// Encrypted trade address info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTradeAddressInfo"
  )]
  pub encrypt_trade_address: Option<String>,
}

/// Business content of the order QR code apply response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderQrCodeApplyBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// QR code string.
  #[serde(default, rename = "qrCode")]
  pub qr_code: String,
}

/// Response of `mchorders/orderqrcodeapply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderQrCodeApplyResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: OrderQrCodeApplyBiz,
}

/// Request body of `mchorders/MiniAppOrderApply` (微信小程序下单, 4.15).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MiniAppOrderReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Sub merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subMerId")]
  pub sub_mer_id: Option<String>,
  /// Sub store id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subStoreId")]
  pub sub_store_id: Option<String>,
  /// Device info.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "deviceInfo")]
  pub device_info: Option<String>,
  /// Merchant order id.
  #[serde(rename = "orderId")]
  pub order_id: String,
  /// Trade type (`JSAPI` for mini program pay).
  #[serde(rename = "tradeType")]
  pub trade_type: String,
  /// Cashier id.
  #[serde(rename = "userId")]
  pub user_id: String,
  /// Description.
  #[serde(rename = "body")]
  pub body: String,
  /// Goods detail.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "goodsDetail")]
  pub goods_detail: Option<String>,
  /// Goods tag.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "goodsTag")]
  pub goods_tag: Option<String>,
  /// Attach.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub attach: Option<String>,
  /// Merchant reserved field.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "mchReserved")]
  pub mch_reserved: Option<String>,
  /// Payment validity in seconds.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "payValidTime")]
  pub pay_valid_time: Option<String>,
  /// Notification URL.
  #[serde(rename = "notifyUrl")]
  pub notify_url: String,
  /// Amount in cents.
  #[serde(rename = "txnAmt")]
  pub txn_amt: String,
  /// Original order amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderOrigAmt")]
  pub order_orig_amt: Option<String>,
  /// Order coupon amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderCouponAmt")]
  pub order_coupon_amt: Option<String>,
  /// Currency code.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "currencyCode")]
  pub currency_code: Option<String>,
  /// Payer client IP.
  #[serde(rename = "spbillCreateIp")]
  pub spbill_create_ip: String,
  /// Limit pay.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "limitPay")]
  pub limit_pay: Option<String>,
  /// Encrypted identity (SM4).
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "encryptIdentity")]
  pub encrypt_identity: Option<String>,
  /// Policy number.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "policyNo")]
  pub policy_no: Option<String>,
  /// Region code.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub region: Option<String>,
  /// Encrypted terminal info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTerminalInfo"
  )]
  pub encrypt_terminal_info: Option<String>,
  /// Limit payer.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "limitPayer")]
  pub limit_payer: Option<String>,
  /// Encrypted trade address info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTradeAddressInfo"
  )]
  pub encrypt_trade_address: Option<String>,
}

/// Business content of the WeChat mini program order response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MiniAppOrderBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// Trade type.
  #[serde(default, rename = "tradeType")]
  pub trade_type: String,
  /// Error description.
  #[serde(default, rename = "errDescription")]
  pub err_description: String,
  /// CMB order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
  /// Encrypted CMB order id.
  #[serde(default, rename = "encryptedCmbOrderId")]
  pub encrypted_cmb_order_id: String,
  /// Encrypted trade info.
  #[serde(default, rename = "encryptedTradeInfo")]
  pub encrypted_trade_info: String,
  /// CMB mini program original id.
  #[serde(default, rename = "cmbMiniAppId")]
  pub cmb_mini_app_id: String,
}

/// Response of `mchorders/MiniAppOrderApply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MiniAppOrderResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: MiniAppOrderBiz,
}

/// Request body of `mchorders/cloudpay` (银联云闪付, 4.16).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CloudPayReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Sub merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subMerId")]
  pub sub_mer_id: Option<String>,
  /// Sub store id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subStoreId")]
  pub sub_store_id: Option<String>,
  /// Merchant order id.
  #[serde(rename = "orderId")]
  pub order_id: String,
  /// Trade scene (`ONLINE`).
  #[serde(rename = "tradeScene")]
  pub trade_scene: String,
  /// Cashier id.
  #[serde(rename = "userId")]
  pub user_id: String,
  /// Description.
  #[serde(rename = "body")]
  pub body: String,
  /// Merchant reserved field.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "mchReserved")]
  pub mch_reserved: Option<String>,
  /// Notification URL.
  #[serde(rename = "notifyUrl")]
  pub notify_url: String,
  /// Amount in cents.
  #[serde(rename = "txnAmt")]
  pub txn_amt: String,
  /// Currency code.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "currencyCode")]
  pub currency_code: Option<String>,
  /// Front URL.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "frontUrl")]
  pub front_url: Option<String>,
  /// Pay timeout.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "payTimeout")]
  pub pay_timeout: Option<String>,
  /// Pay card type.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "payCardType")]
  pub pay_card_type: Option<String>,
  /// Encrypted trade address info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTradeAddressInfo"
  )]
  pub encrypt_trade_address: Option<String>,
}

/// Business content of the cloud pay response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CloudPayBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// Trade type.
  #[serde(default, rename = "tradeType")]
  pub trade_type: String,
  /// Error description.
  #[serde(default, rename = "errDescription")]
  pub err_description: String,
  /// CMB order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
  /// UnionPay acceptance order number (`tn`).
  #[serde(default)]
  pub tn: String,
}

/// Response of `mchorders/cloudpay`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CloudPayResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: CloudPayBiz,
}

/// Request body of the e-CNY unified order (数字人民币统一下单, 4.17 / 4.21).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcnyUnifiedOrderReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(rename = "orderId")]
  pub order_id: String,
  /// Cashier id.
  #[serde(rename = "userId")]
  pub user_id: String,
  /// Notification URL.
  #[serde(rename = "notifyUrl")]
  pub notify_url: String,
  /// Currency code.
  #[serde(rename = "currencyCode")]
  pub currency_code: String,
  /// Transaction type (`TT01` / `TT03` / `TT04` / `TT13`).
  #[serde(rename = "transactionType")]
  pub transaction_type: String,
  /// Amount in cents.
  #[serde(rename = "txnAmt")]
  pub txn_amt: String,
  /// Terminal number.
  #[serde(rename = "terminalNo")]
  pub terminal_no: String,
  /// Terminal IP.
  #[serde(rename = "terminalIp")]
  pub terminal_ip: String,
  /// Goods name.
  #[serde(rename = "goodsName")]
  pub goods_name: String,
  /// Order details.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderDetails")]
  pub order_details: Option<String>,
  /// Platform name.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "platformName")]
  pub platform_name: Option<String>,
  /// Trade place.
  #[serde(rename = "tradePlace")]
  pub trade_place: String,
  /// Order expiry, `yyyy-mm-ddTHH:MM:SS`.
  #[serde(rename = "orderTimeExpire")]
  pub order_time_expire: String,
  /// Merchant reserved field.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "mchReserved")]
  pub mch_reserved: Option<String>,
  /// Encrypted trade address info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTradeAddressInfo"
  )]
  pub encrypt_trade_address: Option<String>,
  /// Policy number.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "policyNo")]
  pub policy_no: Option<String>,
  /// Region code.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub region: Option<String>,
  /// Contract request (for 4.21).
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "contractReq")]
  pub contract_req: Option<String>,
}

/// e-CNY app invoke context.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcnyOrderContext {
  /// Payee operator financial code.
  #[serde(default, rename = "cdtrPtyId")]
  pub cdtr_pty_id: String,
  /// Merchant number.
  #[serde(default, rename = "mrchntNo")]
  pub mrchnt_no: String,
  /// Encrypted key.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "encryptKey")]
  pub encrypt_key: Option<String>,
  /// Encrypted info.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "encryptInfo")]
  pub encrypt_info: Option<String>,
  /// Encryption certificate serial number.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "ncrptnSN")]
  pub ncrptn_sn: Option<String>,
}

/// Business content of the e-CNY unified order response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcnyUnifiedOrderBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// Error description.
  #[serde(default, rename = "errDescription")]
  pub err_description: String,
  /// CMB order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
  /// QR code (TT01).
  #[serde(default, rename = "qrCode")]
  pub qr_code: String,
  /// Invoke URL (TT03 / TT04 / TT13).
  #[serde(default, rename = "invokeUrl")]
  pub invoke_url: String,
  /// App invoke context.
  #[serde(default)]
  pub context: Option<EcnyOrderContext>,
  /// Contract response.
  #[serde(default, rename = "contractResp")]
  pub contract_resp: String,
}

/// Response of the e-CNY unified order.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcnyUnifiedOrderResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: EcnyUnifiedOrderBiz,
}

/// Request body of the e-CNY unified payment (数字人民币统一支付, 4.18).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcnyUnifiedPaymentReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(rename = "orderId")]
  pub order_id: String,
  /// Cashier id.
  #[serde(rename = "userId")]
  pub user_id: String,
  /// Notification URL.
  #[serde(rename = "notifyUrl")]
  pub notify_url: String,
  /// Currency code.
  #[serde(rename = "currencyCode")]
  pub currency_code: String,
  /// Transaction type (currently only `TT01`).
  #[serde(rename = "transactionType")]
  pub transaction_type: String,
  /// Amount in cents.
  #[serde(rename = "txnAmt")]
  pub txn_amt: String,
  /// Terminal number.
  #[serde(rename = "terminalNo")]
  pub terminal_no: String,
  /// Terminal IP.
  #[serde(rename = "terminalIp")]
  pub terminal_ip: String,
  /// Goods name.
  #[serde(rename = "goodsName")]
  pub goods_name: String,
  /// Order details.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderDetails")]
  pub order_details: Option<String>,
  /// Platform name.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "platformName")]
  pub platform_name: Option<String>,
  /// Trade place.
  #[serde(rename = "tradePlace")]
  pub trade_place: String,
  /// Order expiry.
  #[serde(rename = "orderTimeExpire")]
  pub order_time_expire: String,
  /// Payment auth code.
  #[serde(rename = "authCode")]
  pub auth_code: String,
  /// Merchant reserved field.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "mchReserved")]
  pub mch_reserved: Option<String>,
  /// Encrypted trade address info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTradeAddressInfo"
  )]
  pub encrypt_trade_address: Option<String>,
}

/// Business content of the e-CNY unified payment response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcnyUnifiedPaymentBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// Error description.
  #[serde(default, rename = "errDescription")]
  pub err_description: String,
  /// Trade state (`P` processing / `F` failed).
  #[serde(default, rename = "tradeState")]
  pub trade_state: String,
  /// CMB order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
}

/// Response of the e-CNY unified payment.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcnyUnifiedPaymentResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: EcnyUnifiedPaymentBiz,
}

/// Request body of the e-CNY sub-wallet payment (数字人民币子钱包支付, 4.19 / 4.20).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcnySubwalletPayReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(rename = "orderId")]
  pub order_id: String,
  /// Cashier id.
  #[serde(rename = "userId")]
  pub user_id: String,
  /// Currency code.
  #[serde(rename = "currencyCode")]
  pub currency_code: String,
  /// Amount in cents.
  #[serde(rename = "txnAmt")]
  pub txn_amt: String,
  /// Payer operator id.
  #[serde(rename = "debtorAgentId")]
  pub debtor_agent_id: String,
  /// Auth code (`AC00` / `AC01` / `AC02` / `AC03`).
  #[serde(rename = "authenticCode")]
  pub authentic_code: String,
  /// Auth info (contract number when `AC00`).
  #[serde(rename = "authenticInfo")]
  pub authentic_info: String,
  /// Order expiry.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderTimeExpire")]
  pub order_time_expire: Option<String>,
  /// Goods name.
  #[serde(rename = "goodsName")]
  pub goods_name: String,
  /// Scene id.
  #[serde(rename = "sceneId")]
  pub scene_id: String,
  /// Merchant reserved field.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "mchReserved")]
  pub mch_reserved: Option<String>,
  /// Encrypted trade address info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTradeAddressInfo"
  )]
  pub encrypt_trade_address: Option<String>,
  /// Contract request (for 4.20).
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "contractReq")]
  pub contract_req: Option<String>,
}

/// Business content of the e-CNY sub-wallet payment response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcnySubwalletPayBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// Error description.
  #[serde(default, rename = "errDescription")]
  pub err_description: String,
  /// CMB order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
  /// Transaction amount.
  #[serde(default, rename = "txnAmt")]
  pub txn_amt: String,
  /// Discount amount.
  #[serde(default, rename = "dscAmt")]
  pub dsc_amt: String,
  /// Trade state (`F` failed / `S` success / `P` accepted).
  #[serde(default, rename = "tradeState")]
  pub trade_state: String,
  /// Third order id.
  #[serde(default, rename = "thirdOrderId")]
  pub third_order_id: String,
  /// Remark.
  #[serde(default)]
  pub remark: String,
  /// Payer operator id.
  #[serde(default, rename = "debtorAgentId")]
  pub debtor_agent_id: String,
  /// Payer operator name.
  #[serde(default, rename = "debtorAgentName")]
  pub debtor_agent_name: String,
  /// Contract response.
  #[serde(default, rename = "contractResp")]
  pub contract_resp: String,
  /// e-CNY promotion detail.
  #[serde(default, rename = "ecnyPromotionDetail")]
  pub ecny_promotion_detail: String,
}

/// Response of the e-CNY sub-wallet payment.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcnySubwalletPayResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: EcnySubwalletPayBiz,
}

/// Request body of `mchorders/zfbapp` (支付宝 APP 支付, 4.24).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZfbAppReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Sub merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subMerId")]
  pub sub_mer_id: Option<String>,
  /// Sub store id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subStoreId")]
  pub sub_store_id: Option<String>,
  /// Merchant order id.
  #[serde(rename = "orderId")]
  pub order_id: String,
  /// Cashier id.
  #[serde(rename = "userId")]
  pub user_id: String,
  /// Amount in cents.
  #[serde(rename = "txnAmt")]
  pub txn_amt: String,
  /// Currency code.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "currencyCode")]
  pub currency_code: Option<String>,
  /// Notification URL.
  #[serde(rename = "notifyUrl")]
  pub notify_url: String,
  /// Product code (e.g. `QUICK_MSECURITY_PAY`).
  #[serde(rename = "productCode")]
  pub product_code: String,
  /// Expire time.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "timeExpire")]
  pub time_expire: Option<String>,
  /// Timeout express.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "timeoutExpress")]
  pub timeout_express: Option<String>,
  /// Goods type.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "goodsType")]
  pub goods_type: Option<String>,
  /// Promotion params.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "promoParams")]
  pub promo_params: Option<String>,
  /// Seller id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "sellerId")]
  pub seller_id: Option<String>,
  /// Subject.
  #[serde(rename = "subject")]
  pub subject: String,
  /// Body.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Item discount.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "itemDiscount")]
  pub item_discount: Option<String>,
  /// Disabled pay channels.
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "disablePayChannels"
  )]
  pub disable_pay_channels: Option<String>,
  /// Alipay extend params.
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "alipayExtendParams"
  )]
  pub alipay_extend_params: Option<String>,
  /// Business params.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "businessParams")]
  pub business_params: Option<String>,
  /// Encrypted identity (SM4).
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "encryptIdentity")]
  pub encrypt_identity: Option<String>,
  /// Merchant reserved field.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "mchReserved")]
  pub mch_reserved: Option<String>,
  /// Policy number.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "policyNo")]
  pub policy_no: Option<String>,
  /// Region code.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub region: Option<String>,
  /// Original order amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderOrigAmt")]
  pub order_orig_amt: Option<String>,
  /// Order coupon amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderCouponAmt")]
  pub order_coupon_amt: Option<String>,
  /// Payment number.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "paymentNo")]
  pub payment_no: Option<String>,
  /// Encrypted terminal info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTerminalInfo"
  )]
  pub encrypt_terminal_info: Option<String>,
  /// Encrypted trade address info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTradeAddressInfo"
  )]
  pub encrypt_trade_address: Option<String>,
  /// Return URL.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "returnUrl")]
  pub return_url: Option<String>,
}

/// Business content of the Alipay APP pay response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZfbAppBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// Error description.
  #[serde(default, rename = "errDescription")]
  pub err_description: String,
  /// CMB order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
  /// APP pay request parameter string.
  #[serde(default, rename = "orderStr")]
  pub order_str: String,
}

/// Response of `mchorders/zfbapp`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZfbAppResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: ZfbAppBiz,
}

/// Request body of `mchorders/zfbwap` (支付宝手机网站支付, 4.25).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZfbWapReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Sub merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subMerId")]
  pub sub_mer_id: Option<String>,
  /// Sub store id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subStoreId")]
  pub sub_store_id: Option<String>,
  /// Merchant order id.
  #[serde(rename = "orderId")]
  pub order_id: String,
  /// Cashier id.
  #[serde(rename = "userId")]
  pub user_id: String,
  /// Amount in cents.
  #[serde(rename = "txnAmt")]
  pub txn_amt: String,
  /// Currency code.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "currencyCode")]
  pub currency_code: Option<String>,
  /// Notification URL.
  #[serde(rename = "notifyUrl")]
  pub notify_url: String,
  /// Product code (currently `QUICK_WAP_WAY`).
  #[serde(rename = "productCode")]
  pub product_code: String,
  /// Expire time.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "timeExpire")]
  pub time_expire: Option<String>,
  /// Timeout express.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "timeoutExpress")]
  pub timeout_express: Option<String>,
  /// Goods type.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "goodsType")]
  pub goods_type: Option<String>,
  /// Promotion params.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "promoParams")]
  pub promo_params: Option<String>,
  /// Auth token.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "authToken")]
  pub auth_token: Option<String>,
  /// Quit URL.
  #[serde(rename = "quitUrl")]
  pub quit_url: String,
  /// Seller id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "sellerId")]
  pub seller_id: Option<String>,
  /// Subject.
  #[serde(rename = "subject")]
  pub subject: String,
  /// Body.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Item discount.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "itemDiscount")]
  pub item_discount: Option<String>,
  /// Disabled pay channels.
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "disablePayChannels"
  )]
  pub disable_pay_channels: Option<String>,
  /// Alipay extend params.
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "alipayExtendParams"
  )]
  pub alipay_extend_params: Option<String>,
  /// Business params.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "businessParams")]
  pub business_params: Option<String>,
  /// Encrypted identity (SM4).
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "encryptIdentity")]
  pub encrypt_identity: Option<String>,
  /// Merchant reserved field.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "mchReserved")]
  pub mch_reserved: Option<String>,
  /// Policy number.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "policyNo")]
  pub policy_no: Option<String>,
  /// Region code.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub region: Option<String>,
  /// Original order amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderOrigAmt")]
  pub order_orig_amt: Option<String>,
  /// Order coupon amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderCouponAmt")]
  pub order_coupon_amt: Option<String>,
  /// Payment number.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "paymentNo")]
  pub payment_no: Option<String>,
  /// Encrypted terminal info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTerminalInfo"
  )]
  pub encrypt_terminal_info: Option<String>,
  /// Encrypted trade address info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTradeAddressInfo"
  )]
  pub encrypt_trade_address: Option<String>,
  /// Return URL.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "returnUrl")]
  pub return_url: Option<String>,
}

/// Business content of the Alipay WAP pay response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZfbWapBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// Error description.
  #[serde(default, rename = "errDescription")]
  pub err_description: String,
  /// CMB order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
  /// WAP pay form HTML.
  #[serde(default, rename = "formData")]
  pub form_data: String,
}

/// Response of `mchorders/zfbwap`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZfbWapResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: ZfbWapBiz,
}

/// Request body of `mchorders/paporderquery` (微信委托代扣查询, 4.23).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapQueryReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderId")]
  pub order_id: Option<String>,
  /// CMB order id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "cmbOrderId")]
  pub cmb_order_id: Option<String>,
  /// Cashier id.
  #[serde(rename = "userId")]
  pub user_id: String,
}

/// Business content of the PAP query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapQueryBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// CMB order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
  /// Error description.
  #[serde(default, rename = "errDescription")]
  pub err_description: String,
  /// Transaction amount.
  #[serde(default, rename = "txnAmt")]
  pub txn_amt: String,
  /// Discount amount.
  #[serde(default, rename = "dscAmt")]
  pub dsc_amt: String,
  /// Currency code.
  #[serde(default, rename = "currencyCode")]
  pub currency_code: String,
  /// Open id.
  #[serde(default, rename = "openId")]
  pub open_id: String,
  /// Pay bank.
  #[serde(default, rename = "payBank")]
  pub pay_bank: String,
  /// Third order id.
  #[serde(default, rename = "thirdOrderId")]
  pub third_order_id: String,
  /// Trade state (`P` unknown / `F` failed / `S` success).
  #[serde(default, rename = "tradeState")]
  pub trade_state: String,
  /// Promotion detail.
  #[serde(default, rename = "promotionDetail")]
  pub promotion_detail: String,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
  /// End date.
  #[serde(default, rename = "endDate")]
  pub end_date: String,
  /// End time.
  #[serde(default, rename = "endTime")]
  pub end_time: String,
  /// Accept time.
  #[serde(default, rename = "acceptTime")]
  pub accept_time: String,
  /// Business data.
  #[serde(default, rename = "busiData")]
  pub busi_data: String,
  /// Error type.
  #[serde(default, rename = "errorType")]
  pub error_type: String,
  /// Debt state.
  #[serde(default, rename = "debtState")]
  pub debt_state: String,
  /// Repayment transaction action id.
  #[serde(default, rename = "repaymentTransActionId")]
  pub repayment_trans_action_id: String,
  /// Merchant reserved field.
  #[serde(default, rename = "mchReserved")]
  pub mch_reserved: String,
}

/// Response of `mchorders/paporderquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PapQueryResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: PapQueryBiz,
}

/// Request body of `mchorders/openidqrybyac` (微信授权码查询 openid, 4.37).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenIdQryReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Sub app id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subAppId")]
  pub sub_app_id: Option<String>,
  /// Auth code.
  #[serde(rename = "authCode")]
  pub auth_code: String,
}

/// Business content of the OpenID query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenIdQryBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Sub app id.
  #[serde(default, rename = "subAppId")]
  pub sub_app_id: String,
  /// Error description.
  #[serde(default, rename = "errDescription")]
  pub err_description: String,
  /// Open id.
  #[serde(default, rename = "openId")]
  pub open_id: String,
  /// Sub open id.
  #[serde(default, rename = "subOpenId")]
  pub sub_open_id: String,
}

/// Response of `mchorders/openidqrybyac`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenIdQryResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: OpenIdQryBiz,
}

/// Request body of `mchorders/cancel` (付款码支付撤销, 4.9).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CancelReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderId")]
  pub order_id: Option<String>,
  /// CMB order id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "cmbOrderId")]
  pub cmb_order_id: Option<String>,
  /// Cashier id.
  #[serde(rename = "userId")]
  pub user_id: String,
}

/// Business content of the cancel response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CancelBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// CMB order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
}

/// Response of `mchorders/cancel`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CancelResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: CancelBiz,
}

/// Request body of the bill record endpoint (对账文件下载, `/adapter`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BillRecordReq {
  /// Merchant number.
  #[serde(rename = "merchantNo")]
  pub merchant_no: String,
  /// Bill date, `YYYY-MM-DD`.
  #[serde(rename = "billDate")]
  pub bill_date: String,
  /// Bill type, e.g. `JH_JZ`.
  #[serde(rename = "billType")]
  pub bill_type: String,
}

/// Data payload of the bill record response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BillRecordData {
  /// Merchant number.
  #[serde(default, rename = "merchantNo")]
  pub merchant_no: String,
  /// Bill type.
  #[serde(default, rename = "billType")]
  pub bill_type: String,
  /// Download URL.
  #[serde(default, rename = "downloadUrl")]
  pub download_url: String,
  /// Settlement status: `S` all, `F` none, `T` partial.
  #[serde(default, rename = "settleStatus")]
  pub settle_status: String,
  /// Bill date.
  #[serde(default, rename = "billDate")]
  pub bill_date: String,
}

impl BillRecordData {
  /// Human-readable description of the settlement status.
  pub fn settle_status_desc(&self) -> &'static str {
    match self.settle_status.as_str() {
      crate::endpoints::SETTLE_STATUS_ALL => "全部清分",
      crate::endpoints::SETTLE_STATUS_NONE => "未清分",
      crate::endpoints::SETTLE_STATUS_PARTIAL => "部分清分",
      _ => "未知状态",
    }
  }
}

/// Response of the bill record endpoint.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BillRecordResp {
  /// Response code (`SUC000000` when ready).
  #[serde(default)]
  pub code: String,
  /// Response data.
  #[serde(default)]
  pub data: Option<BillRecordData>,
  /// Response message.
  #[serde(default)]
  pub message: String,
  /// Timestamp.
  #[serde(default)]
  pub timestamp: String,
}

impl BillRecordResp {
  /// Returns true when the bill file has been generated (`SUC000000`).
  pub fn is_bill_ready(&self) -> bool {
    self.code == crate::endpoints::BILL_RECORD_CODE_SUCCESS
  }

  /// Returns true when the bill has not been generated yet.
  pub fn is_bill_not_generated(&self) -> bool {
    matches!(
      self.code.as_str(),
      crate::endpoints::BILL_RECORD_CODE_NOT_GENERATED_1 | crate::endpoints::BILL_RECORD_CODE_NOT_GENERATED_2
    )
  }

  /// Returns true when there is no bill for the day.
  pub fn is_no_bill(&self) -> bool {
    matches!(
      self.code.as_str(),
      crate::endpoints::BILL_RECORD_CODE_NO_BILL_1 | crate::endpoints::BILL_RECORD_CODE_NO_BILL_2
    )
  }

  /// Returns true when the bill file is empty.
  pub fn is_bill_empty(&self) -> bool {
    self.code == crate::endpoints::BILL_RECORD_CODE_BILL_EMPTY
  }
}
