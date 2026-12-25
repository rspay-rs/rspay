//! Unified payment channel trait.

use async_trait::async_trait;

use crate::error::Result;
use crate::types::{
  BillRequest, BillResponse, ClosePaymentRequest, CreatePaymentRequest, CreatePaymentResponse, NotifyAck,
  NotifyEvent, NotifyRequest, PaymentQueryResponse, QueryPaymentRequest, QueryRefundRequest,
  QuerySettleRequest, QueryTransferRequest, RefundQueryResponse, RefundRequest, RefundResponse,
  SettleQueryResponse, SettleRequest, SettleResponse, TransferQueryResponse, TransferRequest,
  TransferResponse,
};

/// A payment channel implementing the common payment lifecycle.
///
/// Each channel crate (Alipay, WeChat Pay, ...) exposes its own client struct
/// that also implements this trait, so business code can stay channel-agnostic
/// behind `Arc<dyn PaymentChannel>`.
#[async_trait]
pub trait PaymentChannel: Send + Sync {
  /// Stable channel name, e.g. `"alipay"` or `"wechat"`.
  fn name(&self) -> &'static str;

  /// Create a payment order and return the payload needed to pay.
  async fn create_payment(&self, request: &CreatePaymentRequest) -> Result<CreatePaymentResponse>;

  /// Query the state of an existing payment order.
  async fn query_payment(&self, request: &QueryPaymentRequest) -> Result<PaymentQueryResponse>;

  /// Close an unpaid payment order.
  async fn close_payment(&self, request: &ClosePaymentRequest) -> Result<()>;

  /// Refund (part of) a paid order.
  async fn refund(&self, request: &RefundRequest) -> Result<RefundResponse>;

  /// Query the state of a refund.
  async fn query_refund(&self, request: &QueryRefundRequest) -> Result<RefundQueryResponse>;

  /// Verify an incoming asynchronous notification and translate it into a
  /// unified [`NotifyEvent`].
  fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent>;

  /// Async variant of [`Self::verify_notify`] for channels whose signature
  /// verification requires a network call (e.g. PayPal's
  /// `verify-webhook-signature` API).
  ///
  /// The default implementation delegates to [`Self::verify_notify`].
  async fn verify_notify_async(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    self.verify_notify(request)
  }

  /// The HTTP response the channel expects after a notification has been
  /// processed successfully.
  ///
  /// The default returns an empty `200 OK`; channels with a mandatory
  /// acknowledgement body (Alipay `success`, WeChat XML, CMB signed JSON, ...)
  /// override this.
  fn notify_ack(&self) -> NotifyAck {
    NotifyAck::default()
  }

  /// The HTTP response to return when notification verification or processing
  /// fails. Providers usually retry until the success acknowledgement arrives.
  fn notify_failure_ack(&self, reason: &str) -> NotifyAck {
    let _ = reason;
    NotifyAck::text(400, "failure")
  }
}

/// Optional capability: settlement (profit sharing / 分账) and merchant transfer
/// (转账).
///
/// Channels implement this trait when they support splitting a paid order to
/// receivers and/or paying out money. Use `Arc<dyn SettlementChannel>` behind a
/// capability check (`as_settlement()`) or bind directly when the concrete
/// channel is known to support it.
#[async_trait]
pub trait SettlementChannel: Send + Sync {
  /// Stable channel name.
  fn name(&self) -> &'static str;

  /// Settle (split) a paid transaction to one or more receivers.
  async fn settle(&self, request: &SettleRequest) -> Result<SettleResponse>;

  /// Query a settlement request.
  async fn query_settle(&self, request: &QuerySettleRequest) -> Result<SettleQueryResponse>;

  /// Transfer money to a payee.
  async fn transfer(&self, request: &TransferRequest) -> Result<TransferResponse>;

  /// Query a transfer order.
  async fn query_transfer(&self, request: &QueryTransferRequest) -> Result<TransferQueryResponse>;
}

/// Optional capability: daily bill (对账单) download.
#[async_trait]
pub trait BillChannel: Send + Sync {
  /// Stable channel name.
  fn name(&self) -> &'static str;

  /// Apply for a daily bill and return its temporary download URL.
  async fn apply_bill(&self, request: &BillRequest) -> Result<BillResponse>;

  /// Download the bill file from the URL returned by [`Self::apply_bill`].
  ///
  /// The returned bytes are the raw file content (still GZIP-compressed when
  /// the channel returned a `.gz` file); use [`crate::bill::decode_bill`] to
  /// decompress and verify.
  async fn download_bill(&self, download_url: &str) -> Result<Vec<u8>>;
}
