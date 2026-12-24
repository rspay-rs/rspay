//! Wire models for the Alipay openapi v2 endpoints used by this crate.

use serde::{Deserialize, Serialize};

/// Business error payload shared by every Alipay response object.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlipayErrorFields {
  /// Business code, `10000` means success.
  #[serde(default)]
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code for a failed business call.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_code: Option<String>,
  /// Sub message for a failed business call.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub sub_msg: Option<String>,
}

impl AlipayErrorFields {
  /// Returns true when `code == "10000"`.
  pub fn is_success(&self) -> bool {
    self.code == "10000"
  }
}

/// Response of `alipay.trade.precreate`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradePrecreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Merchant order number echoed back.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// QR code content the buyer scans.
  #[serde(default)]
  pub qr_code: Option<String>,
}

/// Response of `alipay.trade.create`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeCreateResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
}

/// Response of `alipay.trade.query`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Trade status, e.g. `TRADE_SUCCESS`.
  #[serde(default)]
  pub trade_status: Option<String>,
  /// Total amount as a yuan string.
  #[serde(default)]
  pub total_amount: Option<String>,
  /// Buyer user id.
  #[serde(default)]
  pub buyer_user_id: Option<String>,
  /// Buyer login id (masked).
  #[serde(default)]
  pub buyer_logon_id: Option<String>,
  /// Payment time, `yyyy-MM-dd HH:mm:ss`.
  #[serde(default)]
  pub send_pay_date: Option<String>,
}

/// Response of `alipay.trade.close`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeCloseResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
}

/// Response of `alipay.trade.cancel`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeCancelResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// `Y` when the payment should be retried.
  #[serde(default)]
  pub retry_flag: Option<String>,
  /// Suggested follow-up action (`close` / `refund`).
  #[serde(default)]
  pub action: Option<String>,
  /// Refund settlement time.
  #[serde(default)]
  pub gmt_refund_pay: Option<String>,
  /// Refund settlement id.
  #[serde(default)]
  pub refund_settlement_id: Option<String>,
}

/// Response of `alipay.trade.page.refund`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradePageRefundResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Merchant refund number (`out_request_no`).
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Refund amount as a yuan string.
  #[serde(default)]
  pub refund_amount: Option<String>,
}

/// Response of `alipay.trade.refund`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeRefundResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Refunded amount as a yuan string.
  #[serde(default)]
  pub refund_fee: Option<String>,
  /// `Y` when the refund changed the trade state.
  #[serde(default)]
  pub fund_change: Option<String>,
  /// Refund settlement time.
  #[serde(default)]
  pub gmt_refund_pay: Option<String>,
}

/// Response of `alipay.trade.fastpay.refund.query`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeFastpayRefundQueryResponse {
  /// Business code.
  pub code: String,
  /// Business message.
  #[serde(default)]
  pub msg: String,
  /// Sub code.
  #[serde(default)]
  pub sub_code: Option<String>,
  /// Sub message.
  #[serde(default)]
  pub sub_msg: Option<String>,
  /// Alipay trade number.
  #[serde(default)]
  pub trade_no: Option<String>,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: Option<String>,
  /// Merchant refund number (`out_request_no`).
  #[serde(default)]
  pub out_request_no: Option<String>,
  /// Refund amount as a yuan string.
  #[serde(default)]
  pub refund_amount: Option<String>,
  /// Refund status, e.g. `REFUND_SUCCESS`.
  #[serde(default)]
  pub refund_status: Option<String>,
  /// Refund time.
  #[serde(default)]
  pub gmt_refund_pay: Option<String>,
}

/// Request body of `alipay.trade.precreate`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradePrecreateBiz {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Total amount as a yuan string.
  pub total_amount: String,
  /// Order subject.
  pub subject: String,
  /// Order description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Relative expiry, e.g. `30m`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub timeout_express: Option<String>,
}

/// Request body of `alipay.trade.create`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeCreateBiz {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Total amount as a yuan string.
  pub total_amount: String,
  /// Order subject.
  pub subject: String,
  /// Order description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Relative expiry, e.g. `30m`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub timeout_express: Option<String>,
  /// Buyer id (`openid` in JSAPI scenarios).
  pub buyer_id: String,
}

/// Request body of `alipay.trade.app.pay` / `alipay.trade.wap.pay` / `alipay.trade.page.pay`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradePageBiz {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Total amount as a yuan string.
  pub total_amount: String,
  /// Order subject.
  pub subject: String,
  /// Product code.
  pub product_code: String,
  /// Order description.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Relative expiry, e.g. `30m`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub timeout_express: Option<String>,
  /// H5 quit URL (`alipay.trade.wap.pay`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub quit_url: Option<String>,
}

/// Request body of `alipay.trade.query`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeQueryBiz {
  /// Merchant order number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// Alipay trade number.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub trade_no: Option<String>,
}

/// Request body of `alipay.trade.close`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeCloseBiz {
  /// Merchant order number.
  pub out_trade_no: String,
}

/// Request body of `alipay.trade.refund`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeRefundBiz {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Merchant refund number (`out_request_no`).
  pub out_request_no: String,
  /// Refund amount as a yuan string.
  pub refund_amount: String,
  /// Original order amount as a yuan string.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub total_amount: Option<String>,
  /// Refund reason.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub refund_reason: Option<String>,
}

/// Request body of `alipay.trade.cancel`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeCancelBiz {
  /// Merchant order number.
  pub out_trade_no: String,
}

/// Request body of `alipay.trade.page.refund`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradePageRefundBiz {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Merchant refund number (`out_request_no`).
  pub out_request_no: String,
  /// Refund amount as a yuan string.
  pub refund_amount: String,
  /// Refund reason.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub refund_reason: Option<String>,
  /// Business type for out_trade_no.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub out_trade_no_type: Option<String>,
}

/// Request body of `alipay.trade.fastpay.refund.query`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeRefundQueryBiz {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Merchant refund number (`out_request_no`).
  pub out_request_no: String,
}
