//! Wire models for Stripe REST API objects.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Stripe API error envelope (`{"error": {...}}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StripeErrorResponse {
  /// Error detail.
  #[serde(default)]
  pub error: StripeErrorDetail,
}

/// Error detail inside [`StripeErrorResponse`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StripeErrorDetail {
  /// Error type, e.g. `card_error`, `invalid_request_error`, `api_error`.
  #[serde(default, rename = "type")]
  pub error_type: String,
  /// Programmatic error code, e.g. `resource_missing`, `card_declined`.
  #[serde(default)]
  pub code: Option<String>,
  /// Issuer decline code for card errors.
  #[serde(default)]
  pub decline_code: Option<String>,
  /// Human readable message.
  #[serde(default)]
  pub message: String,
  /// Parameter that caused the error, if any.
  #[serde(default)]
  pub param: Option<String>,
  /// Charge id for card errors.
  #[serde(default)]
  pub charge: Option<String>,
  /// PaymentIntent id related to the error.
  #[serde(default)]
  pub payment_intent: Option<String>,
  /// Documentation URL.
  #[serde(default)]
  pub doc_url: Option<String>,
  /// HTTP status code (not part of the Stripe body).
  #[serde(skip)]
  pub status: u16,
}

/// A list response (`{object: "list", data: [...], has_more, url}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListResponse<T> {
  /// Always `list`.
  #[serde(default)]
  pub object: String,
  /// Items.
  #[serde(default)]
  pub data: Vec<T>,
  /// Whether more items are available.
  #[serde(default)]
  pub has_more: bool,
  /// URL of the list endpoint.
  #[serde(default)]
  pub url: String,
}

/// A Stripe PaymentIntent.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentIntent {
  /// PaymentIntent id (`pi_...`).
  #[serde(default)]
  pub id: String,
  /// Always `payment_intent`.
  #[serde(default)]
  pub object: String,
  /// Amount in the smallest currency unit (cents).
  #[serde(default)]
  pub amount: i64,
  /// Amount that can still be captured.
  #[serde(default)]
  pub amount_capturable: i64,
  /// Amount captured / received.
  #[serde(default)]
  pub amount_received: i64,
  /// Three-letter lower-case ISO currency code.
  #[serde(default)]
  pub currency: String,
  /// Status: `requires_payment_method`, `requires_confirmation`,
  /// `requires_action`, `processing`, `requires_capture`, `canceled`,
  /// `succeeded`.
  #[serde(default)]
  pub status: String,
  /// Client secret used to confirm the PaymentIntent on the client.
  #[serde(default)]
  pub client_secret: Option<String>,
  /// Customer id.
  #[serde(default)]
  pub customer: Option<String>,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Metadata key/value pairs.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Latest charge id.
  #[serde(default)]
  pub latest_charge: Option<String>,
  /// Payment method id.
  #[serde(default)]
  pub payment_method: Option<String>,
  /// Capture method (`automatic` / `manual`).
  #[serde(default)]
  pub capture_method: Option<String>,
  /// Confirmation method (`automatic` / `manual`).
  #[serde(default)]
  pub confirmation_method: Option<String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Cancellation time (unix seconds).
  #[serde(default)]
  pub canceled_at: Option<i64>,
  /// Cancellation reason.
  #[serde(default)]
  pub cancellation_reason: Option<String>,
  /// Receipt email.
  #[serde(default)]
  pub receipt_email: Option<String>,
  /// Whether this is a live-mode object.
  #[serde(default)]
  pub livemode: bool,
  /// Transfer group.
  #[serde(default)]
  pub transfer_group: Option<String>,
  /// Next action required to complete the payment.
  #[serde(default)]
  pub next_action: Option<PaymentIntentNextAction>,
}

/// `next_action` of a [`PaymentIntent`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentIntentNextAction {
  /// Action type, e.g. `redirect_to_url`, `wechat_pay_display_qr_code`,
  /// `alipay_handle_redirect`.
  #[serde(default, rename = "type")]
  pub action_type: String,
  /// Redirect URL details.
  #[serde(default)]
  pub redirect_to_url: Option<RedirectToUrl>,
  /// WeChat Pay display QR code details.
  #[serde(default)]
  pub wechat_pay_display_qr_code: Option<WechatPayDisplayQrCode>,
  /// Alipay redirect details.
  #[serde(default)]
  pub alipay_handle_redirect: Option<AlipayHandleRedirect>,
}

/// `redirect_to_url` next action.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RedirectToUrl {
  /// Redirect URL.
  #[serde(default)]
  pub url: String,
  /// Return URL after redirect.
  #[serde(default)]
  pub return_url: Option<String>,
}

/// `wechat_pay_display_qr_code` next action.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WechatPayDisplayQrCode {
  /// QR code content.
  #[serde(default)]
  pub data: String,
  /// Image URL data (SVG/PNG).
  #[serde(default)]
  pub image_data_url: Option<String>,
  /// Hosted instructions URL.
  #[serde(default)]
  pub hosted_instructions_url: Option<String>,
}

/// `alipay_handle_redirect` next action.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlipayHandleRedirect {
  /// Redirect URL.
  #[serde(default)]
  pub url: String,
  /// Native return URL.
  #[serde(default)]
  pub native_return_url: Option<String>,
  /// Return URL.
  #[serde(default)]
  pub return_url: Option<String>,
}

/// A Stripe Refund.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Refund {
  /// Refund id (`re_...`).
  #[serde(default)]
  pub id: String,
  /// Always `refund`.
  #[serde(default)]
  pub object: String,
  /// Refunded amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Status: `pending`, `requires_action`, `succeeded`, `failed`, `canceled`.
  #[serde(default)]
  pub status: String,
  /// PaymentIntent id.
  #[serde(default)]
  pub payment_intent: Option<String>,
  /// Charge id.
  #[serde(default)]
  pub charge: Option<String>,
  /// Reason (`duplicate`, `fraudulent`, `requested_by_customer`).
  #[serde(default)]
  pub reason: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Receipt number.
  #[serde(default)]
  pub receipt_number: Option<String>,
  /// Failure reason.
  #[serde(default)]
  pub failure_reason: Option<String>,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
}

/// A Stripe Checkout Session.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CheckoutSession {
  /// Session id (`cs_...`).
  #[serde(default)]
  pub id: String,
  /// Always `checkout.session`.
  #[serde(default)]
  pub object: String,
  /// Hosted checkout URL (present for hosted mode).
  #[serde(default)]
  pub url: Option<String>,
  /// Total amount in cents.
  #[serde(default)]
  pub amount_total: Option<i64>,
  /// Subtotal in cents.
  #[serde(default)]
  pub amount_subtotal: Option<i64>,
  /// Currency.
  #[serde(default)]
  pub currency: Option<String>,
  /// Session status: `open`, `complete`, `expired`.
  #[serde(default)]
  pub status: String,
  /// Payment status: `paid`, `unpaid`, `no_payment_required`.
  #[serde(default)]
  pub payment_status: String,
  /// Mode: `payment`, `setup`, `subscription`.
  #[serde(default)]
  pub mode: String,
  /// Merchant reference id (order number).
  #[serde(default)]
  pub client_reference_id: Option<String>,
  /// Customer id.
  #[serde(default)]
  pub customer: Option<String>,
  /// Customer email.
  #[serde(default)]
  pub customer_email: Option<String>,
  /// PaymentIntent id.
  #[serde(default)]
  pub payment_intent: Option<String>,
  /// Subscription id.
  #[serde(default)]
  pub subscription: Option<String>,
  /// Success URL.
  #[serde(default)]
  pub success_url: Option<String>,
  /// Cancel URL.
  #[serde(default)]
  pub cancel_url: Option<String>,
  /// Expiration time (unix seconds).
  #[serde(default)]
  pub expires_at: Option<i64>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
  /// Payment method types.
  #[serde(default)]
  pub payment_method_types: Vec<String>,
}

/// A Stripe SetupIntent.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SetupIntent {
  /// SetupIntent id (`seti_...`).
  #[serde(default)]
  pub id: String,
  /// Always `setup_intent`.
  #[serde(default)]
  pub object: String,
  /// Status: `requires_payment_method`, `requires_confirmation`,
  /// `requires_action`, `processing`, `canceled`, `succeeded`.
  #[serde(default)]
  pub status: String,
  /// Client secret.
  #[serde(default)]
  pub client_secret: Option<String>,
  /// Customer id.
  #[serde(default)]
  pub customer: Option<String>,
  /// Usage (`off_session` / `on_session`).
  #[serde(default)]
  pub usage: String,
  /// Payment method id.
  #[serde(default)]
  pub payment_method: Option<String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Cancellation reason.
  #[serde(default)]
  pub cancellation_reason: Option<String>,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
  /// Next action.
  #[serde(default)]
  pub next_action: Option<Value>,
}

/// A Stripe Customer.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Customer {
  /// Customer id (`cus_...`).
  #[serde(default)]
  pub id: String,
  /// Always `customer`.
  #[serde(default)]
  pub object: String,
  /// Email.
  #[serde(default)]
  pub email: Option<String>,
  /// Name.
  #[serde(default)]
  pub name: Option<String>,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Phone.
  #[serde(default)]
  pub phone: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Balance in cents (negative = credit).
  #[serde(default)]
  pub balance: i64,
  /// Currency.
  #[serde(default)]
  pub currency: Option<String>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
  /// Delinquent flag.
  #[serde(default)]
  pub delinquent: Option<bool>,
  /// Invoice settings.
  #[serde(default)]
  pub invoice_settings: Option<Value>,
  /// Deleted flag (returned by DELETE).
  #[serde(default)]
  pub deleted: Option<bool>,
}

/// A Stripe Event (`/v1/events` and webhook payloads).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Event {
  /// Event id (`evt_...`).
  #[serde(default)]
  pub id: String,
  /// Always `event`.
  #[serde(default)]
  pub object: String,
  /// API version of the event.
  #[serde(default)]
  pub api_version: Option<String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Event type, e.g. `payment_intent.succeeded`.
  #[serde(default, rename = "type")]
  pub event_type: String,
  /// Event data.
  #[serde(default)]
  pub data: EventData,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
  /// Pending webhooks count.
  #[serde(default)]
  pub pending_webhooks: i64,
  /// Request info.
  #[serde(default)]
  pub request: Option<EventRequest>,
  /// Connected account id.
  #[serde(default)]
  pub account: Option<String>,
}

/// `data` of an [`Event`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EventData {
  /// The object that triggered the event.
  #[serde(default)]
  pub object: Value,
  /// Previous attributes (for `*.updated` events).
  #[serde(default)]
  pub previous_attributes: Option<Value>,
}

/// `request` of an [`Event`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EventRequest {
  /// Request id.
  #[serde(default)]
  pub id: Option<String>,
  /// Idempotency key.
  #[serde(default)]
  pub idempotency_key: Option<String>,
}

/// A Stripe Webhook Endpoint.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WebhookEndpoint {
  /// Endpoint id (`we_...`).
  #[serde(default)]
  pub id: String,
  /// Always `webhook_endpoint`.
  #[serde(default)]
  pub object: String,
  /// URL.
  #[serde(default)]
  pub url: String,
  /// Status (`enabled` / `disabled`).
  #[serde(default)]
  pub status: String,
  /// Subscribed event types.
  #[serde(default)]
  pub enabled_events: Vec<String>,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// API version.
  #[serde(default)]
  pub api_version: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Creation time.
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
  /// Signing secret (returned only on creation).
  #[serde(default)]
  pub secret: Option<String>,
  /// Deleted flag (returned by DELETE).
  #[serde(default)]
  pub deleted: Option<bool>,
}

/// A Stripe Payout.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Payout {
  /// Payout id (`po_...`).
  #[serde(default)]
  pub id: String,
  /// Always `payout`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Status: `pending`, `in_transit`, `paid`, `failed`, `canceled`.
  #[serde(default)]
  pub status: String,
  /// Expected arrival date (unix seconds).
  #[serde(default)]
  pub arrival_date: i64,
  /// Method (`standard` / `instant`).
  #[serde(default)]
  pub method: String,
  /// Type (`bank_account` / `card`).
  #[serde(default, rename = "type")]
  pub payout_type: String,
  /// Destination id.
  #[serde(default)]
  pub destination: Option<String>,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Creation time.
  #[serde(default)]
  pub created: i64,
  /// Automatic flag.
  #[serde(default)]
  pub automatic: bool,
  /// Failure message.
  #[serde(default)]
  pub failure_message: Option<String>,
  /// Statement descriptor.
  #[serde(default)]
  pub statement_descriptor: Option<String>,
}

/// A Stripe Balance amount entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BalanceAmount {
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
}

/// A Stripe Balance object.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Balance {
  /// Always `balance`.
  #[serde(default)]
  pub object: String,
  /// Available funds.
  #[serde(default)]
  pub available: Vec<BalanceAmount>,
  /// Pending funds.
  #[serde(default)]
  pub pending: Vec<BalanceAmount>,
  /// Connect reserved funds.
  #[serde(default)]
  pub connect_reserved: Vec<BalanceAmount>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Balance Transaction.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BalanceTransaction {
  /// Transaction id (`txn_...`).
  #[serde(default)]
  pub id: String,
  /// Always `balance_transaction`.
  #[serde(default)]
  pub object: String,
  /// Gross amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Fee in cents.
  #[serde(default)]
  pub fee: i64,
  /// Net amount in cents.
  #[serde(default)]
  pub net: i64,
  /// Status (`available` / `pending`).
  #[serde(default)]
  pub status: String,
  /// Type, e.g. `charge`, `refund`, `payout`.
  #[serde(default, rename = "type")]
  pub transaction_type: String,
  /// Source object id.
  #[serde(default)]
  pub source: Option<String>,
  /// Creation time.
  #[serde(default)]
  pub created: i64,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Exchange rate.
  #[serde(default)]
  pub exchange_rate: Option<f64>,
}

/// A Stripe Product.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Product {
  /// Product id (`prod_...`).
  #[serde(default)]
  pub id: String,
  /// Always `product`.
  #[serde(default)]
  pub object: String,
  /// Name.
  #[serde(default)]
  pub name: String,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Active flag.
  #[serde(default)]
  pub active: bool,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Creation time.
  #[serde(default)]
  pub created: i64,
  /// Images.
  #[serde(default)]
  pub images: Vec<String>,
  /// URL.
  #[serde(default)]
  pub url: Option<String>,
  /// Deleted flag (returned by DELETE).
  #[serde(default)]
  pub deleted: Option<bool>,
}

/// A Stripe Price.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Price {
  /// Price id (`price_...`).
  #[serde(default)]
  pub id: String,
  /// Always `price`.
  #[serde(default)]
  pub object: String,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Unit amount in cents.
  #[serde(default)]
  pub unit_amount: Option<i64>,
  /// Decimal unit amount.
  #[serde(default)]
  pub unit_amount_decimal: Option<String>,
  /// Product id.
  #[serde(default)]
  pub product: Option<String>,
  /// Active flag.
  #[serde(default)]
  pub active: bool,
  /// Type (`one_time` / `recurring`).
  #[serde(default, rename = "type")]
  pub price_type: String,
  /// Nickname.
  #[serde(default)]
  pub nickname: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Creation time.
  #[serde(default)]
  pub created: i64,
  /// Lookup key.
  #[serde(default)]
  pub lookup_key: Option<String>,
  /// Recurring config.
  #[serde(default)]
  pub recurring: Option<Value>,
}

/// A Stripe File object.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StripeFile {
  /// File id (`file_...`).
  #[serde(default)]
  pub id: String,
  /// Always `file`.
  #[serde(default)]
  pub object: String,
  /// Creation time.
  #[serde(default)]
  pub created: i64,
  /// Expiry time (unix seconds).
  #[serde(default)]
  pub expires_at: Option<i64>,
  /// Filename.
  #[serde(default)]
  pub filename: Option<String>,
  /// Purpose (`dispute_evidence`, `report_run` / `finance_report_run`, ...).
  #[serde(default)]
  pub purpose: String,
  /// Size in bytes.
  #[serde(default)]
  pub size: i64,
  /// Title.
  #[serde(default)]
  pub title: Option<String>,
  /// MIME type.
  #[serde(default, rename = "type")]
  pub file_type: Option<String>,
  /// Download URL (use the secret key to fetch the contents).
  #[serde(default)]
  pub url: Option<String>,
}

/// A Stripe Report Run (`/v1/reporting/report_runs`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReportRun {
  /// Report run id (`frr_...`).
  #[serde(default)]
  pub id: String,
  /// Always `reporting.report_run`.
  #[serde(default)]
  pub object: String,
  /// Creation time.
  #[serde(default)]
  pub created: i64,
  /// Error message when `status == "failed"`.
  #[serde(default)]
  pub error: Option<String>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
  /// Parameters used for the run.
  #[serde(default)]
  pub parameters: Value,
  /// Report type id, e.g. `balance_change_from_activity.itemized.7`.
  #[serde(default)]
  pub report_type: String,
  /// Resulting file when `status == "succeeded"`.
  #[serde(default)]
  pub result: Option<StripeFile>,
  /// Status: `pending` or `succeeded` (or `failed`).
  #[serde(default)]
  pub status: String,
  /// Completion time.
  #[serde(default)]
  pub succeeded_at: Option<i64>,
}

/// A Stripe Report Type (`/v1/reporting/report_types`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReportType {
  /// Report type id.
  #[serde(default)]
  pub id: String,
  /// Always `reporting.report_type`.
  #[serde(default)]
  pub object: String,
  /// Display name.
  #[serde(default)]
  pub name: String,
  /// Default columns.
  #[serde(default)]
  pub default_columns: Vec<String>,
  /// Data availability start.
  #[serde(default)]
  pub data_available_start: Option<i64>,
  /// Data availability end.
  #[serde(default)]
  pub data_available_end: Option<i64>,
  /// Last updated time.
  #[serde(default)]
  pub updated: i64,
  /// Version.
  #[serde(default)]
  pub version: Option<i64>,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}
