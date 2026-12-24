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

pub use error::{ChannelError, Error, Result};
pub use http::{HttpClient, HttpRequest, HttpResponse};
pub use money::Amount;
pub use traits::PaymentChannel;
pub use types::{
  ClosePaymentRequest, CreatePaymentRequest, CreatePaymentResponse, NotifyEvent, NotifyRequest,
  PaymentPayload, PaymentQueryResponse, PaymentScene, QueryPaymentRequest, QueryRefundRequest,
  RefundQueryResponse, RefundRequest, RefundResponse, RefundState, TradeState,
};
