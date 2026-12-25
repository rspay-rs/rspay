//! # rspay-apple
//!
//! Apple App Store Server API & notification channel for rspay:
//!
//! - ES256 JWT bearer token generation (PKCS#8 or SEC1 P-256 keys)
//! - App Store Server API: transaction info/history, subscription statuses,
//!   order lookup, refund history, consumption information, notification history
//! - App Store Server Notification v2 JWS decoding with certificate chain
//!   verification against the bundled Apple Root CA - G3; typed notification
//!   request / payload helpers and notification type / subtype constants
//! - Legacy `verifyReceipt` endpoint

#![doc(html_root_url = "https://docs.rs/rspay-apple/0.2.0")]

mod client;
/// Client configuration and bundled Apple Root CA.
pub mod config;
/// ES256 JWT generation and JWS verification.
pub mod jwt;
/// Wire models for App Store Server API responses.
pub mod models;

pub use client::{
  AppleClient, decode_signed_payload, decode_signed_renewal_info, decode_signed_transaction, verify_receipt,
};
pub use config::{APPLE_ROOT_CA_G3_DER, AppleConfig};
pub use jwt::{
  AppleJwtClaims, decode_jws, generate_token, parse_ec_private_key, verify_jws_with_key, verify_jws_with_root,
};
pub use models::{
  AppleEnvironment, AppleError, ConsumptionRequest, LastTransactionItem, LookUpOrderIdResponse,
  NotificationData, NotificationHistoryItem, NotificationHistoryResponse, NotificationV2Payload,
  NotificationV2Request, RefundHistoryResponse, RenewalInfo, SubscriptionGroupItem,
  SubscriptionStatusesResponse, TransactionHistoryResponse, TransactionInfo, TransactionInfoResponse,
  VerifyReceiptRequest, VerifyReceiptResponse, notification_subtypes, notification_types,
};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
