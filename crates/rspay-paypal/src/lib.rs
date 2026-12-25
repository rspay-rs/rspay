//! # rspay-paypal
//!
//! PayPal REST API channel for rspay:
//!
//! - OAuth2 client-credentials token management with automatic refresh
//! - Orders v2: create / detail / update (JSON Patch) / authorize / capture / confirm
//! - Payments v2: authorization, capture, refund details and refund creation
//! - Payouts: batch payout, batch/item details, cancel unclaimed item
//! - Webhooks: create / list / show / update / delete, event lookup and
//!   signature verification through PayPal's verify-webhook-signature API

#![doc(html_root_url = "https://docs.rs/rspay-paypal/0.1.0")]

mod client;
/// Client configuration.
pub mod config;
/// Wire models for PayPal REST APIs.
pub mod models;

pub use client::{PaypalClient, WebhookHeaders, build_batch_payout_body, build_order_body, find_link};
pub use config::{PROD_BASE_URL, PaypalConfig, SANDBOX_BASE_URL};
pub use models::{
  AccessToken, AuthorizationDetail, BatchHeader, BatchPayout, CaptureDetail, Link, Money, OrderDetail, Patch,
  PayoutBatchDetail, PayoutItem, PayoutItemDetail, PaypalError, PaypalErrorDetail, PurchaseUnit,
  RefundDetail, VerifyWebhookResponse, Webhook, WebhookEvent, WebhookEventType,
};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
