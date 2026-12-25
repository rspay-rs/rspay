//! Wire models for Saobei (扫呗) APIs.

use serde::{Deserialize, Serialize};

/// Common response envelope.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RspBase {
  /// Response code (`01` success, `02` failure).
  #[serde(default)]
  pub return_code: String,
  /// Response message.
  #[serde(default)]
  pub return_msg: String,
  /// Signature.
  #[serde(default)]
  pub key_sign: String,
  /// Business result (`01` success, `02` failure, `03` paying).
  #[serde(default)]
  pub result_code: String,
}

impl RspBase {
  /// Returns true when the business call succeeded.
  pub fn is_success(&self) -> bool {
    self.result_code == "01" || (self.result_code.is_empty() && self.return_code == "01")
  }
}

/// Mini program pay response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MiniPayRsp {
  /// Common fields.
  #[serde(flatten)]
  pub common: RspBase,
  /// Pay type (`010` WeChat, `020` Alipay).
  #[serde(default)]
  pub pay_type: String,
  /// Merchant name.
  #[serde(default)]
  pub merchant_name: String,
  /// Merchant number.
  #[serde(default)]
  pub merchant_no: String,
  /// Terminal id.
  #[serde(default)]
  pub terminal_id: String,
  /// Device number.
  #[serde(default)]
  pub device_no: String,
  /// Terminal trace (merchant order number).
  #[serde(default)]
  pub terminal_trace: String,
  /// Terminal time.
  #[serde(default)]
  pub terminal_time: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: String,
  /// Platform order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// WeChat app id.
  #[serde(default, rename = "appId")]
  pub app_id: String,
  /// Timestamp.
  #[serde(default, rename = "timeStamp")]
  pub time_stamp: String,
  /// Nonce string.
  #[serde(default, rename = "nonceStr")]
  pub nonce_str: String,
  /// Package string.
  #[serde(default)]
  pub package_str: String,
  /// Signature type.
  #[serde(default, rename = "signType")]
  pub sign_type: String,
  /// Pay signature.
  #[serde(default, rename = "paySign")]
  pub pay_sign: String,
  /// Alipay trade number.
  #[serde(default)]
  pub ali_trade_no: String,
}

/// Barcode (scan) pay response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BarcodePayRsp {
  /// Common fields.
  #[serde(flatten)]
  pub common: RspBase,
  /// Pay type.
  #[serde(default)]
  pub pay_type: String,
  /// Merchant name.
  #[serde(default)]
  pub merchant_name: String,
  /// Merchant number.
  #[serde(default)]
  pub merchant_no: String,
  /// Terminal id.
  #[serde(default)]
  pub terminal_id: String,
  /// Device number.
  #[serde(default)]
  pub device_no: String,
  /// Terminal trace.
  #[serde(default)]
  pub terminal_trace: String,
  /// Terminal time.
  #[serde(default)]
  pub terminal_time: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: String,
  /// End time.
  #[serde(default)]
  pub end_time: String,
  /// Platform order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Channel trade number.
  #[serde(default)]
  pub channel_trade_no: String,
  /// Channel order number.
  #[serde(default)]
  pub channel_order_no: String,
  /// Payer user id.
  #[serde(default)]
  pub user_id: String,
  /// Attached data.
  #[serde(default)]
  pub attach: String,
  /// Bank type.
  #[serde(default)]
  pub bank_type: String,
  /// Order title.
  #[serde(default)]
  pub order_body: String,
  /// Sub openid.
  #[serde(default)]
  pub sub_openid: String,
}

/// Payment query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryRsp {
  /// Common fields.
  #[serde(flatten)]
  pub common: RspBase,
  /// Pay type.
  #[serde(default)]
  pub pay_type: String,
  /// Merchant name.
  #[serde(default)]
  pub merchant_name: String,
  /// Merchant number.
  #[serde(default)]
  pub merchant_no: String,
  /// Terminal id.
  #[serde(default)]
  pub terminal_id: String,
  /// Device number.
  #[serde(default)]
  pub device_no: String,
  /// Terminal trace.
  #[serde(default)]
  pub terminal_trace: String,
  /// Terminal time.
  #[serde(default)]
  pub terminal_time: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: String,
  /// Sub openid.
  #[serde(default)]
  pub sub_openid: String,
  /// Order title.
  #[serde(default)]
  pub order_body: String,
  /// End time.
  #[serde(default)]
  pub end_time: String,
  /// Platform order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Trade state: `SUCCESS`, `REFUND`, `NOTPAY`, `CLOSED`, `USERPAYING`, `REVOKED`, `NOPAY`, `PAYERROR`.
  #[serde(default)]
  pub trade_state: String,
  /// Channel trade number.
  #[serde(default)]
  pub channel_trade_no: String,
  /// Channel order number.
  #[serde(default)]
  pub channel_order_no: String,
  /// Payer user id.
  #[serde(default)]
  pub user_id: String,
  /// Attached data.
  #[serde(default)]
  pub attach: String,
  /// Bank type.
  #[serde(default)]
  pub bank_type: String,
  /// Pay time.
  #[serde(default)]
  pub pay_time: String,
}

/// Refund response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundRsp {
  /// Common fields.
  #[serde(flatten)]
  pub common: RspBase,
  /// Pay type.
  #[serde(default)]
  pub pay_type: String,
  /// Merchant number.
  #[serde(default)]
  pub merchant_no: String,
  /// Terminal id.
  #[serde(default)]
  pub terminal_id: String,
  /// Terminal trace.
  #[serde(default)]
  pub terminal_trace: String,
  /// Terminal time.
  #[serde(default)]
  pub terminal_time: String,
  /// Refund fee in cents.
  #[serde(default)]
  pub refund_fee: String,
  /// End time.
  #[serde(default)]
  pub end_time: String,
  /// Platform order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Platform refund number.
  #[serde(default)]
  pub out_refund_no: String,
}

/// Refund query response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryRefundRsp {
  /// Common fields.
  #[serde(flatten)]
  pub common: RspBase,
  /// Pay type.
  #[serde(default)]
  pub pay_type: String,
  /// Merchant number.
  #[serde(default)]
  pub merchant_no: String,
  /// Terminal id.
  #[serde(default)]
  pub terminal_id: String,
  /// Terminal trace.
  #[serde(default)]
  pub terminal_trace: String,
  /// Terminal time.
  #[serde(default)]
  pub terminal_time: String,
  /// Refund fee in cents.
  #[serde(default)]
  pub refund_fee: String,
  /// End time.
  #[serde(default)]
  pub end_time: String,
  /// Platform order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Platform refund number.
  #[serde(default)]
  pub out_refund_no: String,
  /// Refund state.
  #[serde(default)]
  pub refund_state: String,
  /// Refund channel.
  #[serde(default)]
  pub refund_channel: String,
  /// Refund time.
  #[serde(default)]
  pub refund_time: String,
}

/// Typed Saobei asynchronous notification payload (JSON fields).
///
/// Unknown or extension fields remain available in `fields`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SaobeiNotify {
  /// Pay type (`010` WeChat, `020` Alipay).
  #[serde(default)]
  pub pay_type: String,
  /// Merchant number.
  #[serde(default)]
  pub merchant_no: String,
  /// Terminal id.
  #[serde(default)]
  pub terminal_id: String,
  /// Terminal trace (merchant order number).
  #[serde(default)]
  pub terminal_trace: String,
  /// Terminal time (`yyyyMMddHHmmss`).
  #[serde(default)]
  pub terminal_time: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: String,
  /// Buyer paid fee in cents.
  #[serde(default)]
  pub buyer_pay_fee: String,
  /// Platform discount fee in cents.
  #[serde(default)]
  pub platform_discount_fee: String,
  /// Merchant discount fee in cents.
  #[serde(default)]
  pub merchant_discount_fee: String,
  /// End time (`yyyyMMddHHmmss`).
  #[serde(default)]
  pub end_time: String,
  /// Platform order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Trade state (`SUCCESS`, `REFUND`, `NOTPAY`, `CLOSED`, ...).
  #[serde(default)]
  pub trade_state: String,
  /// Channel trade number.
  #[serde(default)]
  pub channel_trade_no: String,
  /// Channel order number.
  #[serde(default)]
  pub channel_order_no: String,
  /// Payer user id.
  #[serde(default)]
  pub user_id: String,
  /// Attached data.
  #[serde(default)]
  pub attach: String,
  /// Receipt fee in cents.
  #[serde(default)]
  pub receipt_fee: String,
  /// Bank type.
  #[serde(default)]
  pub bank_type: String,
  /// Refund fee in cents.
  #[serde(default)]
  pub refund_fee: String,
  /// Platform refund number.
  #[serde(default)]
  pub out_refund_no: String,
  /// Signature.
  #[serde(default)]
  pub key_sign: String,
  /// All notification fields.
  #[serde(skip)]
  pub fields: std::collections::BTreeMap<String, String>,
}
