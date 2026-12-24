//! Channel-agnostic payment types shared by every rspay channel crate.

use serde::{Deserialize, Serialize};

use crate::money::Amount;

/// Payment scene / product used to create an order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "scene", rename_all = "snake_case")]
pub enum PaymentScene {
  /// Merchant presents a QR code that the buyer scans.
  Native,
  /// Payment inside a WeChat official account / mini program.
  Jsapi {
    /// Buyer's `openid` under the merchant's app.
    openid: String,
  },
  /// In-app SDK payment.
  App,
  /// Mobile browser H5 payment.
  H5,
  /// Desktop browser page payment (Alipay only).
  Page,
}

/// Request to create a payment order.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePaymentRequest {
  /// Merchant order number, unique per merchant.
  pub out_trade_no: String,
  /// Amount to charge.
  pub amount: Amount,
  /// Order title / subject shown to the buyer.
  pub subject: String,
  /// Optional longer description.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub body: Option<String>,
  /// Asynchronous notification URL.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub notify_url: Option<String>,
  /// Synchronous return URL (browser redirect after payment).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub return_url: Option<String>,
  /// Payment scene.
  pub scene: PaymentScene,
  /// Relative expiry such as `"30m"` (Alipay `timeout_express`).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub timeout_express: Option<String>,
  /// Opaque merchant attached data.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub attach: Option<String>,
  /// Channel-specific extra fields merged into the business payload.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub extra: Option<serde_json::Value>,
}

impl CreatePaymentRequest {
  /// Build a minimal request with the required fields.
  pub fn new(
    out_trade_no: impl Into<String>,
    amount: Amount,
    subject: impl Into<String>,
    scene: PaymentScene,
  ) -> Self {
    Self {
      out_trade_no: out_trade_no.into(),
      amount,
      subject: subject.into(),
      body: None,
      notify_url: None,
      return_url: None,
      scene,
      timeout_express: None,
      attach: None,
      extra: None,
    }
  }

  /// Set the asynchronous notification URL.
  #[must_use]
  pub fn with_notify_url(mut self, url: impl Into<String>) -> Self {
    self.notify_url = Some(url.into());
    self
  }

  /// Set the synchronous return URL.
  #[must_use]
  pub fn with_return_url(mut self, url: impl Into<String>) -> Self {
    self.return_url = Some(url.into());
    self
  }
}

/// Channel-specific payload returned when creating a payment.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PaymentPayload {
  /// QR code content that the buyer scans (Alipay precreate, WeChat Native).
  QrCode {
    /// QR code URL / content.
    code_url: String,
  },
  /// Redirect the browser to this URL (Alipay page / wap, WeChat H5).
  RedirectUrl {
    /// Payment URL.
    url: String,
  },
  /// Parameters passed to a client SDK.
  SdkParams {
    /// JSON object of SDK parameters.
    params: serde_json::Value,
  },
  /// Raw prepay id returned by the channel.
  PrepayId {
    /// Channel prepay id.
    prepay_id: String,
  },
}

/// Response to [`CreatePaymentRequest`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePaymentResponse {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Payload used to complete the payment on the buyer side.
  pub payload: PaymentPayload,
  /// Raw channel response for advanced use.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub raw: Option<serde_json::Value>,
}

/// Unified payment state across channels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TradeState {
  /// Order created, waiting for payment.
  Pending,
  /// Payment succeeded.
  Paid,
  /// Order closed / cancelled / timed out.
  Closed,
  /// Payment refunded.
  Refunded,
  /// Channel returned a state that has no unified mapping.
  Unknown(String),
}

/// Request to query a payment order.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryPaymentRequest {
  /// Merchant order number.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub out_trade_no: Option<String>,
  /// Channel transaction id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub trade_no: Option<String>,
}

impl QueryPaymentRequest {
  /// Query by merchant order number.
  pub fn by_out_trade_no(out_trade_no: impl Into<String>) -> Self {
    Self {
      out_trade_no: Some(out_trade_no.into()),
      trade_no: None,
    }
  }

  /// Query by channel transaction id.
  pub fn by_trade_no(trade_no: impl Into<String>) -> Self {
    Self {
      out_trade_no: None,
      trade_no: Some(trade_no.into()),
    }
  }
}

/// Response to [`QueryPaymentRequest`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentQueryResponse {
  /// Merchant order number.
  pub out_trade_no: String,
  /// Channel transaction id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub trade_no: Option<String>,
  /// Unified trade state.
  pub state: TradeState,
  /// Total amount of the order.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub total_amount: Option<Amount>,
  /// Buyer identifier (Alipay buyer_id / WeChat openid).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub payer: Option<String>,
  /// Payment time as returned by the channel.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub paid_at: Option<String>,
  /// Raw channel response for advanced use.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub raw: Option<serde_json::Value>,
}

/// Request to close an unpaid order.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClosePaymentRequest {
  /// Merchant order number.
  pub out_trade_no: String,
}

/// Request to refund an order.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefundRequest {
  /// Merchant order number of the original payment.
  pub out_trade_no: String,
  /// Merchant refund number, unique per merchant.
  pub out_refund_no: String,
  /// Amount to refund.
  pub refund_amount: Amount,
  /// Original order amount. Required by Alipay for some scenarios.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub total_amount: Option<Amount>,
  /// Refund reason.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub reason: Option<String>,
  /// Asynchronous refund notification URL.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub notify_url: Option<String>,
  /// Channel-specific extra fields merged into the business payload.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub extra: Option<serde_json::Value>,
}

impl RefundRequest {
  /// Build a refund request with the required fields.
  pub fn new(
    out_trade_no: impl Into<String>,
    out_refund_no: impl Into<String>,
    refund_amount: Amount,
  ) -> Self {
    Self {
      out_trade_no: out_trade_no.into(),
      out_refund_no: out_refund_no.into(),
      refund_amount,
      total_amount: None,
      reason: None,
      notify_url: None,
      extra: None,
    }
  }
}

/// Unified refund state across channels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefundState {
  /// Refund accepted and being processed.
  Processing,
  /// Refund succeeded.
  Success,
  /// Refund failed / rejected.
  Failed,
  /// Channel returned a state that has no unified mapping.
  Unknown(String),
}

/// Response to [`RefundRequest`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefundResponse {
  /// Merchant order number of the original payment.
  pub out_trade_no: String,
  /// Merchant refund number.
  pub out_refund_no: String,
  /// Channel refund id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub refund_id: Option<String>,
  /// Unified refund state.
  pub state: RefundState,
  /// Refunded amount.
  pub refund_amount: Amount,
  /// Raw channel response for advanced use.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub raw: Option<serde_json::Value>,
}

/// Request to query a refund.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryRefundRequest {
  /// Merchant order number of the original payment.
  pub out_trade_no: String,
  /// Merchant refund number.
  pub out_refund_no: String,
}

/// Response to [`QueryRefundRequest`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefundQueryResponse {
  /// Merchant order number of the original payment.
  pub out_trade_no: String,
  /// Merchant refund number.
  pub out_refund_no: String,
  /// Channel refund id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub refund_id: Option<String>,
  /// Unified refund state.
  pub state: RefundState,
  /// Refunded amount, if reported by the channel.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub refund_amount: Option<Amount>,
  /// Raw channel response for advanced use.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub raw: Option<serde_json::Value>,
}

/// Incoming asynchronous notification from a payment channel.
#[derive(Debug, Clone, Default)]
pub struct NotifyRequest {
  /// HTTP headers (lower-cased names are recommended).
  pub headers: std::collections::HashMap<String, String>,
  /// Raw request body bytes.
  pub body: Vec<u8>,
}

impl NotifyRequest {
  /// Build a notification from headers and body.
  pub fn new(headers: std::collections::HashMap<String, String>, body: impl Into<Vec<u8>>) -> Self {
    Self {
      headers,
      body: body.into(),
    }
  }

  /// Look up a header value by case-insensitive name.
  pub fn header(&self, name: &str) -> Option<&str> {
    self
      .headers
      .iter()
      .find(|(k, _)| k.eq_ignore_ascii_case(name))
      .map(|(_, v)| v.as_str())
  }
}

/// A verified notification translated into unified fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotifyEvent {
  /// Channel name, e.g. `alipay` or `wechat`.
  pub channel: String,
  /// Channel event type, e.g. `TRADE_SUCCESS` or `TRANSACTION.SUCCESS`.
  pub event_type: String,
  /// Merchant order number.
  pub out_trade_no: String,
  /// Channel transaction id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub trade_no: Option<String>,
  /// Unified trade state.
  pub state: TradeState,
  /// Total order amount, if present in the notification.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub total_amount: Option<Amount>,
  /// Channel notification id (Alipay `notify_id`).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub notify_id: Option<String>,
  /// Raw decrypted notification payload.
  pub raw: serde_json::Value,
}
