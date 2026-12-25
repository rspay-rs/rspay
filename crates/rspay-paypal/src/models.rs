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

// ------------------------------------------------------------------
// Shared party models
// ------------------------------------------------------------------

/// Person or business name (`{"given_name":"John","surname":"Doe"}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Name {
  /// Name prefix (e.g. `Dr`).
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub prefix: String,
  /// Given name.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub given_name: String,
  /// Surname.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub surname: String,
  /// Middle name.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub middle_name: String,
  /// Name suffix.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub suffix: String,
  /// Full name.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub full_name: String,
  /// Alternate full name.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub alternate_full_name: String,
}

/// Postal address.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Address {
  /// Address line 1 (street address).
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub address_line_1: String,
  /// Address line 2 (apartment, suite, unit).
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub address_line_2: String,
  /// Address line 3.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub address_line_3: String,
  /// Structured address details.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub address_details: Option<AddressDetails>,
  /// Admin area 1 (state / province).
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub admin_area_1: String,
  /// Admin area 2 (city).
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub admin_area_2: String,
  /// Admin area 3 (suburb).
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub admin_area_3: String,
  /// Admin area 4 (neighbourhood).
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub admin_area_4: String,
  /// Postal code.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub postal_code: String,
  /// ISO-3166-1 alpha-2 country code.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub country_code: String,
}

/// Structured address details.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AddressDetails {
  /// Building name.
  #[serde(default)]
  pub building_name: String,
  /// Delivery service.
  #[serde(default)]
  pub delivery_service: String,
  /// Street name.
  #[serde(default)]
  pub street_name: String,
  /// Street number.
  #[serde(default)]
  pub street_number: String,
  /// Street type.
  #[serde(default)]
  pub street_type: String,
  /// Sub-building.
  #[serde(default)]
  pub sub_building: String,
}

/// Phone number entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PhoneDetail {
  /// Country code (e.g. `1`).
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub country_code: String,
  /// National number.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub national_number: String,
  /// Extension number.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub extension_number: String,
  /// Phone type (`FAX`, `MOBILE`, `OTHER`, `HOME`).
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub phone_type: String,
}

// ------------------------------------------------------------------
// Catalog products v1
// ------------------------------------------------------------------

/// Catalog product (`POST /v1/catalogs/products` and `GET /v1/catalogs/products/{id}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Product {
  /// Product id.
  #[serde(default)]
  pub id: String,
  /// Product name.
  #[serde(default)]
  pub name: String,
  /// Product description.
  #[serde(default)]
  pub description: String,
  /// Product type (`DIGITAL`, `SERVICE`, `PHYSICAL`).
  #[serde(default, rename = "type")]
  pub product_type: String,
  /// Product category.
  #[serde(default)]
  pub category: String,
  /// Image URL.
  #[serde(default)]
  pub image_url: String,
  /// Home page URL.
  #[serde(default)]
  pub home_url: String,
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

/// Response of `GET /v1/catalogs/products`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProductList {
  /// Total number of products.
  #[serde(default)]
  pub total_items: i64,
  /// Total number of pages.
  #[serde(default)]
  pub total_pages: i64,
  /// Products on this page.
  #[serde(default)]
  pub products: Vec<Product>,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

// ------------------------------------------------------------------
// Subscriptions v1: billing plans
// ------------------------------------------------------------------

/// Billing cycle frequency.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Frequency {
  /// `DAY`, `WEEK`, `MONTH` or `YEAR`.
  #[serde(default)]
  pub interval_unit: String,
  /// Number of intervals between billings.
  #[serde(default)]
  pub interval_count: i64,
}

/// Pricing scheme of a billing cycle.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PricingScheme {
  /// Fixed price.
  #[serde(default)]
  pub fixed_price: Option<Money>,
  /// `ACTIVE`, `INACTIVE` or `CREATED`.
  #[serde(default)]
  pub status: String,
  /// Version number.
  #[serde(default)]
  pub version: i64,
  /// `FIXED` or `TIERED`.
  #[serde(default)]
  pub pricing_model: String,
  /// Pricing tiers for tiered pricing (raw JSON).
  #[serde(default)]
  pub tiers: Vec<Value>,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Update time.
  #[serde(default)]
  pub update_time: String,
}

/// One billing cycle of a plan.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BillingCycle {
  /// Cycle frequency.
  #[serde(default)]
  pub frequency: Option<Frequency>,
  /// `TRIAL`, `REGULAR` or `ONE_TIME`.
  #[serde(default)]
  pub tenure_type: String,
  /// Sequence number (starts at 1).
  #[serde(default)]
  pub sequence: i64,
  /// Total cycles (`0` means infinite).
  #[serde(default)]
  pub total_cycles: i64,
  /// Pricing scheme.
  #[serde(default)]
  pub pricing_scheme: Option<PricingScheme>,
}

/// Payment preferences of a plan.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentPreferences {
  /// Whether to automatically bill the outstanding balance.
  #[serde(default)]
  pub auto_bill_outstanding: bool,
  /// `CONTINUE` or `CANCEL` when the setup fee fails.
  #[serde(default)]
  pub setup_fee_failure_action: String,
  /// Number of failed payments before cancellation.
  #[serde(default)]
  pub payment_failure_threshold: i64,
  /// Setup fee.
  #[serde(default)]
  pub setup_fee: Option<Money>,
}

/// Tax settings of a plan.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Taxes {
  /// Tax percentage.
  #[serde(default)]
  pub percentage: String,
  /// Whether the tax is included in the price.
  #[serde(default)]
  pub inclusive: bool,
}

/// Billing plan summary returned by `GET /v1/billing/plans`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Plan {
  /// Plan id.
  #[serde(default)]
  pub id: String,
  /// Product id.
  #[serde(default)]
  pub product_id: String,
  /// Plan name.
  #[serde(default)]
  pub name: String,
  /// Plan description.
  #[serde(default)]
  pub description: String,
  /// `CREATED`, `ACTIVE` or `INACTIVE`.
  #[serde(default)]
  pub status: String,
  /// `LICENSED` or `METERED`.
  #[serde(default)]
  pub usage_type: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

/// Response of `GET /v1/billing/plans`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlanList {
  /// Plans on this page.
  #[serde(default)]
  pub plans: Vec<Plan>,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
  /// Total number of plans.
  #[serde(default)]
  pub total_items: i64,
  /// Total number of pages.
  #[serde(default)]
  pub total_pages: i64,
}

/// Billing plan details (`POST /v1/billing/plans`, `GET /v1/billing/plans/{id}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlanDetail {
  /// Plan id.
  #[serde(default)]
  pub id: String,
  /// Product id.
  #[serde(default)]
  pub product_id: String,
  /// Plan name.
  #[serde(default)]
  pub name: String,
  /// Plan description.
  #[serde(default)]
  pub description: String,
  /// `CREATED`, `ACTIVE` or `INACTIVE`.
  #[serde(default)]
  pub status: String,
  /// `LICENSED` or `METERED`.
  #[serde(default)]
  pub usage_type: String,
  /// Billing cycles.
  #[serde(default)]
  pub billing_cycles: Vec<BillingCycle>,
  /// Payment preferences.
  #[serde(default)]
  pub payment_preferences: Option<PaymentPreferences>,
  /// Tax settings.
  #[serde(default)]
  pub taxes: Option<Taxes>,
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

// ------------------------------------------------------------------
// Subscriptions v1: subscriptions
// ------------------------------------------------------------------

/// Shipping address of a subscriber.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ShippingAddress {
  /// Recipient name.
  #[serde(default)]
  pub name: Option<Name>,
  /// Address.
  #[serde(default)]
  pub address: Option<Address>,
}

/// Subscriber of a subscription.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Subscriber {
  /// Subscriber name.
  #[serde(default)]
  pub name: Option<Name>,
  /// Subscriber email address.
  #[serde(default)]
  pub email_address: String,
  /// PayPal payer id.
  #[serde(default)]
  pub payer_id: String,
  /// Shipping address.
  #[serde(default)]
  pub shipping_address: Option<ShippingAddress>,
}

/// Progress of one billing cycle.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CycleExecution {
  /// `TRIAL`, `REGULAR` or `ONE_TIME`.
  #[serde(default)]
  pub tenure_type: String,
  /// Cycle sequence.
  #[serde(default)]
  pub sequence: i64,
  /// Completed cycles.
  #[serde(default)]
  pub cycles_completed: i64,
  /// Remaining cycles.
  #[serde(default)]
  pub cycles_remaining: i64,
  /// Total cycles.
  #[serde(default)]
  pub total_cycles: i64,
}

/// Last payment made for a subscription.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LastPayment {
  /// Amount.
  #[serde(default)]
  pub amount: Option<Money>,
  /// Payment time.
  #[serde(default)]
  pub time: String,
}

/// Billing info of a subscription.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubscriptionBillingInfo {
  /// Outstanding balance.
  #[serde(default)]
  pub outstanding_balance: Option<Money>,
  /// Cycle executions.
  #[serde(default)]
  pub cycle_executions: Vec<CycleExecution>,
  /// Last payment.
  #[serde(default)]
  pub last_payment: Option<LastPayment>,
  /// Next billing time.
  #[serde(default)]
  pub next_billing_time: String,
  /// Number of failed payments.
  #[serde(default)]
  pub failed_payments_count: i64,
}

/// Subscription details (`POST /v1/billing/subscriptions`, `GET /v1/billing/subscriptions/{id}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubscriptionDetail {
  /// Subscription id.
  #[serde(default)]
  pub id: String,
  /// `APPROVAL_PENDING`, `APPROVED`, `ACTIVE`, `SUSPENDED`, `CANCELLED` or `EXPIRED`.
  #[serde(default)]
  pub status: String,
  /// Last status update time.
  #[serde(default)]
  pub status_update_time: String,
  /// Plan id.
  #[serde(default)]
  pub plan_id: String,
  /// Whether the plan was overridden for this subscription.
  #[serde(default)]
  pub plan_overridden: bool,
  /// Start time.
  #[serde(default)]
  pub start_time: String,
  /// Quantity of the subscription.
  #[serde(default)]
  pub quantity: String,
  /// Shipping amount.
  #[serde(default)]
  pub shipping_amount: Option<Money>,
  /// Subscriber info.
  #[serde(default)]
  pub subscriber: Option<Subscriber>,
  /// Billing info.
  #[serde(default)]
  pub billing_info: Option<SubscriptionBillingInfo>,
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

/// Plan snapshot returned when revising a subscription.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RevisedPlan {
  /// Billing cycles.
  #[serde(default)]
  pub billing_cycles: Vec<BillingCycle>,
  /// Payment preferences.
  #[serde(default)]
  pub payment_preferences: Option<PaymentPreferences>,
  /// Tax settings.
  #[serde(default)]
  pub taxes: Option<Taxes>,
}

/// Response of `POST /v1/billing/subscriptions/{id}/revise`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RevisedSubscription {
  /// Plan id.
  #[serde(default)]
  pub plan_id: String,
  /// Quantity.
  #[serde(default)]
  pub quantity: String,
  /// Whether the plan was overridden.
  #[serde(default)]
  pub plan_overridden: bool,
  /// Shipping amount.
  #[serde(default)]
  pub shipping_amount: Option<Money>,
  /// Shipping address.
  #[serde(default)]
  pub shipping_address: Option<ShippingAddress>,
  /// Revised plan.
  #[serde(default)]
  pub plan: Option<RevisedPlan>,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

/// Amount breakdown of a subscription transaction.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AmountWithBreakdown {
  /// Gross amount.
  #[serde(default)]
  pub gross_amount: Option<Money>,
  /// PayPal fee.
  #[serde(default)]
  pub fee_amount: Option<Money>,
  /// Net amount.
  #[serde(default)]
  pub net_amount: Option<Money>,
}

/// One transaction of a subscription.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubscriptionTransaction {
  /// Transaction id.
  #[serde(default)]
  pub id: String,
  /// Transaction status.
  #[serde(default)]
  pub status: String,
  /// Payer email.
  #[serde(default)]
  pub payer_email: String,
  /// Payer name.
  #[serde(default)]
  pub payer_name: Option<Name>,
  /// Amount breakdown.
  #[serde(default)]
  pub amount_with_breakdown: Option<AmountWithBreakdown>,
  /// Transaction time.
  #[serde(default)]
  pub time: String,
}

/// Response of `GET /v1/billing/subscriptions/{id}/transactions`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubscriptionTransactions {
  /// Transactions.
  #[serde(default)]
  pub transactions: Vec<SubscriptionTransaction>,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

// ------------------------------------------------------------------
// Payment tokens v3 (vault)
// ------------------------------------------------------------------

/// Vault customer.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Customer {
  /// Customer id.
  #[serde(default)]
  pub id: String,
  /// Customer name.
  #[serde(default)]
  pub name: Option<Name>,
  /// Email address.
  #[serde(default)]
  pub email: String,
  /// Phone numbers.
  #[serde(default)]
  pub phones: Vec<PhoneDetail>,
  /// Company name.
  #[serde(default)]
  pub company: String,
  /// Website URL.
  #[serde(default)]
  pub website_url: String,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

/// Vault payment token.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentToken {
  /// Payment token id.
  #[serde(default)]
  pub id: String,
  /// Payment source (raw JSON; e.g. `card` or `paypal`).
  #[serde(default)]
  pub payment_source: Option<Value>,
  /// Customer.
  #[serde(default)]
  pub customer: Option<Customer>,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

/// Response of `GET /v3/vault/payment-tokens`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentTokenList {
  /// Total number of tokens.
  #[serde(default)]
  pub total_items: i64,
  /// Total number of pages.
  #[serde(default)]
  pub total_pages: i64,
  /// Payment tokens.
  #[serde(default)]
  pub payment_tokens: Vec<PaymentToken>,
  /// Customer.
  #[serde(default)]
  pub customer: Option<Customer>,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

/// Vault setup token.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SetupToken {
  /// Setup token id.
  #[serde(default)]
  pub id: String,
  /// `CREATED`, `APPROVED`, `VAULTED` or `EXPIRED`.
  #[serde(default)]
  pub status: String,
  /// Payment source (raw JSON).
  #[serde(default)]
  pub payment_source: Option<Value>,
  /// Customer.
  #[serde(default)]
  pub customer: Option<Customer>,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

// ------------------------------------------------------------------
// Order tracking v2
// ------------------------------------------------------------------

/// Item shipped in a tracking request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ShipItem {
  /// Item name.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub name: String,
  /// Quantity as a positive integer string (e.g. `"1"`).
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub quantity: String,
  /// SKU.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub sku: String,
  /// Item URL.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub url: String,
  /// Image URL.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub image_url: String,
  /// UPC barcode.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub upc: Option<UniversalCode>,
}

/// UPC barcode (`type` + `code`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UniversalCode {
  /// `UPC-A`, `UPC-B`, `UPC-C`, `UPC-D`, `UPC-E`, `UPC-2` or `UPC-5`.
  #[serde(default, rename = "type", skip_serializing_if = "String::is_empty")]
  pub upc_type: String,
  /// Barcode value.
  #[serde(default, skip_serializing_if = "String::is_empty")]
  pub code: String,
}

/// Request body of `POST /v2/checkout/orders/{id}/track`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackingRequest {
  /// Tracking number.
  pub tracking_number: String,
  /// Carrier code (e.g. `YANWEN`, `USPS`).
  pub carrier: String,
  /// Capture id the shipment belongs to.
  pub capture_id: String,
  /// Carrier name when `carrier` is `OTHER`.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub carrier_name_other: Option<String>,
  /// Whether to notify the payer.
  #[serde(default)]
  pub notify_payer: bool,
  /// Shipped items.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub items: Vec<ShipItem>,
}

// ------------------------------------------------------------------
// Invoicing v2
// ------------------------------------------------------------------

/// Invoice number or id returned by `POST /v2/invoicing/generate-next-invoice-number`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceNumber {
  /// Next invoice number (`fetch_id = false`).
  #[serde(default)]
  pub invoice_number: String,
  /// Invoice id (`fetch_id = true`).
  #[serde(default)]
  pub invoice_id: String,
}

/// Discount applied to an invoice item.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceDiscount {
  /// Discount amount.
  #[serde(default)]
  pub amount: Option<Money>,
  /// Discount percentage.
  #[serde(default)]
  pub percent: String,
}

/// Line item of an invoice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceItem {
  /// Item id.
  #[serde(default)]
  pub id: String,
  /// Item name.
  #[serde(default)]
  pub name: String,
  /// Item description.
  #[serde(default)]
  pub description: String,
  /// Quantity (decimal string, e.g. `"1"`).
  #[serde(default)]
  pub quantity: String,
  /// Unit price.
  #[serde(default)]
  pub unit_amount: Option<Money>,
  /// Tax on the item.
  #[serde(default)]
  pub tax: Option<Money>,
  /// Discount.
  #[serde(default)]
  pub discount: Option<InvoiceDiscount>,
  /// Item date (`YYYY-MM-DD`).
  #[serde(default)]
  pub item_date: String,
  /// SKU.
  #[serde(default)]
  pub sku: String,
  /// Unit of measure (e.g. `HOURS`, `QUANTITY`).
  #[serde(default)]
  pub unit_of_measure: String,
}

/// Attachment metadata of an invoice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceAttachment {
  /// Attachment id.
  #[serde(default)]
  pub id: String,
  /// Content type.
  #[serde(default)]
  pub content_type: String,
  /// Reference URL.
  #[serde(default)]
  pub reference_url: String,
  /// Size in bytes (string).
  #[serde(default)]
  pub size: String,
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
}

/// Payment term of an invoice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoicePaymentTerm {
  /// `DUE_ON_RECEIPT`, `DUE_ON_DATE_SPECIFIED`, `NET_10`, ...
  #[serde(default)]
  pub term_type: String,
  /// Due date (`YYYY-MM-DD`).
  #[serde(default)]
  pub due_date: String,
}

/// Metadata of an invoice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceMetadata {
  /// Creation time.
  #[serde(default)]
  pub create_time: String,
  /// Creator.
  #[serde(default)]
  pub created_by: String,
  /// Last update time.
  #[serde(default)]
  pub last_update_time: String,
  /// Last updater.
  #[serde(default)]
  pub last_updated_by: String,
  /// Cancel time.
  #[serde(default)]
  pub cancel_time: String,
  /// Canceller.
  #[serde(default)]
  pub cancelled_by: String,
  /// Creation flow.
  #[serde(default)]
  pub created_by_flow: String,
  /// First sent time.
  #[serde(default)]
  pub first_sent_time: String,
  /// Invoicer view URL.
  #[serde(default)]
  pub invoicer_view_url: String,
  /// Last sender.
  #[serde(default)]
  pub last_sent_by: String,
  /// Last sent time.
  #[serde(default)]
  pub last_sent_time: String,
  /// Recipient view URL.
  #[serde(default)]
  pub recipient_view_url: String,
}

/// Invoice detail block (`detail`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceDetail {
  /// Invoice number.
  #[serde(default)]
  pub invoice_number: String,
  /// Reference (PO number, etc.).
  #[serde(default)]
  pub reference: String,
  /// Terms and conditions.
  #[serde(default)]
  pub terms_and_conditions: String,
  /// Invoice date (`YYYY-MM-DD`).
  #[serde(default)]
  pub invoice_date: String,
  /// ISO-4217 currency code.
  #[serde(default)]
  pub currency_code: String,
  /// Note shown to the recipient.
  #[serde(default)]
  pub note: String,
  /// Payment term label.
  #[serde(default)]
  pub term: String,
  /// Memo for the recipient.
  #[serde(default)]
  pub memo: String,
  /// Attachments.
  #[serde(default)]
  pub attachments: Vec<InvoiceAttachment>,
  /// Payment term.
  #[serde(default)]
  pub payment_term: Option<InvoicePaymentTerm>,
  /// Metadata.
  #[serde(default)]
  pub metadata: Option<InvoiceMetadata>,
}

/// Partial payment settings of an invoice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PartialPayment {
  /// Whether partial payments are allowed.
  #[serde(default)]
  pub allow_partial_payment: bool,
  /// Minimum amount due for a partial payment.
  #[serde(default)]
  pub minimum_amount_due: Option<Money>,
}

/// Invoice configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceConfiguration {
  /// Whether tipping is allowed.
  #[serde(default)]
  pub allow_tip: bool,
  /// Partial payment settings.
  #[serde(default)]
  pub partial_payment: Option<PartialPayment>,
  /// Whether tax is calculated after discount.
  #[serde(default)]
  pub tax_calculated_after_discount: bool,
  /// Whether tax is included in prices.
  #[serde(default)]
  pub tax_inclusive: bool,
  /// Template id.
  #[serde(default)]
  pub template_id: String,
}

/// Invoicer of an invoice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Invoicer {
  /// Invoicer name.
  #[serde(default)]
  pub name: Option<Name>,
  /// Invoicer address.
  #[serde(default)]
  pub address: Option<Address>,
  /// Email address.
  #[serde(default)]
  pub email_address: String,
  /// Phone numbers.
  #[serde(default)]
  pub phones: Vec<PhoneDetail>,
  /// Website.
  #[serde(default)]
  pub website: String,
  /// Tax id.
  #[serde(default)]
  pub tax_id: String,
  /// Logo URL.
  #[serde(default)]
  pub logo_url: String,
  /// Additional notes.
  #[serde(default)]
  pub additional_notes: String,
}

/// Additional recipient (cc) of an invoice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdditionalRecipient {
  /// Email address.
  #[serde(default)]
  pub email_address: String,
  /// Name.
  #[serde(default)]
  pub name: Option<Name>,
  /// Address.
  #[serde(default)]
  pub address: Option<Address>,
  /// Phone numbers.
  #[serde(default)]
  pub phones: Vec<PhoneDetail>,
}

/// Contact information (shipping info).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ContactInformation {
  /// Business name.
  #[serde(default)]
  pub business_name: String,
  /// Contact name.
  #[serde(default)]
  pub name: Option<Name>,
  /// Contact address.
  #[serde(default)]
  pub address: Option<Address>,
}

/// Billing info of a recipient.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BillingInfo {
  /// Recipient name.
  #[serde(default)]
  pub name: Option<Name>,
  /// Recipient address.
  #[serde(default)]
  pub address: Option<Address>,
  /// Additional info.
  #[serde(default)]
  pub additional_info: String,
  /// Email address.
  #[serde(default)]
  pub email_address: String,
  /// Language.
  #[serde(default)]
  pub language: String,
  /// Phone numbers.
  #[serde(default)]
  pub phones: Vec<PhoneDetail>,
}

/// Primary recipient of an invoice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RecipientInfo {
  /// Billing info.
  #[serde(default)]
  pub billing_info: Option<BillingInfo>,
  /// Shipping info.
  #[serde(default)]
  pub shipping_info: Option<ContactInformation>,
}

/// One payment transaction recorded on an invoice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoicePaymentTransaction {
  /// Payment method (`CASH`, `CHECK`, `BANK_TRANSFER`, `PAYPAL`, ...).
  #[serde(default)]
  pub method: String,
  /// Amount.
  #[serde(default)]
  pub amount: Option<Money>,
  /// Note.
  #[serde(default)]
  pub note: String,
  /// Payment date.
  #[serde(default)]
  pub payment_date: String,
  /// Payment id.
  #[serde(default)]
  pub payment_id: String,
  /// `RECEIVED` or `SENT`.
  #[serde(default, rename = "type")]
  pub payment_type: String,
  /// Shipping info.
  #[serde(default)]
  pub shipping_info: Option<ContactInformation>,
}

/// Payments recorded on an invoice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoicePayments {
  /// Paid amount.
  #[serde(default)]
  pub paid_amount: Option<Money>,
  /// Transactions.
  #[serde(default)]
  pub transactions: Vec<InvoicePaymentTransaction>,
}

/// One refund transaction recorded on an invoice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceRefundTransaction {
  /// Refund method.
  #[serde(default)]
  pub method: String,
  /// Amount.
  #[serde(default)]
  pub amount: Option<Money>,
  /// Refund date.
  #[serde(default)]
  pub refund_date: String,
  /// Refund id.
  #[serde(default)]
  pub refund_id: String,
  /// `RECEIVED` or `SENT`.
  #[serde(default, rename = "type")]
  pub refund_type: String,
}

/// Refunds recorded on an invoice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceRefunds {
  /// Refund amount.
  #[serde(default)]
  pub refund_amount: Option<Money>,
  /// Transactions.
  #[serde(default)]
  pub transactions: Vec<InvoiceRefundTransaction>,
}

/// Invoice resource (`POST /v2/invoicing/invoices`, `GET /v2/invoicing/invoices/{id}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Invoice {
  /// Invoice id.
  #[serde(default)]
  pub id: String,
  /// Parent invoice id.
  #[serde(default)]
  pub parent_id: String,
  /// `DRAFT`, `SENT`, `SCHEDULED`, `PAID`, `MARKED_AS_PAID`, `CANCELLED`, `REFUNDED`, `PARTIALLY_PAID`, ...
  #[serde(default)]
  pub status: String,
  /// Invoice detail.
  #[serde(default)]
  pub detail: Option<InvoiceDetail>,
  /// Invoicer.
  #[serde(default)]
  pub invoicer: Option<Invoicer>,
  /// Total amount.
  #[serde(default)]
  pub amount: Option<Money>,
  /// Due amount.
  #[serde(default)]
  pub due_amount: Option<Money>,
  /// Additional recipients.
  #[serde(default)]
  pub additional_recipients: Vec<AdditionalRecipient>,
  /// Configuration.
  #[serde(default)]
  pub configuration: Option<InvoiceConfiguration>,
  /// Gratuity.
  #[serde(default)]
  pub gratuity: Option<Money>,
  /// Line items.
  #[serde(default)]
  pub items: Vec<InvoiceItem>,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
  /// Payments.
  #[serde(default)]
  pub payments: Vec<InvoicePayments>,
  /// Primary recipients.
  #[serde(default)]
  pub primary_recipients: Vec<RecipientInfo>,
  /// Refunds.
  #[serde(default)]
  pub refunds: Vec<InvoiceRefunds>,
}

/// Response of `GET /v2/invoicing/invoices` and `POST /v2/invoicing/search-invoices`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceList {
  /// Total number of invoices.
  #[serde(default)]
  pub total_items: i64,
  /// Total number of pages.
  #[serde(default)]
  pub total_pages: i64,
  /// Invoices on this page.
  #[serde(default)]
  pub items: Vec<Invoice>,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

/// Response of `POST /v2/invoicing/invoices/{id}/payments`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoicePayment {
  /// Payment id.
  #[serde(default)]
  pub payment_id: String,
}

/// Response of `POST /v2/invoicing/invoices/{id}/refunds`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceRefund {
  /// Refund id.
  #[serde(default)]
  pub refund_id: String,
}

/// Response of `POST /v2/invoicing/invoices/{id}/send`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceSend {
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
}

/// QR code image returned by `POST /v2/invoicing/invoices/{id}/generate-qr-code`.
#[derive(Debug, Clone, Default)]
pub struct InvoiceQrCode {
  /// PNG image bytes extracted from the multipart response.
  pub image: Vec<u8>,
  /// Base64-encoded PNG image (ready for an `<img src="data:image/png;base64,...">`).
  pub base64: String,
}

/// Display preference of a template field.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DisplayPreference {
  /// Whether the field is hidden.
  #[serde(default)]
  pub hidden: bool,
}

/// One field setting of an invoice template.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TemplateFieldSetting {
  /// Field name.
  #[serde(default)]
  pub field_name: String,
  /// Display preference.
  #[serde(default)]
  pub display_preference: Option<DisplayPreference>,
}

/// Settings of an invoice template.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceTemplateSettings {
  /// Item settings.
  #[serde(default)]
  pub template_item_settings: Vec<TemplateFieldSetting>,
  /// Subtotal settings.
  #[serde(default)]
  pub template_subtotal_settings: Vec<TemplateFieldSetting>,
}

/// Invoice payload embedded in a template.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceTemplateInfo {
  /// Additional recipients.
  #[serde(default)]
  pub additional_recipients: Vec<AdditionalRecipient>,
  /// Total amount.
  #[serde(default)]
  pub amount: Option<Money>,
  /// Configuration.
  #[serde(default)]
  pub configuration: Option<InvoiceConfiguration>,
  /// Invoice detail.
  #[serde(default)]
  pub detail: Option<InvoiceDetail>,
  /// Due amount.
  #[serde(default)]
  pub due_amount: Option<Money>,
  /// Invoicer.
  #[serde(default)]
  pub invoicer: Option<Invoicer>,
  /// Line items.
  #[serde(default)]
  pub items: Vec<InvoiceItem>,
  /// Primary recipients.
  #[serde(default)]
  pub primary_recipients: Vec<RecipientInfo>,
}

/// Invoice template.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceTemplate {
  /// Template id.
  #[serde(default)]
  pub id: String,
  /// Template name.
  #[serde(default)]
  pub name: String,
  /// Whether this is the default template.
  #[serde(default)]
  pub default_template: bool,
  /// Whether this is a standard template.
  #[serde(default)]
  pub standard_template: bool,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
  /// Template settings.
  #[serde(default)]
  pub settings: Option<InvoiceTemplateSettings>,
  /// Template invoice info.
  #[serde(default)]
  pub template_info: Option<InvoiceTemplateInfo>,
  /// Unit of measure.
  #[serde(default)]
  pub unit_of_measure: String,
}

/// Response of `GET /v2/invoicing/templates`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceTemplateList {
  /// Invoicer addresses.
  #[serde(default)]
  pub addresses: Vec<Address>,
  /// Invoicer emails.
  #[serde(default)]
  pub emails: String,
  /// HATEOAS links.
  #[serde(default)]
  pub links: Vec<Link>,
  /// Invoicer phones.
  #[serde(default)]
  pub phones: Vec<PhoneDetail>,
  /// Templates.
  #[serde(default)]
  pub templates: Vec<InvoiceTemplate>,
}
