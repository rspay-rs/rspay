//! Unified payment channel trait.

use async_trait::async_trait;

use crate::error::Result;
use crate::types::{
  ClosePaymentRequest, CreatePaymentRequest, CreatePaymentResponse, NotifyEvent, NotifyRequest,
  PaymentQueryResponse, QueryPaymentRequest, QueryRefundRequest, RefundQueryResponse, RefundRequest,
  RefundResponse,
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
}
