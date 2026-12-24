//! Wire models for CMB (招商银行) aggregated payment APIs.

use serde::{Deserialize, Serialize};

/// Common response fields (`PubResp`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PubResp {
  /// Communication-layer return code (`SUCCESS` / `FAIL`).
  #[serde(default, rename = "returnCode")]
  pub return_code: String,
  /// Business-layer response code (`SUCCESS` / `FAIL`).
  #[serde(default, rename = "respCode")]
  pub resp_code: String,
  /// Error code.
  #[serde(default, rename = "errCode")]
  pub err_code: String,
  /// Response message.
  #[serde(default, rename = "respMsg")]
  pub resp_msg: String,
  /// Error description.
  #[serde(default, rename = "errDescription")]
  pub err_description: String,
  /// Version.
  #[serde(default)]
  pub version: String,
  /// Encoding.
  #[serde(default)]
  pub encoding: String,
  /// Signature.
  #[serde(default)]
  pub sign: String,
  /// Sign method.
  #[serde(default, rename = "signMethod")]
  pub sign_method: String,
}

impl PubResp {
  /// Returns true when both communication and business layers succeeded.
  pub fn is_success(&self) -> bool {
    (self.return_code.is_empty() || self.return_code.eq_ignore_ascii_case("SUCCESS"))
      && (self.resp_code.is_empty() || self.resp_code.eq_ignore_ascii_case("SUCCESS"))
  }
}

/// Request body of `mchorders/qrcodeapply` (收款码申请).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QrCodeApplyReq {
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
  /// Payment validity in seconds.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "payValidTime")]
  pub pay_valid_time: Option<String>,
  /// Notification URL.
  #[serde(rename = "notifyUrl")]
  pub notify_url: String,
  /// Amount in cents (string).
  #[serde(rename = "txnAmt")]
  pub txn_amt: String,
  /// Currency code (default 156).
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "currencyCode")]
  pub currency_code: Option<String>,
  /// Description.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Merchant reserved field.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "mchReserved")]
  pub mch_reserved: Option<String>,
  /// Encrypted identity (SM4).
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "encryptIdentity")]
  pub encrypt_identity: Option<String>,
  /// Encrypted terminal info (SM4).
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTerminalInfo"
  )]
  pub encrypt_terminal_info: Option<String>,
}

/// Business content of the QR code apply response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QrCodeApplyBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// QR code content.
  #[serde(default, rename = "qrCode")]
  pub qr_code: String,
  /// CMB order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
}

/// Response of `mchorders/qrcodeapply`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QrCodeApplyResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: QrCodeApplyBiz,
}

/// Request body of `mchorders/orderquery` (支付结果查询).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderQueryReq {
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

/// Business content of the order query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderQueryBiz {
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
  /// Transaction amount in cents.
  #[serde(default, rename = "txnAmt")]
  pub txn_amt: String,
  /// Currency code.
  #[serde(default, rename = "currencyCode")]
  pub currency_code: String,
  /// Payment type.
  #[serde(default, rename = "payType")]
  pub pay_type: String,
  /// Open id.
  #[serde(default, rename = "openId")]
  pub open_id: String,
  /// Trade state: `C` closed, `D` cancelled, `P` processing, `F` failed, `S` success, `R` refunding.
  #[serde(default, rename = "tradeState")]
  pub trade_state: String,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
  /// End date.
  #[serde(default, rename = "endDate")]
  pub end_date: String,
  /// End time.
  #[serde(default, rename = "endTime")]
  pub end_time: String,
  /// Third order id.
  #[serde(default, rename = "thirdOrderId")]
  pub third_order_id: String,
  /// Buyer login id.
  #[serde(default, rename = "buyerLogonId")]
  pub buyer_logon_id: String,
}

/// Response of `mchorders/orderquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderQueryResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: OrderQueryBiz,
}

/// Request body of `mchorders/refund` (退款申请).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Merchant refund order id.
  #[serde(rename = "orderId")]
  pub order_id: String,
  /// CMB original order id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "cmbOrderId")]
  pub cmb_order_id: Option<String>,
  /// Original merchant order id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "origOrderId")]
  pub orig_order_id: Option<String>,
  /// Cashier id.
  #[serde(rename = "userId")]
  pub user_id: String,
  /// Refund amount in cents.
  #[serde(rename = "refundAmt")]
  pub refund_amt: String,
  /// Original transaction amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "txnAmt")]
  pub txn_amt: Option<String>,
  /// Refund notification URL.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "notifyUrl")]
  pub notify_url: Option<String>,
  /// Refund reason.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "refundReason")]
  pub refund_reason: Option<String>,
  /// Merchant reserved field.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "mchReserved")]
  pub mch_reserved: Option<String>,
}

/// Business content of the refund response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant refund order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// CMB refund order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
  /// Original CMB order id.
  #[serde(default, rename = "oriCmbOrderId")]
  pub ori_cmb_order_id: String,
  /// Refund amount.
  #[serde(default, rename = "refundAmt")]
  pub refund_amt: String,
  /// Refund time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
  /// Refund state.
  #[serde(default, rename = "refundState")]
  pub refund_state: String,
}

/// Response of `mchorders/refund`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: RefundBiz,
}

/// Request body of `mchorders/refundquery` (退款结果查询).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundQueryReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Merchant refund order id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "orderId")]
  pub order_id: Option<String>,
  /// CMB refund order id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "cmbOrderId")]
  pub cmb_order_id: Option<String>,
  /// Cashier id.
  #[serde(rename = "userId")]
  pub user_id: String,
}

/// Business content of the refund query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundQueryBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant refund order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// CMB refund order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
  /// Third order id.
  #[serde(default, rename = "thirdOrderId")]
  pub third_order_id: String,
  /// Refund amount.
  #[serde(default, rename = "refundAmt")]
  pub refund_amt: String,
  /// Refund discount amount.
  #[serde(default, rename = "refundDscAmt")]
  pub refund_dsc_amt: String,
  /// Currency code.
  #[serde(default, rename = "currencyCode")]
  pub currency_code: String,
  /// Trade state.
  #[serde(default, rename = "tradeState")]
  pub trade_state: String,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
  /// End date.
  #[serde(default, rename = "endDate")]
  pub end_date: String,
  /// End time.
  #[serde(default, rename = "endTime")]
  pub end_time: String,
}

/// Response of `mchorders/refundquery`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundQueryResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: RefundQueryBiz,
}

/// Request body of `mchorders/close` (关闭订单).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CloseReq {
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

/// Response of `mchorders/close`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CloseResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: QrCodeApplyBiz,
}

/// Request body of `mchorders/pay` (付款码收款).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayReq {
  /// Merchant id.
  #[serde(rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(rename = "orderId")]
  pub order_id: String,
  /// Cashier id.
  #[serde(rename = "userId")]
  pub user_id: String,
  /// Auth code (barcode / QR).
  #[serde(rename = "authCode")]
  pub auth_code: String,
  /// Notification URL.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "notifyUrl")]
  pub notify_url: Option<String>,
  /// Amount in cents.
  #[serde(rename = "txnAmt")]
  pub txn_amt: String,
  /// Currency code.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "currencyCode")]
  pub currency_code: Option<String>,
  /// Description.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Encrypted terminal info.
  #[serde(
    default,
    skip_serializing_if = "Option::is_none",
    rename = "encryptTerminalInfo"
  )]
  pub encrypt_terminal_info: Option<String>,
}

/// Business content of the barcode pay response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayBiz {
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
  /// Amount.
  #[serde(default, rename = "txnAmt")]
  pub txn_amt: String,
  /// Payment type.
  #[serde(default, rename = "payType")]
  pub pay_type: String,
  /// Trade state.
  #[serde(default, rename = "tradeState")]
  pub trade_state: String,
  /// Open id.
  #[serde(default, rename = "openId")]
  pub open_id: String,
  /// Third order id.
  #[serde(default, rename = "thirdOrderId")]
  pub third_order_id: String,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
}

/// Response of `mchorders/pay`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: PayBiz,
}

/// Request body of `mchorders/onlinepay` (微信统一下单).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OnlinePayReq {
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
  /// Amount in cents.
  #[serde(rename = "txnAmt")]
  pub txn_amt: String,
  /// Trade type (`JSAPI`).
  #[serde(rename = "tradeType")]
  pub trade_type: String,
  /// Sub app id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subAppId")]
  pub sub_app_id: Option<String>,
  /// Sub open id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subOpenId")]
  pub sub_open_id: Option<String>,
  /// Description.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Payer client IP.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "spbillCreateIp")]
  pub spbill_create_ip: Option<String>,
}

/// Pay data inside the online pay response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OnlinePayData {
  /// App id.
  #[serde(default, rename = "appId")]
  pub app_id: String,
  /// Timestamp.
  #[serde(default, rename = "timeStamp")]
  pub time_stamp: String,
  /// Nonce string.
  #[serde(default, rename = "nonceStr")]
  pub nonce_str: String,
  /// Package.
  #[serde(default)]
  pub package: String,
  /// Sign type.
  #[serde(default, rename = "signType")]
  pub sign_type: String,
  /// Pay sign.
  #[serde(default, rename = "paySign")]
  pub pay_sign: String,
}

/// Business content of the online pay response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OnlinePayBiz {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// CMB order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
  /// Prepay id.
  #[serde(default, rename = "prepayId")]
  pub prepay_id: String,
  /// Pay data for the client SDK.
  #[serde(default, rename = "payData")]
  pub pay_data: Option<OnlinePayData>,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
}

/// Response of `mchorders/onlinepay`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OnlinePayResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: OnlinePayBiz,
}

/// Asynchronous notification payload (payment or refund).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyData {
  /// Merchant id.
  #[serde(default, rename = "merId")]
  pub mer_id: String,
  /// Merchant order id.
  #[serde(default, rename = "orderId")]
  pub order_id: String,
  /// CMB order id.
  #[serde(default, rename = "cmbOrderId")]
  pub cmb_order_id: String,
  /// Cashier id.
  #[serde(default, rename = "userId")]
  pub user_id: String,
  /// Currency code.
  #[serde(default, rename = "currencyCode")]
  pub currency_code: String,
  /// Payment type.
  #[serde(default, rename = "payType")]
  pub pay_type: String,
  /// Transaction time.
  #[serde(default, rename = "txnTime")]
  pub txn_time: String,
  /// End date.
  #[serde(default, rename = "endDate")]
  pub end_date: String,
  /// End time.
  #[serde(default, rename = "endTime")]
  pub end_time: String,
  /// Merchant reserved field.
  #[serde(default, rename = "mchReserved")]
  pub mch_reserved: String,
  /// Transaction amount in cents.
  #[serde(default, rename = "txnAmt")]
  pub txn_amt: String,
  /// Trade state.
  #[serde(default, rename = "tradeState")]
  pub trade_state: String,
  /// Refund amount in cents.
  #[serde(default, rename = "refundAmt")]
  pub refund_amt: String,
  /// Refund state.
  #[serde(default, rename = "refundState")]
  pub refund_state: String,
  /// Raw fields (url-decoded).
  #[serde(skip)]
  pub raw: std::collections::BTreeMap<String, String>,
}

impl NotifyData {
  /// Returns true when this notification reports a successful payment.
  pub fn is_pay_success(&self) -> bool {
    self.trade_state.eq_ignore_ascii_case("S")
  }
}
