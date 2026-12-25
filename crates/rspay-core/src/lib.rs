//! Core building blocks shared by all rspay payment channel crates.
//!
//! This crate provides:
//!
//! - Unified error types ([`Error`], [`ChannelError`], [`Result`])
//! - Exact money handling ([`Amount`])
//! - RSA / AES / X.509 cryptography ([`crypto`])
//! - A small HTTP client ([`http`])
//! - Channel-agnostic request / response types ([`types`])
//! - The [`PaymentChannel`] trait implemented by every channel
//!
//! Business code usually depends on the channel crates directly; `rspay-core`
//! is re-exported from the umbrella `rspay` crate.

#![doc(html_root_url = "https://docs.rs/rspay-core/0.1.0")]

/// Bill file helpers: GZIP decompression and hash verification.
pub mod bill;
/// Cryptographic primitives shared by payment channels.
pub mod crypto;
/// Unified error and channel error types.
pub mod error;
/// Thin async HTTP layer built on `reqwest`.
pub mod http;
/// Exact monetary amounts stored as integer cents.
pub mod money;
/// The unified [`PaymentChannel`] trait.
pub mod traits;
/// Channel-agnostic request / response types.
pub mod types;

pub use bill::{decode_bill, ungzip, verify_bill_hash};
pub use error::{ChannelError, Error, Result};
pub use http::{HttpClient, HttpRequest, HttpResponse};
pub use money::Amount;
pub use traits::{BillChannel, PaymentChannel, SettlementChannel};
pub use types::{
  BillRequest, BillResponse, BillType, ClosePaymentRequest, CreatePaymentRequest, CreatePaymentResponse,
  NotifyAck, NotifyEvent, NotifyRequest, PaymentPayload, PaymentQueryResponse, PaymentScene,
  QueryPaymentRequest, QueryRefundRequest, QuerySettleRequest, QueryTransferRequest, RefundQueryResponse,
  RefundRequest, RefundResponse, RefundState, SettleQueryResponse, SettleReceiver, SettleRequest,
  SettleResponse, SettleState, TradeState, TransferPayee, TransferQueryResponse, TransferRequest,
  TransferResponse, TransferState,
};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
