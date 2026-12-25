//! Wire models for Meituan Pay JSON APIs.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Common response envelope.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MeituanResponse {
  /// Overall status (`SUCCESS` / `FAIL`).
  #[serde(default)]
  pub status: String,
  /// Business error code.
  #[serde(default)]
  #[serde(rename = "errCode")]
  pub err_code: String,
  /// Business error message.
  #[serde(default)]
  #[serde(rename = "errMsg")]
  pub err_msg: String,
  /// Sub error code.
  #[serde(default)]
  #[serde(rename = "subCode")]
  pub sub_code: String,
  /// Sub error message.
  #[serde(default)]
  #[serde(rename = "subMsg")]
  pub sub_msg: String,
  /// Response signature.
  #[serde(default)]
  pub sign: String,
  /// All fields returned by the gateway.
  #[serde(flatten, default, skip_serializing_if = "BTreeMap::is_empty")]
  pub fields: BTreeMap<String, String>,
}

impl MeituanResponse {
  /// Returns true when `status == "SUCCESS"`.
  pub fn is_success(&self) -> bool {
    self.status.eq_ignore_ascii_case("SUCCESS")
  }

  /// Look up a string field in the raw response.
  pub fn field(&self, name: &str) -> &str {
    self.fields.get(name).map(String::as_str).unwrap_or_default()
  }
}

/// Response of `POST /api/precreate` (预下单).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PrecreateResponse {
  /// Common fields.
  #[serde(flatten)]
  pub common: MeituanResponse,
  /// Merchant order number.
  #[serde(default)]
  #[serde(rename = "outTradeNo")]
  pub out_trade_no: String,
  /// Meituan transaction id.
  #[serde(default)]
  #[serde(rename = "tradeNo")]
  pub trade_no: String,
  /// Order status (`ORDER_SUCCESS`, `ORDER_PAYING`, `ORDER_CLOSE`, `ORDER_FAILED`).
  #[serde(default)]
  #[serde(rename = "orderStatus")]
  pub order_status: String,
  /// QR code content (NATIVE).
  #[serde(default)]
  #[serde(rename = "qrCode")]
  pub qr_code: String,
  /// Prepay id (JSAPI).
  #[serde(default)]
  #[serde(rename = "prepayId")]
  pub prepay_id: String,
  /// JSAPI payment parameters.
  #[serde(default)]
  #[serde(rename = "appId")]
  pub app_id: String,
  /// JSAPI timestamp.
  #[serde(default)]
  #[serde(rename = "timeStamp")]
  pub time_stamp: String,
  /// JSAPI nonce string.
  #[serde(default)]
  #[serde(rename = "nonceStr")]
  pub nonce_str: String,
  /// JSAPI sign type.
  #[serde(default)]
  #[serde(rename = "signType")]
  pub sign_type: String,
  /// JSAPI signature.
  #[serde(default)]
  #[serde(rename = "paySign")]
  pub pay_sign: String,
}

/// Response of `POST /api/pay/micropay` (付款码支付).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MicropayResponse {
  /// Common fields.
  #[serde(flatten)]
  pub common: MeituanResponse,
  /// Merchant order number.
  #[serde(default)]
  #[serde(rename = "outTradeNo")]
  pub out_trade_no: String,
  /// Meituan transaction id.
  #[serde(default)]
  #[serde(rename = "tradeNo")]
  pub trade_no: String,
  /// Order status.
  #[serde(default)]
  #[serde(rename = "orderStatus")]
  pub order_status: String,
  /// Total fee in cents.
  #[serde(default)]
  #[serde(rename = "totalFee")]
  pub total_fee: String,
  /// Buyer user id.
  #[serde(default)]
  #[serde(rename = "userId")]
  pub user_id: String,
}

/// Response of `POST /api/pay/query` (订单查询).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryResponse {
  /// Common fields.
  #[serde(flatten)]
  pub common: MeituanResponse,
  /// Merchant order number.
  #[serde(default)]
  #[serde(rename = "outTradeNo")]
  pub out_trade_no: String,
  /// Meituan transaction id.
  #[serde(default)]
  #[serde(rename = "tradeNo")]
  pub trade_no: String,
  /// Order status.
  #[serde(default)]
  #[serde(rename = "orderStatus")]
  pub order_status: String,
  /// Total fee in cents.
  #[serde(default)]
  #[serde(rename = "totalFee")]
  pub total_fee: String,
  /// Payment channel.
  #[serde(default)]
  pub channel: String,
  /// Buyer user id.
  #[serde(default)]
  #[serde(rename = "userId")]
  pub user_id: String,
  /// Payment time.
  #[serde(default)]
  #[serde(rename = "payTime")]
  pub pay_time: String,
}

/// Response of `POST /api/refund` (退款).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundResponse {
  /// Common fields.
  #[serde(flatten)]
  pub common: MeituanResponse,
  /// Merchant order number.
  #[serde(default)]
  #[serde(rename = "outTradeNo")]
  pub out_trade_no: String,
  /// Merchant refund number.
  #[serde(default)]
  #[serde(rename = "refundNo")]
  pub refund_no: String,
  /// Refund status.
  #[serde(default)]
  #[serde(rename = "orderStatus")]
  pub order_status: String,
  /// Refund fee in cents.
  #[serde(default)]
  #[serde(rename = "refundFee")]
  pub refund_fee: String,
  /// Refund time.
  #[serde(default)]
  #[serde(rename = "refundTime")]
  pub refund_time: String,
}

/// Response of `POST /api/refund/query` (退款查询).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryRefundResponse {
  /// Common fields.
  #[serde(flatten)]
  pub common: MeituanResponse,
  /// Merchant order number.
  #[serde(default)]
  #[serde(rename = "outTradeNo")]
  pub out_trade_no: String,
  /// Merchant refund number.
  #[serde(default)]
  #[serde(rename = "refundNo")]
  pub refund_no: String,
  /// Refund status.
  #[serde(default)]
  #[serde(rename = "orderStatus")]
  pub order_status: String,
  /// Refund fee in cents.
  #[serde(default)]
  #[serde(rename = "refundFee")]
  pub refund_fee: String,
  /// Refund time.
  #[serde(default)]
  #[serde(rename = "refundTime")]
  pub refund_time: String,
}

/// Response of `POST /api/cancel` or `POST /api/close`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderActionResponse {
  /// Common fields.
  #[serde(flatten)]
  pub common: MeituanResponse,
  /// Merchant order number.
  #[serde(default)]
  #[serde(rename = "outTradeNo")]
  pub out_trade_no: String,
  /// Order status.
  #[serde(default)]
  #[serde(rename = "orderStatus")]
  pub order_status: String,
}

/// Parsed Meituan Pay asynchronous notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyPayload {
  /// Merchant order number.
  #[serde(rename = "outTradeNo")]
  pub out_trade_no: String,
  /// Meituan transaction id.
  #[serde(rename = "transactionId")]
  pub transaction_id: String,
  /// Total fee in cents.
  #[serde(rename = "totalFee")]
  pub total_fee: String,
  /// Order status (`ORDER_SUCCESS`, ...).
  #[serde(rename = "orderStatus")]
  pub order_status: String,
  /// Payment channel.
  pub channel: String,
  /// Notification timestamp.
  #[serde(rename = "notifyTime")]
  pub notify_time: String,
  /// All notification fields.
  #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
  pub fields: BTreeMap<String, String>,
}
