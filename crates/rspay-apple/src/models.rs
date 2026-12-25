//! Wire models for the Apple App Store Server API and legacy receipt
//! verification endpoint.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::client::{decode_signed_renewal_info, decode_signed_transaction};
use rspay_core::{Error, Result};

/// Apple API error payload (`errorCode` / `errorMessage`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppleError {
  /// Numeric Apple error code.
  #[serde(default, rename = "errorCode")]
  pub error_code: i64,
  /// Human readable error message.
  #[serde(default, rename = "errorMessage")]
  pub error_message: String,
}

/// Response of `GET /inApps/v1/transactions/{transactionId}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransactionInfoResponse {
  /// JWS signed transaction payload.
  #[serde(default, rename = "signedTransactionInfo")]
  pub signed_transaction_info: String,
  /// Apple error, if any.
  #[serde(flatten)]
  pub error: AppleError,
}

/// Response of `GET /inApps/v1/history/{transactionId}` and v2 history.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransactionHistoryResponse {
  /// App Apple id.
  #[serde(default, rename = "appAppleId")]
  pub app_apple_id: i64,
  /// Bundle id.
  #[serde(default, rename = "bundleId")]
  pub bundle_id: String,
  /// Environment (`Sandbox` / `Production`).
  #[serde(default)]
  pub environment: String,
  /// Whether more pages are available.
  #[serde(default, rename = "hasMore")]
  pub has_more: bool,
  /// Revision token for pagination.
  #[serde(default)]
  pub revision: String,
  /// JWS signed transactions.
  #[serde(default, rename = "signedTransactions")]
  pub signed_transactions: Vec<String>,
  /// Apple error, if any.
  #[serde(flatten)]
  pub error: AppleError,
}

/// Response of `GET /inApps/v1/subscriptions/{transactionId}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubscriptionStatusesResponse {
  /// App Apple id.
  #[serde(default, rename = "appAppleId")]
  pub app_apple_id: i64,
  /// Bundle id.
  #[serde(default, rename = "bundleId")]
  pub bundle_id: String,
  /// Environment.
  #[serde(default)]
  pub environment: String,
  /// Subscription group statuses.
  #[serde(default)]
  pub data: Vec<SubscriptionGroupItem>,
  /// Apple error, if any.
  #[serde(flatten)]
  pub error: AppleError,
}

/// One subscription group in the statuses response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubscriptionGroupItem {
  /// Subscription group identifier.
  #[serde(default, rename = "subscriptionGroupIdentifier")]
  pub subscription_group_identifier: String,
  /// Last transactions in the group.
  #[serde(default, rename = "lastTransactions")]
  pub last_transactions: Vec<LastTransactionItem>,
}

/// The last transaction of a subscription.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LastTransactionItem {
  /// Original transaction id.
  #[serde(default, rename = "originalTransactionId")]
  pub original_transaction_id: String,
  /// Status code (1 active, 2 expired, ...).
  #[serde(default)]
  pub status: i64,
  /// JWS signed renewal info.
  #[serde(default, rename = "signedRenewalInfo")]
  pub signed_renewal_info: String,
  /// JWS signed transaction info.
  #[serde(default, rename = "signedTransactionInfo")]
  pub signed_transaction_info: String,
}

/// Response of `GET /inApps/v1/lookup/{orderId}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LookUpOrderIdResponse {
  /// Status (`0` valid, `1` invalid).
  #[serde(default)]
  pub status: i64,
  /// JWS signed transactions.
  #[serde(default, rename = "signedTransactions")]
  pub signed_transactions: Vec<String>,
  /// Apple error, if any.
  #[serde(flatten)]
  pub error: AppleError,
}

/// Response of `GET /inApps/v2/refund/lookup/{transactionId}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RefundHistoryResponse {
  /// Whether more pages are available.
  #[serde(default, rename = "hasMore")]
  pub has_more: bool,
  /// Revision token.
  #[serde(default)]
  pub revision: String,
  /// JWS signed transactions.
  #[serde(default, rename = "signedTransactions")]
  pub signed_transactions: Vec<String>,
  /// Apple error, if any.
  #[serde(flatten)]
  pub error: AppleError,
}

/// Response of `POST /inApps/v1/notifications/history`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotificationHistoryResponse {
  /// Whether more pages are available.
  #[serde(default, rename = "hasMore")]
  pub has_more: bool,
  /// Pagination token.
  #[serde(default, rename = "paginationToken")]
  pub pagination_token: String,
  /// Notification history items.
  #[serde(default, rename = "notificationHistory")]
  pub notification_history: Vec<NotificationHistoryItem>,
  /// Apple error, if any.
  #[serde(flatten)]
  pub error: AppleError,
}

/// One notification history item.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotificationHistoryItem {
  /// Delivery attempts.
  #[serde(default, rename = "sendAttempts")]
  pub send_attempts: Vec<SendAttemptItem>,
  /// JWS signed notification payload.
  #[serde(default, rename = "signedPayload")]
  pub signed_payload: String,
}

/// One delivery attempt of a notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SendAttemptItem {
  /// Attempt time in milliseconds.
  #[serde(default, rename = "attemptDate")]
  pub attempt_date: i64,
  /// Result string.
  #[serde(default, rename = "sendAttemptResult")]
  pub send_attempt_result: String,
}

/// Notification type constants (App Store Server Notifications V2).
pub mod notification_types {
  /// `CONSUMPTION_REQUEST`
  pub const CONSUMPTION_REQUEST: &str = "CONSUMPTION_REQUEST";
  /// `DID_CHANGE_RENEWAL_PREF`
  pub const DID_CHANGE_RENEWAL_PREF: &str = "DID_CHANGE_RENEWAL_PREF";
  /// `DID_CHANGE_RENEWAL_STATUS`
  pub const DID_CHANGE_RENEWAL_STATUS: &str = "DID_CHANGE_RENEWAL_STATUS";
  /// `DID_FAIL_TO_RENEW`
  pub const DID_FAIL_TO_RENEW: &str = "DID_FAIL_TO_RENEW";
  /// `DID_RENEW`
  pub const DID_RENEW: &str = "DID_RENEW";
  /// `EXPIRED`
  pub const EXPIRED: &str = "EXPIRED";
  /// `GRACE_PERIOD_EXPIRED`
  pub const GRACE_PERIOD_EXPIRED: &str = "GRACE_PERIOD_EXPIRED";
  /// `OFFER_REDEEMED`
  pub const OFFER_REDEEMED: &str = "OFFER_REDEEMED";
  /// `PRICE_INCREASE`
  pub const PRICE_INCREASE: &str = "PRICE_INCREASE";
  /// `REFUND`
  pub const REFUND: &str = "REFUND";
  /// `REFUND_DECLINED`
  pub const REFUND_DECLINED: &str = "REFUND_DECLINED";
  /// `RENEWAL_EXTENDED`
  pub const RENEWAL_EXTENDED: &str = "RENEWAL_EXTENDED";
  /// `REVOKE`
  pub const REVOKE: &str = "REVOKE";
  /// `SUBSCRIBED`
  pub const SUBSCRIBED: &str = "SUBSCRIBED";
  /// `ONE_TIME_CHARGE`
  pub const ONE_TIME_CHARGE: &str = "ONE_TIME_CHARGE";
}

/// Notification subtype constants (App Store Server Notifications V2).
pub mod notification_subtypes {
  /// `INITIAL_BUY`
  pub const INITIAL_BUY: &str = "INITIAL_BUY";
  /// `RESUBSCRIBE`
  pub const RESUBSCRIBE: &str = "RESUBSCRIBE";
  /// `DOWNGRADE`
  pub const DOWNGRADE: &str = "DOWNGRADE";
  /// `UPGRADE`
  pub const UPGRADE: &str = "UPGRADE";
  /// `AUTO_RENEW_ENABLED`
  pub const AUTO_RENEW_ENABLED: &str = "AUTO_RENEW_ENABLED";
  /// `AUTO_RENEW_DISABLED`
  pub const AUTO_RENEW_DISABLED: &str = "AUTO_RENEW_DISABLED";
  /// `VOLUNTARY`
  pub const VOLUNTARY: &str = "VOLUNTARY";
  /// `BILLING_RETRY`
  pub const BILLING_RETRY: &str = "BILLING_RETRY";
  /// `PRICE_INCREASE`
  pub const PRICE_INCREASE: &str = "PRICE_INCREASE";
  /// `GRACE_PERIOD`
  pub const GRACE_PERIOD: &str = "GRACE_PERIOD";
  /// `BILLING_RECOVERY`
  pub const BILLING_RECOVERY: &str = "BILLING_RECOVERY";
  /// `PENDING`
  pub const PENDING: &str = "PENDING";
  /// `ACCEPTED`
  pub const ACCEPTED: &str = "ACCEPTED";
}

/// Request body of App Store Server Notifications V2 (`{"signedPayload":"..."}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotificationV2Request {
  /// JWS signed notification payload.
  #[serde(default, rename = "signedPayload")]
  pub signed_payload: String,
}

/// Decoded App Store Server Notification v2 payload.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotificationV2Payload {
  /// Notification type, e.g. `SUBSCRIBED`, `DID_RENEW`, `REFUND`.
  #[serde(default, rename = "notificationType")]
  pub notification_type: String,
  /// Subtype.
  #[serde(default)]
  pub subtype: String,
  /// Notification UUID.
  #[serde(default, rename = "notificationUUID")]
  pub notification_uuid: String,
  /// Notification version.
  #[serde(default)]
  pub version: String,
  /// Notification data.
  #[serde(default)]
  pub data: Option<NotificationData>,
}

impl NotificationV2Payload {
  /// Decode the nested `signedTransactionInfo` JWS (verifies the certificate
  /// chain against Apple Root CA - G3).
  ///
  /// Mirrors gopay's `NotificationV2Payload.DecodeTransactionInfo`.
  pub fn decode_transaction_info(&self) -> Result<TransactionInfo> {
    let data = self
      .data
      .as_ref()
      .ok_or_else(|| Error::invalid_param("notification data is nil"))?;
    if data.signed_transaction_info.is_empty() {
      return Err(Error::invalid_param("data.signedTransactionInfo is empty"));
    }
    decode_signed_transaction(&data.signed_transaction_info)
  }

  /// Decode the nested `signedRenewalInfo` JWS (verifies the certificate chain
  /// against Apple Root CA - G3).
  ///
  /// Mirrors gopay's `NotificationV2Payload.DecodeRenewalInfo`.
  pub fn decode_renewal_info(&self) -> Result<RenewalInfo> {
    let data = self
      .data
      .as_ref()
      .ok_or_else(|| Error::invalid_param("notification data is nil"))?;
    if data.signed_renewal_info.is_empty() {
      return Err(Error::invalid_param("data.signedRenewalInfo is empty"));
    }
    decode_signed_renewal_info(&data.signed_renewal_info)
  }

  /// Returns true when this notification reports a successful purchase or
  /// renewal (`SUBSCRIBED`, `DID_RENEW` or `ONE_TIME_CHARGE`).
  pub fn is_purchase_or_renewal(&self) -> bool {
    matches!(
      self.notification_type.as_str(),
      notification_types::SUBSCRIBED | notification_types::DID_RENEW | notification_types::ONE_TIME_CHARGE
    )
  }

  /// Returns true when this notification is a refund or revocation
  /// (`REFUND` or `REVOKE`).
  pub fn is_refund_or_revoke(&self) -> bool {
    matches!(
      self.notification_type.as_str(),
      notification_types::REFUND | notification_types::REVOKE
    )
  }
}

/// Data section of a v2 notification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotificationData {
  /// App Apple id.
  #[serde(default, rename = "appAppleId")]
  pub app_apple_id: i64,
  /// Bundle id.
  #[serde(default, rename = "bundleId")]
  pub bundle_id: String,
  /// Bundle version.
  #[serde(default, rename = "bundleVersion")]
  pub bundle_version: String,
  /// Environment.
  #[serde(default)]
  pub environment: String,
  /// JWS signed renewal info.
  #[serde(default, rename = "signedRenewalInfo")]
  pub signed_renewal_info: String,
  /// JWS signed transaction info.
  #[serde(default, rename = "signedTransactionInfo")]
  pub signed_transaction_info: String,
}

/// Decoded `JWSTransactionDecodedPayload`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransactionInfo {
  /// App account token.
  #[serde(default, rename = "appAccountToken")]
  pub app_account_token: String,
  /// Bundle id.
  #[serde(default, rename = "bundleId")]
  pub bundle_id: String,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Environment.
  #[serde(default)]
  pub environment: String,
  /// Expiry time in milliseconds.
  #[serde(default, rename = "expiresDate")]
  pub expires_date: i64,
  /// Ownership type (`PURCHASED` / `FAMILY_SHARED`).
  #[serde(default, rename = "inAppOwnershipType")]
  pub in_app_ownership_type: String,
  /// Whether the subscription was upgraded.
  #[serde(default, rename = "isUpgraded")]
  pub is_upgraded: bool,
  /// Offer identifier.
  #[serde(default, rename = "offerIdentifier")]
  pub offer_identifier: String,
  /// Offer type.
  #[serde(default, rename = "offerType")]
  pub offer_type: i64,
  /// Original purchase time in milliseconds.
  #[serde(default, rename = "originalPurchaseDate")]
  pub original_purchase_date: i64,
  /// Original transaction id.
  #[serde(default, rename = "originalTransactionId")]
  pub original_transaction_id: String,
  /// Price in milliunits of the currency.
  #[serde(default)]
  pub price: i64,
  /// Product id.
  #[serde(default, rename = "productId")]
  pub product_id: String,
  /// Purchase time in milliseconds.
  #[serde(default, rename = "purchaseDate")]
  pub purchase_date: i64,
  /// Quantity.
  #[serde(default)]
  pub quantity: i64,
  /// Revocation date in milliseconds.
  #[serde(default, rename = "revocationDate")]
  pub revocation_date: i64,
  /// Revocation reason.
  #[serde(default, rename = "revocationReason")]
  pub revocation_reason: i64,
  /// Signed date in milliseconds.
  #[serde(default, rename = "signedDate")]
  pub signed_date: i64,
  /// Storefront.
  #[serde(default)]
  pub storefront: String,
  /// Storefront id.
  #[serde(default, rename = "storefrontId")]
  pub storefront_id: String,
  /// Subscription group identifier.
  #[serde(default, rename = "subscriptionGroupIdentifier")]
  pub subscription_group_identifier: String,
  /// Transaction id.
  #[serde(default, rename = "transactionId")]
  pub transaction_id: String,
  /// Transaction reason (`PURCHASE` / `RENEWAL`).
  #[serde(default, rename = "transactionReason")]
  pub transaction_reason: String,
  /// Product type.
  #[serde(default, rename = "type")]
  pub product_type: String,
  /// Web order line item id.
  #[serde(default, rename = "webOrderLineItemId")]
  pub web_order_line_item_id: String,
}

/// Decoded `JWSRenewalInfoDecodedPayload`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RenewalInfo {
  /// Auto-renew product id.
  #[serde(default, rename = "autoRenewProductId")]
  pub auto_renew_product_id: String,
  /// Auto-renew status (`1` on, `0` off).
  #[serde(default, rename = "autoRenewStatus")]
  pub auto_renew_status: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Environment.
  #[serde(default)]
  pub environment: String,
  /// Expiration intent.
  #[serde(default, rename = "expirationIntent")]
  pub expiration_intent: i64,
  /// Grace period expiry time in milliseconds.
  #[serde(default, rename = "gracePeriodExpiresDate")]
  pub grace_period_expires_date: i64,
  /// Whether the subscription is in billing retry.
  #[serde(default, rename = "isInBillingRetryPeriod")]
  pub is_in_billing_retry_period: bool,
  /// Offer identifier.
  #[serde(default, rename = "offerIdentifier")]
  pub offer_identifier: String,
  /// Offer type.
  #[serde(default, rename = "offerType")]
  pub offer_type: i64,
  /// Original transaction id.
  #[serde(default, rename = "originalTransactionId")]
  pub original_transaction_id: String,
  /// Price increase status.
  #[serde(default, rename = "priceIncreaseStatus")]
  pub price_increase_status: i64,
  /// Product id.
  #[serde(default, rename = "productId")]
  pub product_id: String,
  /// Renewal date in milliseconds.
  #[serde(default, rename = "renewalDate")]
  pub renewal_date: i64,
  /// Renewal price.
  #[serde(default, rename = "renewalPrice")]
  pub renewal_price: i64,
  /// Signed date in milliseconds.
  #[serde(default, rename = "signedDate")]
  pub signed_date: i64,
}

/// Legacy `verifyReceipt` request body.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifyReceiptRequest {
  /// Base64 receipt data.
  #[serde(rename = "receipt-data")]
  pub receipt_data: String,
  /// App shared secret.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub password: Option<String>,
  /// Exclude old transactions.
  #[serde(skip_serializing_if = "Option::is_none", rename = "exclude-old-transactions")]
  pub exclude_old_transactions: Option<bool>,
}

/// Legacy `verifyReceipt` response.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VerifyReceiptResponse {
  /// Status code (`0` valid).
  #[serde(default)]
  pub status: i64,
  /// Environment.
  #[serde(default)]
  pub environment: String,
  /// Whether the request can be retried.
  #[serde(default, rename = "is-retryable")]
  pub is_retryable: bool,
  /// Latest base64 receipt.
  #[serde(default, rename = "latest_receipt")]
  pub latest_receipt: String,
  /// Latest in-app transactions.
  #[serde(default, rename = "latest_receipt_info")]
  pub latest_receipt_info: Vec<Value>,
  /// Pending renewal info.
  #[serde(default, rename = "pending_renewal_info")]
  pub pending_renewal_info: Vec<Value>,
  /// Receipt.
  #[serde(default)]
  pub receipt: Option<Value>,
}

/// Consumption information request body (`PUT /inApps/v2/transactions/consumption/{transactionId}`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConsumptionRequest {
  /// Customer consent (`GRANTED` / `DENIED`).
  #[serde(default, rename = "customerConsented")]
  pub customer_consented: bool,
  /// Consumption status (1-5).
  #[serde(default, rename = "consumptionStatus")]
  pub consumption_status: i64,
  /// Platform (`0` undeclared, `1` Apple, `2` non-Apple).
  #[serde(default)]
  pub platform: i64,
  /// Whether the app is delivered (`0` / `1`).
  #[serde(default, rename = "deliveryStatus")]
  pub delivery_status: i64,
  /// Lifetime dollars purchased.
  #[serde(default, rename = "lifetimeDollarsPurchased")]
  pub lifetime_dollars_purchased: i64,
  /// Lifetime dollars refunded.
  #[serde(default, rename = "lifetimeDollarsRefunded")]
  pub lifetime_dollars_refunded: i64,
  /// User status (`0` undeclared, `1` active, `2` suspended, `3` terminated).
  #[serde(default, rename = "userStatus")]
  pub user_status: i64,
  /// Account tenure (`0` undeclared, `1` 0-30 days, ...).
  #[serde(default, rename = "accountTenure")]
  pub account_tenure: i64,
  /// Play time (0-5).
  #[serde(default, rename = "playTime")]
  pub play_time: i64,
  /// Sample content provided (`0` / `1`).
  #[serde(default, rename = "sampleContentProvided")]
  pub sample_content_provided: i64,
}

/// Apple API environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppleEnvironment {
  /// Production App Store.
  #[default]
  Production,
  /// Sandbox environment.
  Sandbox,
}

impl AppleEnvironment {
  /// Base URL for the App Store Server API.
  pub fn server_api_base_url(self) -> &'static str {
    match self {
      Self::Production => "https://api.storekit.itunes.apple.com",
      Self::Sandbox => "https://api.storekit-sandbox.itunes.apple.com",
    }
  }

  /// URL for the legacy `verifyReceipt` endpoint.
  pub fn verify_receipt_url(self) -> &'static str {
    match self {
      Self::Production => "https://buy.itunes.apple.com/verifyReceipt",
      Self::Sandbox => "https://sandbox.itunes.apple.com/verifyReceipt",
    }
  }
}
