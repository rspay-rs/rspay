//! Wire models for JD Pay (京东支付) V2.0 XML APIs.
//!
//! JD Pay responses are decrypted inner XML documents whose direct children
//! are the business fields. The models here mirror the field names used by
//! the official SDK and the reference implementations.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::xml::XmlNode;

/// The `<result><code>...</code><desc>...</desc></result>` block.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JdpayResult {
  /// Result code; `000000` means success.
  pub code: String,
  /// Human readable result description.
  pub desc: String,
}

impl JdpayResult {
  /// Returns true when `code == "000000"`.
  pub fn is_success(&self) -> bool {
    self.code == "000000"
  }

  /// Parse from an XML node containing `<result>`.
  pub fn from_node(node: &XmlNode) -> Self {
    let result = node.child("result");
    Self {
      code: result
        .and_then(|r| r.child_text("code"))
        .unwrap_or_default()
        .to_string(),
      desc: result
        .and_then(|r| r.child_text("desc"))
        .unwrap_or_default()
        .to_string(),
    }
  }
}

fn field(fields: &BTreeMap<String, String>, name: &str) -> String {
  fields.get(name).cloned().unwrap_or_default()
}

/// A payment method entry inside `<payList><pay>...</pay></payList>`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PayItem {
  /// Payment type (`0` bank card, `1` Baitiao).
  pub pay_type: String,
  /// Amount in cents.
  pub amount: String,
  /// Currency code.
  pub currency: String,
  /// Trade time.
  pub trade_time: String,
}

impl PayItem {
  fn from_node(node: &XmlNode) -> Self {
    Self {
      pay_type: node.child_text("payType").unwrap_or_default().to_string(),
      amount: node.child_text("amount").unwrap_or_default().to_string(),
      currency: node.child_text("currency").unwrap_or_default().to_string(),
      trade_time: node.child_text("tradeTime").unwrap_or_default().to_string(),
    }
  }
}

/// Parse the `<payList>` children of an XML node.
pub(crate) fn parse_pay_list(node: &XmlNode) -> Vec<PayItem> {
  let Some(list) = node.child("payList") else {
    return Vec::new();
  };
  list
    .children
    .iter()
    .filter(|child| child.name == "pay")
    .map(PayItem::from_node)
    .collect()
}

/// Response of `POST /service/uniorder` (统一下单).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UnifiedOrderResponse {
  /// Protocol version (`V2.0`).
  pub version: String,
  /// Merchant number.
  pub merchant: String,
  /// Result code / description.
  pub result: JdpayResult,
  /// Merchant order number.
  pub trade_num: String,
  /// JD Pay order id.
  pub order_id: String,
  /// Merchant name.
  pub merchant_name: String,
  /// Order amount in cents.
  pub amount: String,
  /// Order expiry in seconds.
  pub expire_time: String,
  /// QR code content for QR / native payments.
  pub qr_code: String,
  /// Response signature.
  pub sign: String,
  /// All decrypted fields (including channel-specific ones).
  #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
  pub fields: BTreeMap<String, String>,
}

impl UnifiedOrderResponse {
  /// Build from decrypted response fields.
  pub fn from_fields(fields: &BTreeMap<String, String>, node: &XmlNode) -> Self {
    Self {
      version: field(fields, "version"),
      merchant: field(fields, "merchant"),
      result: JdpayResult::from_node(node),
      trade_num: field(fields, "tradeNum"),
      order_id: field(fields, "orderId"),
      merchant_name: field(fields, "merchantName"),
      amount: field(fields, "amount"),
      expire_time: field(fields, "expireTime"),
      qr_code: field(fields, "qrCode"),
      sign: field(fields, "sign"),
      fields: fields.clone(),
    }
  }
}

/// Response of `POST /service/fkmPay` (付款码支付).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FkmPayResponse {
  /// Protocol version.
  pub version: String,
  /// Merchant number.
  pub merchant: String,
  /// Result code / description.
  pub result: JdpayResult,
  /// Merchant order number.
  pub trade_num: String,
  /// JD Pay order id.
  pub order_id: String,
  /// Order amount in cents.
  pub amount: String,
  /// Currency code.
  pub currency: String,
  /// Trade time.
  pub trade_time: String,
  /// Trade status (`0` created, `1` processing, `2` success, `3` failed, `4` closed).
  pub status: String,
  /// Response signature.
  pub sign: String,
  /// All decrypted fields.
  #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
  pub fields: BTreeMap<String, String>,
}

impl FkmPayResponse {
  /// Build from decrypted response fields.
  pub fn from_fields(fields: &BTreeMap<String, String>, node: &XmlNode) -> Self {
    Self {
      version: field(fields, "version"),
      merchant: field(fields, "merchant"),
      result: JdpayResult::from_node(node),
      trade_num: field(fields, "tradeNum"),
      order_id: field(fields, "orderId"),
      amount: field(fields, "amount"),
      currency: field(fields, "currency"),
      trade_time: field(fields, "tradeTime"),
      status: field(fields, "status"),
      sign: field(fields, "sign"),
      fields: fields.clone(),
    }
  }
}

/// Response of `POST /service/query` (交易查询).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryResponse {
  /// Protocol version.
  pub version: String,
  /// Merchant number.
  pub merchant: String,
  /// Result code / description.
  pub result: JdpayResult,
  /// Merchant order number.
  pub trade_num: String,
  /// Trade type (`0` payment, `1` refund).
  pub trade_type: String,
  /// Original trade number (for refund queries).
  pub o_trade_num: String,
  /// JD Pay order id.
  pub order_id: String,
  /// Order amount in cents.
  pub amount: String,
  /// Currency code.
  pub currency: String,
  /// Trade time.
  pub trade_time: String,
  /// Merchant note.
  pub note: String,
  /// Trade status (`0` created, `1` processing, `2` success, `3` failed, `4` closed).
  pub status: String,
  /// Payment method breakdown.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub pay_list: Vec<PayItem>,
  /// Response signature.
  pub sign: String,
  /// All decrypted fields.
  #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
  pub fields: BTreeMap<String, String>,
}

impl QueryResponse {
  /// Build from decrypted response fields.
  pub fn from_fields(fields: &BTreeMap<String, String>, node: &XmlNode) -> Self {
    Self {
      version: field(fields, "version"),
      merchant: field(fields, "merchant"),
      result: JdpayResult::from_node(node),
      trade_num: field(fields, "tradeNum"),
      trade_type: field(fields, "tradeType"),
      o_trade_num: field(fields, "oTradeNum"),
      order_id: field(fields, "orderId"),
      amount: field(fields, "amount"),
      currency: field(fields, "currency"),
      trade_time: field(fields, "tradeTime"),
      note: field(fields, "note"),
      status: field(fields, "status"),
      pay_list: parse_pay_list(node),
      sign: field(fields, "sign"),
      fields: fields.clone(),
    }
  }
}

/// Response of `POST /service/refund` (退款申请).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundResponse {
  /// Protocol version.
  pub version: String,
  /// Merchant number.
  pub merchant: String,
  /// Result code / description.
  pub result: JdpayResult,
  /// Refund trade number.
  pub trade_num: String,
  /// Original payment trade number.
  pub o_trade_num: String,
  /// Refund amount in cents.
  pub amount: String,
  /// Currency code.
  pub currency: String,
  /// Trade time.
  pub trade_time: String,
  /// Merchant note.
  pub note: String,
  /// Refund status (`0` processing, `1` success, `2` failed).
  pub status: String,
  /// Response signature.
  pub sign: String,
  /// All decrypted fields.
  #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
  pub fields: BTreeMap<String, String>,
}

impl RefundResponse {
  /// Build from decrypted response fields.
  pub fn from_fields(fields: &BTreeMap<String, String>, node: &XmlNode) -> Self {
    Self {
      version: field(fields, "version"),
      merchant: field(fields, "merchant"),
      result: JdpayResult::from_node(node),
      trade_num: field(fields, "tradeNum"),
      o_trade_num: field(fields, "oTradeNum"),
      amount: field(fields, "amount"),
      currency: field(fields, "currency"),
      trade_time: field(fields, "tradeTime"),
      note: field(fields, "note"),
      status: field(fields, "status"),
      sign: field(fields, "sign"),
      fields: fields.clone(),
    }
  }
}

/// Response of `POST /service/revoke` (撤销申请).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RevokeResponse {
  /// Protocol version.
  pub version: String,
  /// Merchant number.
  pub merchant: String,
  /// Result code / description.
  pub result: JdpayResult,
  /// Revoke trade number.
  pub trade_num: String,
  /// Original payment trade number.
  pub o_trade_num: String,
  /// Amount in cents.
  pub amount: String,
  /// Currency code.
  pub currency: String,
  /// Trade time.
  pub trade_time: String,
  /// Trade status (`0` processing, `1` success, `2` failed).
  pub status: String,
  /// Response signature.
  pub sign: String,
  /// All decrypted fields.
  #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
  pub fields: BTreeMap<String, String>,
}

impl RevokeResponse {
  /// Build from decrypted response fields.
  pub fn from_fields(fields: &BTreeMap<String, String>, node: &XmlNode) -> Self {
    Self {
      version: field(fields, "version"),
      merchant: field(fields, "merchant"),
      result: JdpayResult::from_node(node),
      trade_num: field(fields, "tradeNum"),
      o_trade_num: field(fields, "oTradeNum"),
      amount: field(fields, "amount"),
      currency: field(fields, "currency"),
      trade_time: field(fields, "tradeTime"),
      status: field(fields, "status"),
      sign: field(fields, "sign"),
      fields: fields.clone(),
    }
  }
}

/// A refund record inside `<refList><refund>...</refund></refList>`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefundItem {
  /// Trade type (`1` refund).
  pub trade_type: String,
  /// Refund trade number.
  pub trade_num: String,
  /// Original payment trade number.
  pub o_trade_num: String,
  /// Refund amount in cents.
  pub amount: String,
  /// Currency code.
  pub currency: String,
  /// Trade time.
  pub trade_time: String,
  /// Merchant note.
  pub note: String,
  /// Refund status (`0` processing, `1` success, `2` failed).
  pub status: String,
}

impl RefundItem {
  fn from_node(node: &XmlNode) -> Self {
    Self {
      trade_type: node.child_text("tradeType").unwrap_or_default().to_string(),
      trade_num: node.child_text("tradeNum").unwrap_or_default().to_string(),
      o_trade_num: node.child_text("oTradeNum").unwrap_or_default().to_string(),
      amount: node.child_text("amount").unwrap_or_default().to_string(),
      currency: node.child_text("currency").unwrap_or_default().to_string(),
      trade_time: node.child_text("tradeTime").unwrap_or_default().to_string(),
      note: node.child_text("note").unwrap_or_default().to_string(),
      status: node.child_text("status").unwrap_or_default().to_string(),
    }
  }
}

/// Response of `POST /service/queryRefund` (退款查询).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryRefundResponse {
  /// Protocol version.
  pub version: String,
  /// Merchant number.
  pub merchant: String,
  /// Result code / description.
  pub result: JdpayResult,
  /// Refund records.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub refunds: Vec<RefundItem>,
  /// Response signature.
  pub sign: String,
  /// All decrypted fields.
  #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
  pub fields: BTreeMap<String, String>,
}

impl QueryRefundResponse {
  /// Build from decrypted response fields and the parsed XML tree.
  pub fn from_fields(fields: &BTreeMap<String, String>, node: &XmlNode) -> Self {
    let refunds = node
      .child("refList")
      .map(|list| {
        list
          .children
          .iter()
          .filter(|child| child.name == "refund")
          .map(RefundItem::from_node)
          .collect()
      })
      .unwrap_or_default();
    Self {
      version: field(fields, "version"),
      merchant: field(fields, "merchant"),
      result: JdpayResult::from_node(node),
      refunds,
      sign: field(fields, "sign"),
      fields: fields.clone(),
    }
  }
}

/// Response of `getUserRelation` / `cancelUserRelation`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserRelationResponse {
  /// Protocol version.
  pub version: String,
  /// Merchant number.
  pub merchant: String,
  /// Result code / description.
  pub result: JdpayResult,
  /// Whether the user relation exists (`true` / `false`).
  pub is_has: String,
  /// Response signature.
  pub sign: String,
  /// All decrypted fields.
  #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
  pub fields: BTreeMap<String, String>,
}

impl UserRelationResponse {
  /// Build from decrypted response fields.
  pub fn from_fields(fields: &BTreeMap<String, String>, node: &XmlNode) -> Self {
    Self {
      version: field(fields, "version"),
      merchant: field(fields, "merchant"),
      result: JdpayResult::from_node(node),
      is_has: field(fields, "isHas"),
      sign: field(fields, "sign"),
      fields: fields.clone(),
    }
  }
}

/// Decrypted JD Pay asynchronous notification payload.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotifyPayload {
  /// Protocol version.
  pub version: String,
  /// Merchant number.
  pub merchant: String,
  /// Merchant order number (or refund trade number for refund notifications).
  pub trade_num: String,
  /// Original trade number (present on refund notifications).
  pub o_trade_num: String,
  /// Trade type (`0` payment, `1` refund).
  pub trade_type: String,
  /// Trade status.
  pub status: String,
  /// Amount in cents.
  pub amount: String,
  /// Currency code.
  pub currency: String,
  /// Trade time.
  pub trade_time: String,
  /// Merchant note.
  pub note: String,
  /// JD Pay order id.
  pub order_id: String,
  /// Result code.
  pub result_code: String,
  /// Result description.
  pub result_desc: String,
  /// Payment method breakdown.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub pay_list: Vec<PayItem>,
  /// All decrypted fields.
  #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
  pub fields: BTreeMap<String, String>,
}

impl NotifyPayload {
  /// Build from decrypted notification fields.
  pub fn from_fields(fields: &BTreeMap<String, String>, node: &XmlNode) -> Self {
    let result = JdpayResult::from_node(node);
    Self {
      version: field(fields, "version"),
      merchant: field(fields, "merchant"),
      trade_num: field(fields, "tradeNum"),
      o_trade_num: field(fields, "oTradeNum"),
      trade_type: field(fields, "tradeType"),
      status: field(fields, "status"),
      amount: field(fields, "amount"),
      currency: field(fields, "currency"),
      trade_time: field(fields, "tradeTime"),
      note: field(fields, "note"),
      order_id: field(fields, "orderId"),
      result_code: result.code,
      result_desc: result.desc,
      pay_list: parse_pay_list(node),
      fields: fields.clone(),
    }
  }
}
