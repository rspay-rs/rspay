//! # rspay-stripe
//!
//! Stripe payment channel for rspay:
//!
//! - Form-encoded REST API (`application/x-www-form-urlencoded`) with HTTP Basic
//!   secret-key authentication and the `Stripe-Version` header
//! - PaymentIntents: create / retrieve / confirm / capture / cancel / search /
//!   list, with `Idempotency-Key` support and optional network retries
//! - Checkout Sessions: create / retrieve / expire / list / line items
//! - Refunds: create / retrieve / list / cancel
//! - SetupIntents, Customers, Events, Webhook Endpoints
//! - Payouts, Balance, Balance Transactions, Products and Prices
//! - Billing: Subscriptions (create / retrieve / update / cancel / pause / resume /
//!   list / search / items) and Invoices (create / retrieve / update / delete /
//!   finalize / pay / void / send / mark uncollectible / list / search / lines)
//! - Connect: connected accounts, account / login links, transfers, transfer
//!   reversals and application fee refunds
//! - Payment Links, Payment Methods (create / attach / detach / list) and the
//!   Billing Portal (sessions + configurations)
//! - Charges, Disputes (evidence submission / closing) and Files (multipart
//!   upload / retrieve / list)
//! - Tax: calculations, transactions (create / reverse), rates, settings and
//!   registrations
//! - Credit Notes (create / preview / update / void / lines) and Quotes
//!   (create / finalize / accept / cancel / PDF / line items)
//! - Radar (early fraud warnings, value lists / items), Mandates and Payment
//!   Method Configurations
//! - Terminal: locations, configurations, connection tokens, onboarding links,
//!   readers and reader actions (process / confirm / refund / display)
//! - Billing usage: meters, meter events / adjustments, usage alerts and
//!   credit grants / credit balance
//! - Issuing: cardholders, cards, authorizations (approve / decline), disputes,
//!   transactions and network tokens
//! - Treasury: financial accounts (and features), transactions / entries,
//!   outbound payments / transfers, inbound transfers, received credits / debits
//!   and credit / debit reversals
//! - Reporting report runs and authenticated file downloads (`BillChannel`)
//! - Webhook signature verification (`Stripe-Signature`, HMAC-SHA256 over
//!   `{timestamp}.{raw_body}`) with timestamp tolerance and secret rotation
//! - Unified `PaymentChannel` and `BillChannel` implementations

#![doc(html_root_url = "https://docs.rs/rspay-stripe/0.2.0")]

/// Stripe Billing: subscriptions and invoices.
pub mod billing;
/// Stripe Billing Portal: customer portal sessions and configurations.
pub mod billing_portal;
/// Stripe Charges and charge-level refunds.
pub mod charges;
mod client;
/// Client configuration.
pub mod config;
/// Stripe Connect: connected accounts, transfers, reversals and application fees.
pub mod connect;
/// Stripe Billing Credit Grants and credit balance.
pub mod credit_grants;
/// Stripe Credit Notes.
pub mod credit_notes;
/// Stripe Disputes (chargebacks) and evidence submission.
pub mod disputes;
/// Stripe Files: multipart uploads and file metadata.
pub mod files;
/// Stripe bracketed form encoding.
pub mod form;
/// Stripe Issuing: cardholders, cards, authorizations, disputes, transactions and tokens.
pub mod issuing;
/// Stripe Mandates.
pub mod mandates;
/// Stripe Billing Meters, meter events and usage alerts.
pub mod meters;
/// Wire models for Stripe REST API objects.
pub mod models;
/// Stripe Payment Links: shareable hosted checkout URLs.
pub mod payment_links;
/// Stripe Payment Method Configurations.
pub mod payment_method_configurations;
/// Stripe Payment Methods: saved cards and payment instruments.
pub mod payment_methods;
/// Stripe Quotes.
pub mod quotes;
/// Stripe Radar: early fraud warnings, value lists and items.
pub mod radar;
/// Stripe Tax: calculations, transactions, rates, settings and registrations.
pub mod tax;
/// Stripe Terminal: locations, readers, configurations and reader actions.
pub mod terminal;
/// Stripe Treasury: financial accounts, money movement and ledger entries.
pub mod treasury;
/// Stripe webhook signature verification.
pub mod webhook;

pub use billing::{
  Invoice, InvoiceLineItem, InvoiceLineList, InvoiceLinePeriod, Subscription,
  SubscriptionCancellationDetails, SubscriptionItem, SubscriptionItemList, invoice_amount,
};
pub use client::StripeClient;
pub use config::{FILES_BASE_URL, PROD_BASE_URL, STRIPE_API_VERSION, StripeConfig};
pub use connect::{Account, AccountLink, ApplicationFee, FeeRefund, LoginLink, Transfer, TransferReversal};
pub use form::{FormField, encode_fields, fields_map, flatten_value, merge_extra};
pub use models::*;
pub use payment_links::{PaymentLink, PaymentLinkLineItem};
pub use payment_method_configurations::PaymentMethodConfiguration;
pub use payment_methods::{PaymentMethod, PaymentMethodBillingDetails, PaymentMethodCard};
pub use quotes::{Quote, QuoteLineItem};
pub use radar::{EarlyFraudWarning, ValueList, ValueListItem};
pub use tax::{
  TaxCalculation, TaxCalculationLineItem, TaxRate, TaxRegistration, TaxSettings, TaxTransaction,
  TaxTransactionLineItem,
};
pub use terminal::{
  ConnectionToken, OnboardingLink, TerminalConfiguration, TerminalLocation, TerminalReader,
};
pub use treasury::{
  TreasuryCreditReversal, TreasuryDebitReversal, TreasuryFinancialAccount, TreasuryInboundTransfer,
  TreasuryOutboundPayment, TreasuryOutboundTransfer, TreasuryReceivedCredit, TreasuryReceivedDebit,
  TreasuryTransaction, TreasuryTransactionEntry,
};
pub use webhook::{
  DEFAULT_TOLERANCE_SECONDS, SignatureHeader, compute_signature, parse_signature_header, sign_payload,
  verify_webhook_signature,
};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}
