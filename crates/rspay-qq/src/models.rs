//! Wire models for QQ Pay XML responses.
//!
//! QQ Pay responses are flat XML documents; every model here is a struct with
//! string fields mirroring gopay's `qq` package. Unknown fields are ignored.

use serde::{Deserialize, Serialize};

/// Common response envelope shared by most QQ Pay APIs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QqResponse {
  /// `SUCCESS` / `FAIL`.
  #[serde(default)]
  pub return_code: String,
  /// Return message.
  #[serde(default)]
  pub return_msg: String,
  /// Business result code (`SUCCESS` / `FAIL`).
  #[serde(default)]
  pub result_code: String,
  /// Business error code.
  #[serde(default)]
  pub err_code: String,
  /// Business error description.
  #[serde(default)]
  pub err_code_des: String,
  /// Retcode (some QQ APIs use this instead of `result_code`).
  #[serde(default)]
  pub retcode: String,
  /// Retmsg.
  #[serde(default)]
  pub retmsg: String,
  /// Response signature.
  #[serde(default)]
  pub sign: String,
}

impl QqResponse {
  /// Returns true when `return_code == "SUCCESS"`.
  pub fn is_return_success(&self) -> bool {
    self.return_code.eq_ignore_ascii_case("SUCCESS")
  }

  /// Returns true when the business call succeeded (`result_code == "SUCCESS"`).
  pub fn is_business_success(&self) -> bool {
    self.result_code.eq_ignore_ascii_case("SUCCESS")
      || (self.result_code.is_empty() && self.retcode.eq_ignore_ascii_case("SUCCESS"))
  }
}

/// Response of `UnifiedOrder` (统一下单).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UnifiedOrderResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: QqResponse,
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mch_id: String,
  /// Nonce string.
  #[serde(default)]
  pub nonce_str: String,
  /// Trade type.
  #[serde(default)]
  pub trade_type: String,
  /// Prepay id (APP / JSAPI / MINIAPP).
  #[serde(default)]
  pub prepay_id: String,
  /// QR code URL (NATIVE).
  #[serde(default)]
  pub code_url: String,
}

/// Response of `MicroPay` (提交付款码支付).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MicroPayResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: QqResponse,
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mch_id: String,
  /// Trade type.
  #[serde(default)]
  pub trade_type: String,
  /// Trade state.
  #[serde(default)]
  pub trade_state: String,
  /// Trade state description.
  #[serde(default)]
  pub trade_state_desc: String,
  /// Bank type.
  #[serde(default)]
  pub bank_type: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: String,
  /// Cash fee in cents.
  #[serde(default)]
  pub cash_fee: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Merchant attached data.
  #[serde(default)]
  pub attach: String,
  /// Payment end time.
  #[serde(default)]
  pub time_end: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
}

/// Response of `OrderQuery` (订单查询).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderQueryResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: QqResponse,
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mch_id: String,
  /// Trade type.
  #[serde(default)]
  pub trade_type: String,
  /// Trade state.
  #[serde(default)]
  pub trade_state: String,
  /// Trade state description.
  #[serde(default)]
  pub trade_state_desc: String,
  /// Bank type.
  #[serde(default)]
  pub bank_type: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: String,
  /// Cash fee in cents.
  #[serde(default)]
  pub cash_fee: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Merchant attached data.
  #[serde(default)]
  pub attach: String,
  /// Payment end time.
  #[serde(default)]
  pub time_end: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
}

/// Response of `CloseOrder` (关闭订单).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CloseOrderResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: QqResponse,
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mch_id: String,
}

/// Response of `Reverse` (撤销订单).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReverseResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: QqResponse,
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mch_id: String,
  /// Whether a retry is required (`Y` / `N`).
  #[serde(default)]
  pub recall: String,
}

/// Response of `Refund` (申请退款).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: QqResponse,
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mch_id: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Merchant refund number.
  #[serde(default)]
  pub out_refund_no: String,
  /// QQ refund id.
  #[serde(default)]
  pub refund_id: String,
  /// Refund channel.
  #[serde(default)]
  pub refund_channel: String,
  /// Refund fee in cents.
  #[serde(default)]
  pub refund_fee: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: String,
}

/// Response of `RefundQuery` (退款查询).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundQueryResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: QqResponse,
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mch_id: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: String,
  /// Cash fee in cents.
  #[serde(default)]
  pub cash_fee: String,
  /// Refund count.
  #[serde(default)]
  pub refund_count: String,
  /// First refund order number.
  #[serde(default)]
  pub out_refund_no_0: String,
  /// First refund id.
  #[serde(default)]
  pub refund_id_0: String,
  /// First refund fee.
  #[serde(default)]
  pub refund_fee_0: String,
  /// First refund status.
  #[serde(default)]
  pub refund_status_0: String,
}

/// Response of `SendCashRed` (创建现金红包).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SendCashRedResponse {
  /// Common response fields.
  #[serde(flatten)]
  pub common: QqResponse,
  /// Red packet list id.
  #[serde(default)]
  pub listid: String,
}

/// Response of `QueryRedInfo` (查询红包详情).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryRedInfoResponse {
  /// Result code.
  #[serde(default)]
  pub result: String,
  /// Result info.
  #[serde(default)]
  pub res_info: String,
  /// List id.
  #[serde(default)]
  pub listid: String,
  /// State.
  #[serde(default)]
  pub state: String,
  /// Total count.
  #[serde(default)]
  pub total_num: String,
  /// Received count.
  #[serde(default)]
  pub recv_num: String,
  /// Total amount in cents.
  #[serde(default)]
  pub total_amount: String,
  /// Received amount in cents.
  #[serde(default)]
  pub recv_amount: String,
}

/// QQ Pay asynchronous notification fields (parsed from XML).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyRequest {
  /// App id.
  #[serde(default)]
  pub appid: String,
  /// Merchant id.
  #[serde(default)]
  pub mch_id: String,
  /// Nonce string.
  #[serde(default)]
  pub nonce_str: String,
  /// Signature.
  #[serde(default)]
  pub sign: String,
  /// Trade type.
  #[serde(default)]
  pub trade_type: String,
  /// Trade state.
  #[serde(default)]
  pub trade_state: String,
  /// Bank type.
  #[serde(default)]
  pub bank_type: String,
  /// Fee type.
  #[serde(default)]
  pub fee_type: String,
  /// Total fee in cents.
  #[serde(default)]
  pub total_fee: String,
  /// Cash fee in cents.
  #[serde(default)]
  pub cash_fee: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Merchant order number.
  #[serde(default)]
  pub out_trade_no: String,
  /// Merchant attached data.
  #[serde(default)]
  pub attach: String,
  /// Payment end time.
  #[serde(default)]
  pub time_end: String,
  /// User openid.
  #[serde(default)]
  pub openid: String,
}

/// Acknowledge response for QQ Pay notifications.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyResponse {
  /// `SUCCESS` / `FAIL`.
  pub return_code: String,
  /// Message.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub return_msg: String,
}

impl NotifyResponse {
  /// Build a success acknowledgement.
  pub fn success() -> Self {
    Self {
      return_code: "SUCCESS".to_string(),
      return_msg: String::new(),
    }
  }

  /// Build a failure acknowledgement.
  pub fn fail(message: impl Into<String>) -> Self {
    Self {
      return_code: "FAIL".to_string(),
      return_msg: message.into(),
    }
  }

  /// Serialize to the XML document QQ expects.
  pub fn to_xml(&self) -> String {
    let mut out = String::from("<xml><return_code><![CDATA[");
    out.push_str(&self.return_code);
    out.push_str("]]></return_code>");
    if !self.return_msg.is_empty() {
      out.push_str("<return_msg><![CDATA[");
      out.push_str(&self.return_msg);
      out.push_str("]]></return_msg>");
    }
    out.push_str("</xml>");
    out
  }
}
