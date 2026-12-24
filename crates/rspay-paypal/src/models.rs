//! Wire models for PayPal REST APIs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// OAuth2 access token response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccessToken {
  /// Granted scopes.
  #[serde(default)]
  pub scope: String,
  /// Bearer token.
  #[serde(default)]
  pub access_token: String,
  /// Token type (`Bearer`).
  #[serde(default)]
  pub token_type: String,
  /// App id.
  #[serde(default)]
  pub app_id: String,
  /// Lifetime in seconds.
  #[serde(default)]
  pub expires_in: i64,
  /// Nonce.
  #[serde(default)]
  pub nonce: String,
}

/// PayPal error payload (`name`, `message`, `debug_id`, `details`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaypalError {
  /// Error name, e.g. `INVALID_REQUEST`.
  #[serde(default)]
  pub name: String,
  /// Error message.
  #[serde(default)]
  pub message: String,
  /// Debug id.
  #[serde(default)]
  pub debug_id: String,
  /// Error details.
  #[serde(default)]
  pub details: Vec<PaypalErrorDetail>,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

/// One entry in `PaypalError.details`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaypalErrorDetail {
  /// Issue code.
  #[serde(default)]
  pub issue: String,
  /// Field name.
  #[serde(default)]
  pub field: String,
  /// Field value.
  #[serde(default)]
  pub value: String,
  /// Description.
  #[serde(default)]
  pub description: String,
  /// Location.
  #[serde(default)]
  pub location: String,
}

/// HATEOAS link.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Link {
  /// Target URL.
  #[serde(default)]
  pub href: String,
  /// Relation name (`approve`, `capture`, `self`, ...).
  #[serde(default)]
  pub rel: String,
  /// HTTP method.
  #[serde(default)]
  pub method: String,
}

/// JSON Patch operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Patch {
  /// `add`, `remove`, `replace`, `move`, `copy` or `test`.
  pub op: String,
  /// JSON pointer path.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub path: Option<String>,
  /// Value to apply.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub value: Option<Value>,
  /// Source path for `move` / `copy`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub from: Option<String>,
}

impl Patch {
  /// Create a `replace` patch.
  pub fn replace(path: impl Into<String>, value: Value) -> Self {
    Self {
      op: "replace".to_string(),
      path: Some(path.into()),
      value: Some(value),
      from: None,
    }
  }

  /// Create an `add` patch.
  pub fn add(path: impl Into<String>, value: Value) -> Self {
    Self {
      op: "add".to_string(),
      path: Some(path.into()),
      value: Some(value),
      from: None,
    }
  }

  /// Create a `remove` patch.
  pub fn remove(path: impl Into<String>) -> Self {
    Self {
      op: "remove".to_string(),
      path: Some(path.into()),
      value: None,
      from: None,
    }
  }
}

/// Monetary amount as PayPal expects it (`{"currency_code":"USD","value":"8.00"}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Money {
  /// ISO-4217 currency code.
  #[serde(default)]
  pub currency_code: String,
  /// Decimal amount string.
  #[serde(default)]
  pub value: String,
}

/// A purchase unit in an order.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PurchaseUnit {
  /// PayPal purchase unit id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub id: Option<String>,
  /// Merchant reference id (e.g. `default`).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub reference_id: Option<String>,
  /// Amount.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub amount: Option<Money>,
  /// Payee.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub payee: Option<Value>,
  /// Description shown to the payer.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub description: Option<String>,
  /// Merchant custom id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub custom_id: Option<String>,
  /// Merchant invoice id.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub invoice_id: Option<String>,
  /// Line items.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub items: Option<Vec<Value>>,
  /// Payment records (authorizations / captures / refunds).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub payments: Option<Value>,
  /// Shipping info.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub shipping: Option<Value>,
}

/// Order detail returned by the Orders v2 API.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderDetail {
  /// PayPal order id.
  #[serde(default)]
  pub id: String,
  /// Status: `CREATED`, `SAVED`, `APPROVED`, `VOIDED`, `COMPLETED`, `PAYER_ACTION_REQUIRED`.
  #[serde(default)]
  pub status: String,
  /// Intent (`CAPTURE` / `AUTHORIZE`).
  #[serde(default)]
  pub intent: String,
  /// Payment source.
  #[serde(default)]
  pub payment_source: Option<Value>,
  /// Payer.
  #[serde(default)]
  pub payer: Option<Value>,
  /// Purchase units.
  #[serde(default)]
  pub purchase_units: Vec<PurchaseUnit>,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
}

impl OrderDetail {
  /// Find a link by relation name (e.g. `approve`, `capture`, `self`).
  pub fn link(&self, rel: &str) -> Option<&Link> {
    self.links.iter().find(|link| link.rel == rel)
  }
}

/// Payment authorization details (`GET /v2/payments/authorizations/{id}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuthorizationDetail {
  /// Authorization id.
  #[serde(default)]
  pub id: String,
  /// Status (`CREATED`, `CAPTURED`, `DENIED`, `EXPIRED`, `VOIDED`, `PENDING`).
  #[serde(default)]
  pub status: String,
  /// Amount.
  #[serde(default)]
  pub amount: Option<Money>,
  /// Invoice id.
  #[serde(default)]
  pub invoice_id: String,
  /// Custom id.
  #[serde(default)]
  pub custom_id: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

/// Capture details (`GET /v2/payments/captures/{id}` and order capture).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CaptureDetail {
  /// Capture id.
  #[serde(default)]
  pub id: String,
  /// Status (`COMPLETED`, `DECLINED`, `PARTIALLY_REFUNDED`, `PENDING`, `REFUNDED`, `FAILED`).
  #[serde(default)]
  pub status: String,
  /// Amount.
  #[serde(default)]
  pub amount: Option<Money>,
  /// Invoice id.
  #[serde(default)]
  pub invoice_id: String,
  /// Custom id.
  #[serde(default)]
  pub custom_id: String,
  /// Final capture flag.
  #[serde(default)]
  pub final_capture: bool,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

/// Refund details (`POST /v2/payments/captures/{id}/refund`, `GET /v2/payments/refunds/{id}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundDetail {
  /// Refund id.
  #[serde(default)]
  pub id: String,
  /// Status (`CANCELLED`, `PENDING`, `COMPLETED`).
  #[serde(default)]
  pub status: String,
  /// Refunded amount.
  #[serde(default)]
  pub amount: Option<Money>,
  /// Invoice id.
  #[serde(default)]
  pub invoice_id: String,
  /// Note to payer.
  #[serde(default)]
  pub note_to_payer: String,
  /// Seller payable breakdown.
  #[serde(default)]
  pub seller_payable_breakdown: Option<Value>,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

/// Batch payout header.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BatchHeader {
  /// PayPal payout batch id.
  #[serde(default)]
  pub payout_batch_id: String,
  /// Batch status (`CREATED`, `PENDING`, `PROCESSING`, `SUCCESS`, `DENIED`).
  #[serde(default)]
  pub batch_status: String,
  /// Time created.
  #[serde(default)]
  pub time_created: String,
  /// Time completed.
  #[serde(default)]
  pub time_completed: String,
  /// Sender batch id.
  #[serde(default)]
  pub sender_batch_id: String,
  /// Sender email.
  #[serde(default)]
  pub email_subject: String,
  /// Sender email message.
  #[serde(default)]
  pub email_message: String,
  /// Number of items.
  #[serde(default)]
  pub items: Vec<PayoutItem>,
}

/// A payout item.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayoutItem {
  /// Recipient type (`EMAIL`, `PHONE`, `PAYPAL_ID`).
  #[serde(default)]
  pub recipient_type: String,
  /// Recipient value.
  #[serde(default)]
  pub receiver: String,
  /// Amount.
  #[serde(default)]
  pub amount: Option<Money>,
  /// Note to recipient.
  #[serde(default)]
  pub note: String,
  /// Sender item id.
  #[serde(default)]
  pub sender_item_id: String,
}

/// Response of `POST /v1/payments/payouts`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BatchPayout {
  /// Batch header.
  #[serde(default)]
  pub batch_header: Option<BatchHeader>,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

/// Response of `GET /v1/payments/payouts/{id}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayoutBatchDetail {
  /// Batch header.
  #[serde(default)]
  pub batch_header: Option<BatchHeader>,
  /// Payout items.
  #[serde(default)]
  pub items: Vec<Value>,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
  /// Total items.
  #[serde(default)]
  pub total_items: i64,
  /// Total pages.
  #[serde(default)]
  pub total_pages: i64,
}

/// Payout item detail.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayoutItemDetail {
  /// Activity id.
  #[serde(default)]
  pub activity_id: String,
  /// Batch id.
  #[serde(default)]
  pub payout_batch_id: String,
  /// Payout item.
  #[serde(default)]
  pub payout_item: Option<Value>,
  /// Payout item fee.
  #[serde(default)]
  pub payout_item_fee: Option<Money>,
  /// Payout item id.
  #[serde(default)]
  pub payout_item_id: String,
  /// Sender batch id.
  #[serde(default)]
  pub sender_batch_id: String,
  /// Time processed.
  #[serde(default)]
  pub time_processed: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction_id: String,
  /// Transaction status.
  #[serde(default)]
  pub transaction_status: String,
  /// Errors.
  #[serde(default)]
  pub errors: Option<Value>,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

/// Webhook resource.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Webhook {
  /// Webhook id.
  #[serde(default)]
  pub id: String,
  /// Webhook URL.
  #[serde(default)]
  pub url: String,
  /// Subscribed event types.
  #[serde(default)]
  pub event_types: Vec<WebhookEventType>,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

/// Webhook event type entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WebhookEventType {
  /// Event type name, e.g. `PAYMENT.CAPTURE.COMPLETED`.
  #[serde(default)]
  pub name: String,
  /// Status.
  #[serde(default)]
  pub status: String,
}

/// Webhook event payload.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WebhookEvent {
  /// Event id.
  #[serde(default)]
  pub id: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Resource type.
  #[serde(default)]
  pub resource_type: String,
  /// Event type, e.g. `CHECKOUT.ORDER.APPROVED`, `PAYMENT.CAPTURE.COMPLETED`.
  #[serde(default)]
  pub event_type: String,
  /// Resource.
  #[serde(default)]
  pub resource: Value,
  /// Summary.
  #[serde(default)]
  pub summary: String,
  /// Links.
  #[serde(default)]
  pub links: Vec<Link>,
}

/// Response of `POST /v1/notifications/verify-webhook-signature`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VerifyWebhookResponse {
  /// `SUCCESS` or `FAILURE`.
  #[serde(default)]
  pub verification_status: String,
}
