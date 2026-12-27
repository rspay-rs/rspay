//! Stripe Issuing: commercial card programs.
//!
//! Issuing resources include cardholders (`ich_...`), cards (`ic_...`),
//! authorizations (`iauth_...`), transactions (`ipi_...`), disputes (`idp_...`)
//! and network tokens (`ic_tkn_...`). Authorizations can be approved or
//! declined in real time; disputes are created from transactions and submitted
//! with evidence.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::Result;

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode, validate_required};
use crate::models::ListResponse;

/// A Stripe Issuing Authorization (`iauth_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IssuingAuthorization {
  /// Authorization id (`iauth_...`).
  #[serde(default)]
  pub id: String,
  /// Always `issuing.authorization`.
  #[serde(default)]
  pub object: String,
  /// Authorized amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Amount details.
  #[serde(default)]
  pub amount_details: Option<Value>,
  /// Whether the authorization was approved.
  #[serde(default)]
  pub approved: Option<bool>,
  /// Authorization method (`chip`, `contactless`, `keyed_in`, `online`, `swipe`).
  #[serde(default)]
  pub authorization_method: String,
  /// Balance transactions.
  #[serde(default)]
  pub balance_transactions: Vec<Value>,
  /// Card id.
  #[serde(default)]
  pub card: Option<String>,
  /// Cardholder id.
  #[serde(default)]
  pub cardholder: Option<String>,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Merchant amount in cents.
  #[serde(default)]
  pub merchant_amount: i64,
  /// Merchant currency.
  #[serde(default)]
  pub merchant_currency: String,
  /// Merchant data.
  #[serde(default)]
  pub merchant_data: Option<Value>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Network data.
  #[serde(default)]
  pub network_data: Option<Value>,
  /// Pending request details.
  #[serde(default)]
  pub pending_request: Option<Value>,
  /// Request history.
  #[serde(default)]
  pub request_history: Vec<Value>,
  /// Status (`pending`, `closed`).
  #[serde(default)]
  pub status: String,
  /// Network token id.
  #[serde(default)]
  pub token: Option<String>,
  /// Transactions.
  #[serde(default)]
  pub transactions: Vec<Value>,
  /// Treasury details.
  #[serde(default)]
  pub treasury: Option<Value>,
  /// Verification data.
  #[serde(default)]
  pub verification_data: Option<Value>,
  /// Digital wallet (`apple_pay` / `google_pay`).
  #[serde(default)]
  pub wallet: Option<String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Issuing Cardholder (`ich_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IssuingCardholder {
  /// Cardholder id (`ich_...`).
  #[serde(default)]
  pub id: String,
  /// Always `issuing.cardholder`.
  #[serde(default)]
  pub object: String,
  /// Billing address.
  #[serde(default)]
  pub billing: Option<Value>,
  /// Company details.
  #[serde(default)]
  pub company: Option<Value>,
  /// Email.
  #[serde(default)]
  pub email: Option<String>,
  /// Individual details.
  #[serde(default)]
  pub individual: Option<Value>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Cardholder name.
  #[serde(default)]
  pub name: String,
  /// Phone number.
  #[serde(default)]
  pub phone_number: Option<String>,
  /// Preferred locales.
  #[serde(default)]
  pub preferred_locales: Vec<String>,
  /// Requirements.
  #[serde(default)]
  pub requirements: Option<Value>,
  /// Spending controls.
  #[serde(default)]
  pub spending_controls: Option<Value>,
  /// Status (`active`, `inactive`, `blocked`).
  #[serde(default)]
  pub status: String,
  /// Cardholder type (`individual` / `company`).
  #[serde(default, rename = "type")]
  pub cardholder_type: String,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Issuing Card (`ic_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IssuingCard {
  /// Card id (`ic_...`).
  #[serde(default)]
  pub id: String,
  /// Always `issuing.card`.
  #[serde(default)]
  pub object: String,
  /// Card brand (`Visa` / `Mastercard`).
  #[serde(default)]
  pub brand: String,
  /// Cardholder id.
  #[serde(default)]
  pub cardholder: Option<String>,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Expiry month.
  #[serde(default)]
  pub exp_month: i64,
  /// Expiry year.
  #[serde(default)]
  pub exp_year: i64,
  /// Last four digits.
  #[serde(default)]
  pub last4: String,
  /// Full card number (returned for virtual cards).
  #[serde(default)]
  pub number: Option<String>,
  /// CVC (returned for virtual cards).
  #[serde(default)]
  pub cvc: Option<String>,
  /// Financial account id.
  #[serde(default)]
  pub financial_account: Option<String>,
  /// Lifecycle controls.
  #[serde(default)]
  pub lifecycle_controls: Option<Value>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Personalization design id.
  #[serde(default)]
  pub personalization_design: Option<String>,
  /// Replacement card id.
  #[serde(default)]
  pub replaced_by: Option<String>,
  /// Original card id when this is a replacement.
  #[serde(default)]
  pub replacement_for: Option<String>,
  /// Replacement reason.
  #[serde(default)]
  pub replacement_reason: Option<String>,
  /// Second line of the card.
  #[serde(default)]
  pub second_line: Option<String>,
  /// Shipping details.
  #[serde(default)]
  pub shipping: Option<Value>,
  /// Spending controls.
  #[serde(default)]
  pub spending_controls: Option<Value>,
  /// Status (`active`, `inactive`, `canceled`).
  #[serde(default)]
  pub status: String,
  /// Card type (`virtual` / `physical`).
  #[serde(default, rename = "type")]
  pub card_type: String,
  /// Digital wallets.
  #[serde(default)]
  pub wallets: Option<Value>,
  /// Cancellation reason.
  #[serde(default)]
  pub cancellation_reason: Option<String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Issuing Dispute (`idp_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IssuingDispute {
  /// Dispute id (`idp_...`).
  #[serde(default)]
  pub id: String,
  /// Always `issuing.dispute`.
  #[serde(default)]
  pub object: String,
  /// Disputed amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Balance transactions.
  #[serde(default)]
  pub balance_transactions: Vec<Value>,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Evidence.
  #[serde(default)]
  pub evidence: Option<Value>,
  /// Loss reason.
  #[serde(default)]
  pub loss_reason: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Status (`expired`, `lost`, `submitted`, `unsubmitted`, `won`).
  #[serde(default)]
  pub status: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction: Option<String>,
  /// Treasury details.
  #[serde(default)]
  pub treasury: Option<Value>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Issuing Transaction (`ipi_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IssuingTransaction {
  /// Transaction id (`ipi_...`).
  #[serde(default)]
  pub id: String,
  /// Always `issuing.transaction`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Amount details.
  #[serde(default)]
  pub amount_details: Option<Value>,
  /// Authorization id.
  #[serde(default)]
  pub authorization: Option<String>,
  /// Balance transaction id.
  #[serde(default)]
  pub balance_transaction: Option<String>,
  /// Card id.
  #[serde(default)]
  pub card: Option<String>,
  /// Cardholder id.
  #[serde(default)]
  pub cardholder: Option<String>,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Dispute id.
  #[serde(default)]
  pub dispute: Option<String>,
  /// Merchant amount in cents.
  #[serde(default)]
  pub merchant_amount: i64,
  /// Merchant currency.
  #[serde(default)]
  pub merchant_currency: String,
  /// Merchant data.
  #[serde(default)]
  pub merchant_data: Option<Value>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Network data.
  #[serde(default)]
  pub network_data: Option<Value>,
  /// Purchase details.
  #[serde(default)]
  pub purchase_details: Option<Value>,
  /// Network token id.
  #[serde(default)]
  pub token: Option<String>,
  /// Treasury details.
  #[serde(default)]
  pub treasury: Option<Value>,
  /// Transaction type (`capture`, `refund`, `cash_withdrawal`, ...).
  #[serde(default, rename = "type")]
  pub transaction_type: String,
  /// Digital wallet.
  #[serde(default)]
  pub wallet: Option<String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Issuing Token (`ic_tkn_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IssuingToken {
  /// Token id (`ic_tkn_...`).
  #[serde(default)]
  pub id: String,
  /// Always `issuing.token`.
  #[serde(default)]
  pub object: String,
  /// Card id.
  #[serde(default)]
  pub card: Option<String>,
  /// Device fingerprint.
  #[serde(default)]
  pub device_fingerprint: Option<String>,
  /// Last four digits.
  #[serde(default)]
  pub last4: Option<String>,
  /// Network (`visa` / `mastercard`).
  #[serde(default)]
  pub network: Option<String>,
  /// Network data.
  #[serde(default)]
  pub network_data: Option<Value>,
  /// Network update time (unix seconds).
  #[serde(default)]
  pub network_updated_at: Option<i64>,
  /// Status (`active`, `deleted`, `suspended`).
  #[serde(default)]
  pub status: String,
  /// Wallet provider (`apple_pay` / `google_pay`).
  #[serde(default)]
  pub wallet_provider: Option<String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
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

impl StripeClient {
  // ------------------------------------------------------------------
  // Authorizations
  // ------------------------------------------------------------------

  /// `GET /v1/issuing/authorizations` — list authorizations, optionally
  /// filtered by card, cardholder or status.
  pub async fn list_issuing_authorizations(
    &self,
    card: Option<&str>,
    cardholder: Option<&str>,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<IssuingAuthorization>> {
    let mut params = Vec::new();
    push_query(&mut params, "card", card);
    push_query(&mut params, "cardholder", cardholder);
    push_query(&mut params, "status", status);
    push_limit(&mut params, limit);
    self.get_query("/v1/issuing/authorizations", &params).await
  }

  /// `GET /v1/issuing/authorizations/{id}` — retrieve an authorization.
  pub async fn retrieve_issuing_authorization(&self, id: &str) -> Result<IssuingAuthorization> {
    require_non_empty(id, "authorization id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/issuing/authorizations/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/issuing/authorizations/{id}` — update an authorization's
  /// metadata.
  pub async fn update_issuing_authorization(&self, id: &str, params: &Value) -> Result<IssuingAuthorization> {
    require_non_empty(id, "authorization id")?;
    self
      .post_form(
        &format!("/v1/issuing/authorizations/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `POST /v1/issuing/authorizations/{id}/approve` — approve a pending
  /// authorization.
  pub async fn approve_issuing_authorization(
    &self,
    id: &str,
    params: &Value,
  ) -> Result<IssuingAuthorization> {
    require_non_empty(id, "authorization id")?;
    self
      .post_form(
        &format!("/v1/issuing/authorizations/{}/approve", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `POST /v1/issuing/authorizations/{id}/decline` — decline a pending
  /// authorization.
  pub async fn decline_issuing_authorization(
    &self,
    id: &str,
    params: &Value,
  ) -> Result<IssuingAuthorization> {
    require_non_empty(id, "authorization id")?;
    self
      .post_form(
        &format!("/v1/issuing/authorizations/{}/decline", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  // ------------------------------------------------------------------
  // Cardholders
  // ------------------------------------------------------------------

  /// `POST /v1/issuing/cardholders` — create a cardholder.
  ///
  /// Required parameters: `billing` and `name`.
  pub async fn create_issuing_cardholder(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<IssuingCardholder> {
    validate_required(params, &["billing", "name"])?;
    self
      .post_form("/v1/issuing/cardholders", params, idempotency_key)
      .await
  }

  /// `GET /v1/issuing/cardholders/{id}` — retrieve a cardholder.
  pub async fn retrieve_issuing_cardholder(&self, id: &str) -> Result<IssuingCardholder> {
    require_non_empty(id, "cardholder id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/issuing/cardholders/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/issuing/cardholders/{id}` — update a cardholder.
  pub async fn update_issuing_cardholder(&self, id: &str, params: &Value) -> Result<IssuingCardholder> {
    require_non_empty(id, "cardholder id")?;
    self
      .post_form(
        &format!("/v1/issuing/cardholders/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/issuing/cardholders` — list cardholders, optionally filtered by
  /// email or status.
  pub async fn list_issuing_cardholders(
    &self,
    email: Option<&str>,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<IssuingCardholder>> {
    let mut params = Vec::new();
    push_query(&mut params, "email", email);
    push_query(&mut params, "status", status);
    push_limit(&mut params, limit);
    self.get_query("/v1/issuing/cardholders", &params).await
  }

  // ------------------------------------------------------------------
  // Cards
  // ------------------------------------------------------------------

  /// `POST /v1/issuing/cards` — create an issuing card.
  ///
  /// Required parameters: `currency` and `type` (`virtual` / `physical`).
  pub async fn create_issuing_card(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<IssuingCard> {
    validate_required(params, &["currency", "type"])?;
    self.post_form("/v1/issuing/cards", params, idempotency_key).await
  }

  /// `GET /v1/issuing/cards/{id}` — retrieve a card.
  pub async fn retrieve_issuing_card(&self, id: &str) -> Result<IssuingCard> {
    require_non_empty(id, "card id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/issuing/cards/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/issuing/cards/{id}` — update a card (status, spending controls,
  /// metadata, ...).
  pub async fn update_issuing_card(&self, id: &str, params: &Value) -> Result<IssuingCard> {
    require_non_empty(id, "card id")?;
    self
      .post_form(
        &format!("/v1/issuing/cards/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/issuing/cards` — list cards, optionally filtered by cardholder.
  pub async fn list_issuing_cards(
    &self,
    cardholder: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<IssuingCard>> {
    let mut params = Vec::new();
    push_query(&mut params, "cardholder", cardholder);
    push_limit(&mut params, limit);
    self.get_query("/v1/issuing/cards", &params).await
  }

  // ------------------------------------------------------------------
  // Disputes
  // ------------------------------------------------------------------

  /// `POST /v1/issuing/disputes` — create a dispute for a transaction.
  pub async fn create_issuing_dispute(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<IssuingDispute> {
    self
      .post_form("/v1/issuing/disputes", params, idempotency_key)
      .await
  }

  /// `GET /v1/issuing/disputes/{id}` — retrieve a dispute.
  pub async fn retrieve_issuing_dispute(&self, id: &str) -> Result<IssuingDispute> {
    require_non_empty(id, "dispute id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/issuing/disputes/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/issuing/disputes/{id}` — update a dispute's evidence or
  /// metadata.
  pub async fn update_issuing_dispute(&self, id: &str, params: &Value) -> Result<IssuingDispute> {
    require_non_empty(id, "dispute id")?;
    self
      .post_form(
        &format!("/v1/issuing/disputes/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/issuing/disputes` — list disputes, optionally filtered by
  /// status or transaction.
  pub async fn list_issuing_disputes(
    &self,
    status: Option<&str>,
    transaction: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<IssuingDispute>> {
    let mut params = Vec::new();
    push_query(&mut params, "status", status);
    push_query(&mut params, "transaction", transaction);
    push_limit(&mut params, limit);
    self.get_query("/v1/issuing/disputes", &params).await
  }

  /// `POST /v1/issuing/disputes/{id}/submit` — submit a dispute with evidence.
  pub async fn submit_issuing_dispute(&self, id: &str, params: &Value) -> Result<IssuingDispute> {
    require_non_empty(id, "dispute id")?;
    self
      .post_form(
        &format!("/v1/issuing/disputes/{}/submit", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  // ------------------------------------------------------------------
  // Transactions
  // ------------------------------------------------------------------

  /// `GET /v1/issuing/transactions/{id}` — retrieve an issuing transaction.
  pub async fn retrieve_issuing_transaction(&self, id: &str) -> Result<IssuingTransaction> {
    require_non_empty(id, "transaction id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/issuing/transactions/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/issuing/transactions/{id}` — update an issuing transaction's
  /// metadata.
  pub async fn update_issuing_transaction(&self, id: &str, params: &Value) -> Result<IssuingTransaction> {
    require_non_empty(id, "transaction id")?;
    self
      .post_form(
        &format!("/v1/issuing/transactions/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/issuing/transactions` — list issuing transactions, optionally
  /// filtered by card, cardholder or type.
  pub async fn list_issuing_transactions(
    &self,
    card: Option<&str>,
    cardholder: Option<&str>,
    transaction_type: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<IssuingTransaction>> {
    let mut params = Vec::new();
    push_query(&mut params, "card", card);
    push_query(&mut params, "cardholder", cardholder);
    push_query(&mut params, "type", transaction_type);
    push_limit(&mut params, limit);
    self.get_query("/v1/issuing/transactions", &params).await
  }

  // ------------------------------------------------------------------
  // Tokens
  // ------------------------------------------------------------------

  /// `GET /v1/issuing/tokens/{id}` — retrieve a network token.
  pub async fn retrieve_issuing_token(&self, id: &str) -> Result<IssuingToken> {
    require_non_empty(id, "token id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/issuing/tokens/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/issuing/tokens/{id}` — update a network token's status.
  pub async fn update_issuing_token(&self, id: &str, status: &str) -> Result<IssuingToken> {
    require_non_empty(id, "token id")?;
    require_non_empty(status, "status")?;
    self
      .post_form(
        &format!("/v1/issuing/tokens/{}", urlencoding_encode(id)),
        &serde_json::json!({"status": status}),
        None,
      )
      .await
  }

  /// `GET /v1/issuing/tokens` — list network tokens, optionally filtered by
  /// card or status.
  pub async fn list_issuing_tokens(
    &self,
    card: Option<&str>,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<IssuingToken>> {
    let mut params = Vec::new();
    push_query(&mut params, "card", card);
    push_query(&mut params, "status", status);
    push_limit(&mut params, limit);
    self.get_query("/v1/issuing/tokens", &params).await
  }
}
