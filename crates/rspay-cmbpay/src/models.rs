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

  /// Returns true when the communication layer failed (`returnCode=FAIL`).
  ///
  /// A communication failure means the request was rejected before business
  /// processing (malformed envelope, bad signature, ...).
  pub fn is_comm_fail(&self) -> bool {
    self
      .return_code
      .eq_ignore_ascii_case(crate::endpoints::RESULT_FAIL)
  }

  /// Returns true when the platform reported its internal error
  /// (`errCode=SYSTERM_ERROR`).
  ///
  /// The transaction result is unknown in that case; confirm it by querying
  /// the order instead of treating the payment as failed.
  pub fn is_system_error(&self) -> bool {
    self.err_code == crate::endpoints::ERR_SYSTEM_ERROR
  }
}

/// Trade state: order closed.
pub const TRADE_STATE_CLOSED: &str = "C";
/// Trade state: transaction cancelled.
pub const TRADE_STATE_CANCELED: &str = "D";
/// Trade state: transaction in progress.
pub const TRADE_STATE_PROCESS: &str = "P";
/// Trade state: transaction failed.
pub const TRADE_STATE_FAIL: &str = "F";
/// Trade state: transaction succeeded.
pub const TRADE_STATE_SUCCESS: &str = "S";
/// Trade state: refund in progress.
pub const TRADE_STATE_REFUNDING: &str = "R";

/// Pay type: Alipay.
pub const PAY_TYPE_ALIPAY: &str = "ZF";
/// Pay type: WeChat.
pub const PAY_TYPE_WEIXIN: &str = "WX";
/// Pay type: UnionPay.
pub const PAY_TYPE_UNION: &str = "YL";
/// Pay type: e-CNY.
pub const PAY_TYPE_ECNY: &str = "EC";

/// e-CNY transaction type: scan pay.
pub const ECNY_TXN_SCAN_PAY: &str = "TT01";
/// e-CNY transaction type: APP invoke.
pub const ECNY_TXN_APP_PAY: &str = "TT03";
/// e-CNY transaction type: H5 invoke.
pub const ECNY_TXN_H5_PAY: &str = "TT04";
/// e-CNY transaction type: mini program invoke.
pub const ECNY_TXN_MINI_PAY: &str = "TT13";

/// e-CNY sub-wallet auth: protocol.
pub const ECNY_AUTH_PROTOCOL: &str = "AC00";
/// e-CNY sub-wallet auth: online.
pub const ECNY_AUTH_ONLINE: &str = "AC01";
/// e-CNY sub-wallet auth: dynamic password.
pub const ECNY_AUTH_DYNAMIC: &str = "AC02";
/// e-CNY sub-wallet auth: SMS.
pub const ECNY_AUTH_SMS: &str = "AC03";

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
  /// Business params.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "businessParams")]
  pub business_params: Option<String>,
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
  /// External merchant order id (pay-after-use).
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "outOrderId")]
  pub out_order_id: Option<String>,
  /// Query options (Alipay).
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "queryOptions")]
  pub query_options: Option<String>,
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
  /// External merchant order id.
  #[serde(default, rename = "outOrderId")]
  pub out_order_id: String,
  /// Discount amount in cents.
  #[serde(default, rename = "dscAmt")]
  pub dsc_amt: String,
  /// UnionPay discount info.
  #[serde(default, rename = "couponInfo")]
  pub coupon_info: String,
  /// WeChat / Alipay coupon info.
  #[serde(default, rename = "promotionDetail")]
  pub promotion_detail: String,
  /// UnionPay payer additional data.
  #[serde(default, rename = "issAddnData")]
  pub iss_addn_data: String,
  /// Original order amount in cents.
  #[serde(default, rename = "orderOrigAmt")]
  pub order_orig_amt: String,
  /// Order discount amount in cents.
  #[serde(default, rename = "orderCouponAmt")]
  pub order_coupon_amt: String,
  /// Alipay goods discount detail.
  #[serde(default, rename = "discountGoodsDetail")]
  pub discount_goods_detail: String,
  /// Original open id.
  #[serde(default, rename = "oriOpenId")]
  pub ori_open_id: String,
  /// Pay bank.
  #[serde(default, rename = "payBank")]
  pub pay_bank: String,
  /// Merchant reserved field.
  #[serde(default, rename = "mchReserved")]
  pub mch_reserved: String,
  /// Contract response.
  #[serde(default, rename = "contractResp")]
  pub contract_resp: String,
  /// Payer operator code.
  #[serde(default, rename = "debtorAgentId")]
  pub debtor_agent_id: String,
  /// Payer operator name.
  #[serde(default, rename = "debtorAgentName")]
  pub debtor_agent_name: String,
  /// e-CNY promotion detail.
  #[serde(default, rename = "ecnyPromotionDetail")]
  pub ecny_promotion_detail: String,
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
  /// Sub merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subMerId")]
  pub sub_mer_id: Option<String>,
  /// Sub store id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subStoreId")]
  pub sub_store_id: Option<String>,
  /// Original external order id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "origOutOrderId")]
  pub orig_out_order_id: Option<String>,
  /// Original CMB platform order id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "origCmbOrderId")]
  pub orig_cmb_order_id: Option<String>,
  /// Original refund amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "refundOrigAmt")]
  pub refund_orig_amt: Option<String>,
  /// Refund discount amount in cents.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "refundCouponAmt")]
  pub refund_coupon_amt: Option<String>,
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

/// Business content of the close order response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CloseBiz {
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

/// Response of `mchorders/close`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CloseResp {
  /// Common fields.
  #[serde(flatten)]
  pub common: PubResp,
  /// Business content.
  #[serde(default, rename = "biz_content")]
  pub biz_content: CloseBiz,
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
  /// Sub merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subMerId")]
  pub sub_mer_id: Option<String>,
  /// Sub store id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subStoreId")]
  pub sub_store_id: Option<String>,
  /// Terminal id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "termId")]
  pub term_id: Option<String>,
  /// Merchant reserved field.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "mchReserved")]
  pub mch_reserved: Option<String>,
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
  /// Sub merchant id.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "subMerId")]
  pub sub_mer_id: Option<String>,
  /// Payment validity in seconds.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "payValidTime")]
  pub pay_valid_time: Option<String>,
  /// Merchant reserved field.
  #[serde(default, skip_serializing_if = "Option::is_none", rename = "mchReserved")]
  pub mch_reserved: Option<String>,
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
  /// Discount amount in cents.
  #[serde(default, rename = "dscAmt")]
  pub dsc_amt: String,
  /// Coupon info.
  #[serde(default, rename = "couponInfo")]
  pub coupon_info: String,
  /// Original order amount in cents.
  #[serde(default, rename = "orderOrigAmt")]
  pub order_orig_amt: String,
  /// Order coupon amount in cents.
  #[serde(default, rename = "orderCouponAmt")]
  pub order_coupon_amt: String,
  /// Promotion detail.
  #[serde(default, rename = "promotionDetail")]
  pub promotion_detail: String,
  /// Open id.
  #[serde(default, rename = "openId")]
  pub open_id: String,
  /// Original open id.
  #[serde(default, rename = "oriOpenId")]
  pub ori_open_id: String,
  /// Pay bank.
  #[serde(default, rename = "payBank")]
  pub pay_bank: String,
  /// Third order id.
  #[serde(default, rename = "thirdOrderId")]
  pub third_order_id: String,
  /// Buyer login id.
  #[serde(default, rename = "buyerLogonId")]
  pub buyer_logon_id: String,
  /// Pay channel.
  #[serde(default, rename = "payChannel")]
  pub pay_channel: String,
  /// Contract response.
  #[serde(default, rename = "contractResp")]
  pub contract_resp: String,
  /// Payer operator code.
  #[serde(default, rename = "debtorAgentId")]
  pub debtor_agent_id: String,
  /// Payer operator name.
  #[serde(default, rename = "debtorAgentName")]
  pub debtor_agent_name: String,
  /// e-CNY promotion detail.
  #[serde(default, rename = "ecnyPromotionDetail")]
  pub ecny_promotion_detail: String,
  /// Refund discount amount in cents.
  #[serde(default, rename = "refundDscAmt")]
  pub refund_dsc_amt: String,
  /// Refund original amount in cents.
  #[serde(default, rename = "refundOrigAmt")]
  pub refund_orig_amt: String,
  /// Refund coupon amount in cents.
  #[serde(default, rename = "refundCouponAmt")]
  pub refund_coupon_amt: String,
  /// Issuer additional data.
  #[serde(default, rename = "issAddnData")]
  pub iss_addn_data: String,
  /// Refund detail.
  #[serde(default, rename = "refundDetail")]
  pub refund_detail: String,
  /// Contract refund response.
  #[serde(default, rename = "contractRefundResp")]
  pub contract_refund_resp: String,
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
