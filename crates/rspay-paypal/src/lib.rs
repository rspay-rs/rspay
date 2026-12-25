//! # rspay-paypal
//!
//! PayPal REST API channel for rspay:
//!
//! - OAuth2 client-credentials token management with automatic refresh
//! - Orders v2: create / detail / update (JSON Patch) / authorize / capture / confirm
//! - Payments v2: authorization, capture, refund details and refund creation
//! - Payouts: batch payout, batch/item details, cancel unclaimed item
//! - Catalog Products v1: create / list / detail / update
//! - Subscriptions v1: billing plans (create / list / detail / update / activate /
//!   deactivate / update pricing) and subscriptions (create / detail / update / revise /
//!   suspend / cancel / activate / capture / list transactions)
//! - Payment Tokens v3 (vault): setup tokens and payment tokens
//! - Orders v2 tracking: add tracking number and update/cancel a tracker
//! - Invoicing v2: invoices, payments, refunds, templates and QR code generation
//! - Webhooks: create / list / show / update / delete, event lookup,
//!   signature verification through PayPal's verify-webhook-signature API and
//!   typed `verify_webhook_notify` -> `WebhookEvent`

#![doc(html_root_url = "https://docs.rs/rspay-paypal/0.2.0")]

mod client;
/// Client configuration.
pub mod config;
mod invoicing;
/// Wire models for PayPal REST APIs.
pub mod models;
mod subscriptions;
mod tracking;
mod vault;

pub use client::{PaypalClient, WebhookHeaders, build_batch_payout_body, build_order_body, find_link};
pub use config::{PROD_BASE_URL, PaypalConfig, SANDBOX_BASE_URL};
pub use models::{
  AccessToken, AdditionalRecipient, Address, AddressDetails, AmountWithBreakdown, AuthorizationDetail,
  BatchHeader, BatchPayout, BillingCycle, BillingInfo, CaptureDetail, ContactInformation, Customer,
  CycleExecution, DisplayPreference, Frequency, Invoice, InvoiceAttachment, InvoiceConfiguration,
  InvoiceDetail, InvoiceDiscount, InvoiceItem, InvoiceList, InvoiceMetadata, InvoiceNumber, InvoicePayment,
  InvoicePaymentTerm, InvoicePaymentTransaction, InvoicePayments, InvoiceQrCode, InvoiceRefund,
  InvoiceRefundTransaction, InvoiceRefunds, InvoiceSend, InvoiceTemplate, InvoiceTemplateInfo,
  InvoiceTemplateList, InvoiceTemplateSettings, Invoicer, LastPayment, Link, Money, Name, OrderDetail,
  PartialPayment, Patch, PaymentPreferences, PaymentToken, PaymentTokenList, PayoutBatchDetail, PayoutItem,
  PayoutItemDetail, PaypalError, PaypalErrorDetail, PhoneDetail, Plan, PlanDetail, PlanList, PricingScheme,
  Product, ProductList, PurchaseUnit, RecipientInfo, RefundDetail, RevisedPlan, RevisedSubscription,
  SetupToken, ShipItem, ShippingAddress, Subscriber, SubscriptionBillingInfo, SubscriptionDetail,
  SubscriptionTransaction, SubscriptionTransactions, Taxes, TemplateFieldSetting, TrackingRequest,
  UniversalCode, VerifyWebhookResponse, Webhook, WebhookEvent, WebhookEventType,
};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
