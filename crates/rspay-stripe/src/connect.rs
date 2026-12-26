//! Stripe Connect: connected accounts, transfers, reversals and application fees.
//!
//! Platforms use Connect to create and onboard connected accounts
//! (`POST /v1/accounts`), generate onboarding / dashboard links
//! (`POST /v1/account_links`, `POST /v1/accounts/{id}/login_links`), move
//! funds to connected accounts (`POST /v1/transfers`), reverse transfers
//! (`POST /v1/transfers/{id}/reversals`) and collect / refund application fees.
//!
//! ```no_run
//! use rspay_stripe::{StripeClient, StripeConfig};
//! use serde_json::json;
//!
//! # async fn demo() -> rspay_core::Result<()> {
//! let client = StripeClient::new(StripeConfig::new("sk_test_...")?)?;
//! let account = client
//!   .create_account(&json!({ "type": "express", "country": "US", "email": "seller@example.com" }), None)
//!   .await?;
//! let link = client
//!   .create_account_link(&json!({
//!     "account": account.id,
//!     "type": "account_onboarding",
//!     "refresh_url": "https://merchant.example.com/connect/refresh",
//!     "return_url": "https://merchant.example.com/connect/return"
//!   }))
//!   .await?;
//! println!("{}", link.url);
//! # Ok(())
//! # }
//! ```

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::Result;

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode};
use crate::models::ListResponse;

/// A Stripe Connect account (`acct_...`).
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Account {
  /// Account id (`acct_...`).
  #[serde(default)]
  pub id: String,
  /// Always `account`.
  #[serde(default)]
  pub object: String,
  /// Account type: `standard`, `express` or `custom`.
  #[serde(default, rename = "type")]
  pub account_type: String,
  /// Two-letter country code.
  #[serde(default)]
  pub country: Option<String>,
  /// Email.
  #[serde(default)]
  pub email: Option<String>,
  /// Business type (`individual` / `company` / ...).
  #[serde(default)]
  pub business_type: Option<String>,
  /// Business profile.
  #[serde(default)]
  pub business_profile: Option<Value>,
  /// Capabilities map.
  #[serde(default)]
  pub capabilities: Option<Value>,
  /// Whether the account can process charges.
  #[serde(default)]
  pub charges_enabled: bool,
  /// Whether the account can receive payouts.
  #[serde(default)]
  pub payouts_enabled: bool,
  /// Whether onboarding details were submitted.
  #[serde(default)]
  pub details_submitted: bool,
  /// Default currency.
  #[serde(default)]
  pub default_currency: Option<String>,
  /// Account requirements.
  #[serde(default)]
  pub requirements: Option<Value>,
  /// Account settings.
  #[serde(default)]
  pub settings: Option<Value>,
  /// Terms of service acceptance.
  #[serde(default)]
  pub tos_acceptance: Option<Value>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Deleted flag (returned by DELETE).
  #[serde(default)]
  pub deleted: Option<bool>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Account Link (`POST /v1/account_links`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccountLink {
  /// Always `account_link`.
  #[serde(default)]
  pub object: String,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Expiration time (unix seconds).
  #[serde(default)]
  pub expires_at: i64,
  /// Single-use onboarding / update URL.
  #[serde(default)]
  pub url: String,
}

/// A Stripe Express dashboard login link
/// (`POST /v1/accounts/{id}/login_links`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LoginLink {
  /// Always `login_link`.
  #[serde(default)]
  pub object: String,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Single-use login URL.
  #[serde(default)]
  pub url: String,
}

/// A Stripe Connect transfer (`tr_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Transfer {
  /// Transfer id (`tr_...`).
  #[serde(default)]
  pub id: String,
  /// Always `transfer`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Amount reversed in cents.
  #[serde(default)]
  pub amount_reversed: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Destination connected account id.
  #[serde(default)]
  pub destination: Option<String>,
  /// Destination payment id.
  #[serde(default)]
  pub destination_payment: Option<String>,
  /// Source charge id, when the transfer is linked to a charge.
  #[serde(default)]
  pub source_transaction: Option<String>,
  /// Source type.
  #[serde(default)]
  pub source_type: Option<String>,
  /// Transfer group used to group related transfers.
  #[serde(default)]
  pub transfer_group: Option<String>,
  /// Whether the transfer has been fully reversed.
  #[serde(default)]
  pub reversed: bool,
  /// Reversals, when expanded.
  #[serde(default)]
  pub reversals: Option<ListResponse<TransferReversal>>,
  /// Balance transaction id.
  #[serde(default)]
  pub balance_transaction: Option<String>,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A reversal of a Connect transfer (`trr_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransferReversal {
  /// Reversal id (`trr_...`).
  #[serde(default)]
  pub id: String,
  /// Always `transfer_reversal`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Transfer id being reversed.
  #[serde(default)]
  pub transfer: Option<String>,
  /// Destination payment refund id.
  #[serde(default)]
  pub destination_payment_refund: Option<String>,
  /// Source refund id.
  #[serde(default)]
  pub source_refund: Option<String>,
  /// Balance transaction id.
  #[serde(default)]
  pub balance_transaction: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
}

/// A Stripe application fee (`fee_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ApplicationFee {
  /// Fee id (`fee_...`).
  #[serde(default)]
  pub id: String,
  /// Always `application_fee`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Amount refunded in cents.
  #[serde(default)]
  pub amount_refunded: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Charge id.
  #[serde(default)]
  pub charge: Option<String>,
  /// Connected account id.
  #[serde(default)]
  pub account: Option<String>,
  /// Application id.
  #[serde(default)]
  pub application: Option<String>,
  /// Whether the fee has been refunded.
  #[serde(default)]
  pub refunded: bool,
  /// Refunds, when expanded.
  #[serde(default)]
  pub refunds: Option<ListResponse<FeeRefund>>,
  /// Originating transaction id.
  #[serde(default)]
  pub originating_transaction: Option<String>,
  /// Balance transaction id.
  #[serde(default)]
  pub balance_transaction: Option<String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A refund of an application fee (`fr_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FeeRefund {
  /// Refund id (`fr_...`).
  #[serde(default)]
  pub id: String,
  /// Always `fee_refund`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Application fee id.
  #[serde(default)]
  pub fee: Option<String>,
  /// Balance transaction id.
  #[serde(default)]
  pub balance_transaction: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
}

fn push_query(params: &mut Vec<(&'static str, String)>, key: &'static str, value: Option<&str>) {
  if let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) {
    params.push((key, value.to_string()));
  }
}

fn push_limit(params: &mut Vec<(&'static str, String)>, limit: Option<i64>) {
  if let Some(limit) = limit {
    params.push(("limit", limit.to_string()));
  }
}

fn validate_required(params: &Value, fields: &[&str]) -> Result<()> {
  for field in fields {
    let present = params
      .get(*field)
      .is_some_and(|value| !value.is_null() && value.as_str() != Some(""));
    if !present {
      return Err(rspay_core::Error::invalid_param(format!(
        "missing required Stripe parameter `{field}`"
      )));
    }
  }
  Ok(())
}

// ------------------------------------------------------------------
// Connected accounts
// ------------------------------------------------------------------

impl StripeClient {
  /// `POST /v1/accounts` — create a connected account.
  ///
  /// `params` typically includes `type` (`standard`, `express` or `custom`),
  /// `country`, `email` and optionally `capabilities[...]`.
  pub async fn create_account(&self, params: &Value, idempotency_key: Option<&str>) -> Result<Account> {
    self.post_form("/v1/accounts", params, idempotency_key).await
  }

  /// `GET /v1/accounts/{id}` — retrieve a connected account.
  pub async fn retrieve_account(&self, id: &str) -> Result<Account> {
    require_non_empty(id, "account id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/accounts/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/accounts/{id}` — update a connected account.
  pub async fn update_account(&self, id: &str, params: &Value) -> Result<Account> {
    require_non_empty(id, "account id")?;
    self
      .post_form(&format!("/v1/accounts/{}", urlencoding_encode(id)), params, None)
      .await
  }

  /// `DELETE /v1/accounts/{id}` — delete a connected account.
  pub async fn delete_account(&self, id: &str) -> Result<Account> {
    require_non_empty(id, "account id")?;
    self
      .delete_query(&format!("/v1/accounts/{}", urlencoding_encode(id)), &[])
      .await
  }

  /// `GET /v1/accounts` — list connected accounts.
  pub async fn list_accounts(&self, limit: Option<i64>) -> Result<ListResponse<Account>> {
    let mut params = Vec::new();
    push_limit(&mut params, limit);
    self.get_query("/v1/accounts", &params).await
  }

  /// `POST /v1/accounts/{id}/reject` — reject a connected account.
  pub async fn reject_account(&self, id: &str, params: &Value) -> Result<Account> {
    require_non_empty(id, "account id")?;
    self
      .post_form(
        &format!("/v1/accounts/{}/reject", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `POST /v1/account_links` — create an onboarding or account-update link.
  ///
  /// Required parameters: `account`, `type` (`account_onboarding` or
  /// `account_update`), `refresh_url` and `return_url`.
  pub async fn create_account_link(&self, params: &Value) -> Result<AccountLink> {
    validate_required(params, &["account", "type", "refresh_url", "return_url"])?;
    self.post_form("/v1/account_links", params, None).await
  }

  /// `POST /v1/accounts/{id}/login_links` — create an Express dashboard login
  /// link.
  pub async fn create_login_link(&self, account: &str) -> Result<LoginLink> {
    require_non_empty(account, "account id")?;
    self
      .post_form(
        &format!("/v1/accounts/{}/login_links", urlencoding_encode(account)),
        &serde_json::json!({}),
        None,
      )
      .await
  }

  // ------------------------------------------------------------------
  // Transfers and reversals
  // ------------------------------------------------------------------

  /// `POST /v1/transfers` — transfer funds to a connected account.
  ///
  /// Required parameters: `amount`, `currency` and `destination`
  /// (`acct_...`). Pass `source_transaction` to link the transfer to a charge
  /// and `transfer_group` to group related transfers.
  pub async fn create_transfer(&self, params: &Value, idempotency_key: Option<&str>) -> Result<Transfer> {
    validate_required(params, &["amount", "currency", "destination"])?;
    self.post_form("/v1/transfers", params, idempotency_key).await
  }

  /// `GET /v1/transfers/{id}` — retrieve a transfer.
  pub async fn retrieve_transfer(&self, id: &str) -> Result<Transfer> {
    require_non_empty(id, "transfer id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/transfers/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/transfers/{id}` — update a transfer's metadata or description.
  pub async fn update_transfer(&self, id: &str, params: &Value) -> Result<Transfer> {
    require_non_empty(id, "transfer id")?;
    self
      .post_form(&format!("/v1/transfers/{}", urlencoding_encode(id)), params, None)
      .await
  }

  /// `GET /v1/transfers` — list transfers, optionally filtered by destination
  /// or transfer group.
  pub async fn list_transfers(
    &self,
    destination: Option<&str>,
    transfer_group: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<Transfer>> {
    let mut params = Vec::new();
    push_query(&mut params, "destination", destination);
    push_query(&mut params, "transfer_group", transfer_group);
    push_limit(&mut params, limit);
    self.get_query("/v1/transfers", &params).await
  }

  /// `POST /v1/transfers/{id}/reversals` — reverse all or part of a transfer.
  pub async fn create_transfer_reversal(
    &self,
    transfer_id: &str,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<TransferReversal> {
    require_non_empty(transfer_id, "transfer id")?;
    self
      .post_form(
        &format!("/v1/transfers/{}/reversals", urlencoding_encode(transfer_id)),
        params,
        idempotency_key,
      )
      .await
  }

  /// `GET /v1/transfers/{id}/reversals/{reversal_id}` — retrieve a reversal.
  pub async fn retrieve_transfer_reversal(
    &self,
    transfer_id: &str,
    reversal_id: &str,
  ) -> Result<TransferReversal> {
    require_non_empty(transfer_id, "transfer id")?;
    require_non_empty(reversal_id, "reversal id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!(
          "/v1/transfers/{}/reversals/{}",
          urlencoding_encode(transfer_id),
          urlencoding_encode(reversal_id)
        ),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/transfers/{id}/reversals/{reversal_id}` — update a reversal's
  /// metadata.
  pub async fn update_transfer_reversal(
    &self,
    transfer_id: &str,
    reversal_id: &str,
    params: &Value,
  ) -> Result<TransferReversal> {
    require_non_empty(transfer_id, "transfer id")?;
    require_non_empty(reversal_id, "reversal id")?;
    self
      .post_form(
        &format!(
          "/v1/transfers/{}/reversals/{}",
          urlencoding_encode(transfer_id),
          urlencoding_encode(reversal_id)
        ),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/transfers/{id}/reversals` — list the reversals of a transfer.
  pub async fn list_transfer_reversals(
    &self,
    transfer_id: &str,
    limit: Option<i64>,
  ) -> Result<ListResponse<TransferReversal>> {
    require_non_empty(transfer_id, "transfer id")?;
    let mut params = Vec::new();
    push_limit(&mut params, limit);
    self
      .get_query(
        &format!("/v1/transfers/{}/reversals", urlencoding_encode(transfer_id)),
        &params,
      )
      .await
  }

  // ------------------------------------------------------------------
  // Application fees and fee refunds
  // ------------------------------------------------------------------

  /// `GET /v1/application_fees/{id}` — retrieve an application fee.
  pub async fn retrieve_application_fee(&self, id: &str) -> Result<ApplicationFee> {
    require_non_empty(id, "application fee id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/application_fees/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/application_fees` — list application fees, optionally filtered
  /// by charge.
  pub async fn list_application_fees(
    &self,
    charge: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<ApplicationFee>> {
    let mut params = Vec::new();
    push_query(&mut params, "charge", charge);
    push_limit(&mut params, limit);
    self.get_query("/v1/application_fees", &params).await
  }

  /// `POST /v1/application_fees/{id}/refunds` — refund an application fee
  /// (partial when `amount` is provided).
  pub async fn create_application_fee_refund(
    &self,
    fee_id: &str,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<FeeRefund> {
    require_non_empty(fee_id, "application fee id")?;
    self
      .post_form(
        &format!("/v1/application_fees/{}/refunds", urlencoding_encode(fee_id)),
        params,
        idempotency_key,
      )
      .await
  }

  /// `GET /v1/application_fees/{fee_id}/refunds/{refund_id}` — retrieve a fee
  /// refund.
  pub async fn retrieve_application_fee_refund(&self, fee_id: &str, refund_id: &str) -> Result<FeeRefund> {
    require_non_empty(fee_id, "application fee id")?;
    require_non_empty(refund_id, "refund id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!(
          "/v1/application_fees/{}/refunds/{}",
          urlencoding_encode(fee_id),
          urlencoding_encode(refund_id)
        ),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/application_fees/{fee_id}/refunds/{refund_id}` — update a fee
  /// refund's metadata.
  pub async fn update_application_fee_refund(
    &self,
    fee_id: &str,
    refund_id: &str,
    params: &Value,
  ) -> Result<FeeRefund> {
    require_non_empty(fee_id, "application fee id")?;
    require_non_empty(refund_id, "refund id")?;
    self
      .post_form(
        &format!(
          "/v1/application_fees/{}/refunds/{}",
          urlencoding_encode(fee_id),
          urlencoding_encode(refund_id)
        ),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/application_fees/{id}/refunds` — list refunds of an application
  /// fee.
  pub async fn list_application_fee_refunds(
    &self,
    fee_id: &str,
    limit: Option<i64>,
  ) -> Result<ListResponse<FeeRefund>> {
    require_non_empty(fee_id, "application fee id")?;
    let mut params = Vec::new();
    push_limit(&mut params, limit);
    self
      .get_query(
        &format!("/v1/application_fees/{}/refunds", urlencoding_encode(fee_id)),
        &params,
      )
      .await
  }

  /// `POST /v1/application_fees/{id}/refund` — refund an application fee using
  /// the legacy singular endpoint, returning the updated fee.
  pub async fn refund_application_fee(&self, fee_id: &str, params: &Value) -> Result<ApplicationFee> {
    require_non_empty(fee_id, "application fee id")?;
    self
      .post_form(
        &format!("/v1/application_fees/{}/refund", urlencoding_encode(fee_id)),
        params,
        None,
      )
      .await
  }
}
