//! Stripe Treasury: financial accounts, money movement and ledger entries.
//!
//! A financial account (`fa_...`) holds a balance and exposes features such as
//! inbound transfers, outbound payments, outbound transfers and card issuing.
//! Money moves via outbound payments (`obp_...`), outbound transfers
//! (`obt_...`) and inbound transfers (`ibt_...`); received credits
//! (`rc_...`) and received debits (`rd_...`) can be reversed with credit /
//! debit reversals. Every movement is recorded as a transaction (`tr_...`)
//! with double-entry transaction entries (`trx_...`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use rspay_core::Result;

use crate::client::{StripeClient, parse_json, require_non_empty, urlencoding_encode, validate_required};
use crate::models::ListResponse;

/// A Stripe Treasury Financial Account (`fa_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TreasuryFinancialAccount {
  /// Financial account id (`fa_...`).
  #[serde(default)]
  pub id: String,
  /// Always `treasury.financial_account`.
  #[serde(default)]
  pub object: String,
  /// Active features.
  #[serde(default)]
  pub active_features: Vec<String>,
  /// Current balance.
  #[serde(default)]
  pub balance: Option<Value>,
  /// Country.
  #[serde(default)]
  pub country: String,
  /// Features configuration.
  #[serde(default)]
  pub features: Option<Value>,
  /// Financial addresses.
  #[serde(default)]
  pub financial_addresses: Vec<Value>,
  /// Whether this is the account's default financial account.
  #[serde(default)]
  pub is_default: bool,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Nickname.
  #[serde(default)]
  pub nickname: Option<String>,
  /// Pending features.
  #[serde(default)]
  pub pending_features: Vec<String>,
  /// Platform restrictions.
  #[serde(default)]
  pub platform_restrictions: Option<Value>,
  /// Restricted features.
  #[serde(default)]
  pub restricted_features: Vec<String>,
  /// Status (`open` / `closed`).
  #[serde(default)]
  pub status: String,
  /// Status details.
  #[serde(default)]
  pub status_details: Option<Value>,
  /// Supported currencies.
  #[serde(default)]
  pub supported_currencies: Vec<String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Treasury Transaction (`tr_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TreasuryTransaction {
  /// Transaction id (`tr_...`).
  #[serde(default)]
  pub id: String,
  /// Always `treasury.transaction`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Balance impact.
  #[serde(default)]
  pub balance_impact: Option<Value>,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Entries, when expanded.
  #[serde(default)]
  pub entries: Option<ListResponse<TreasuryTransactionEntry>>,
  /// Financial account id.
  #[serde(default)]
  pub financial_account: Option<String>,
  /// Flow id.
  #[serde(default)]
  pub flow: Option<String>,
  /// Flow details.
  #[serde(default)]
  pub flow_details: Option<Value>,
  /// Flow type (`inbound_transfer`, `outbound_payment`, `issuing_authorization`, ...).
  #[serde(default)]
  pub flow_type: String,
  /// Status (`open` / `posted` / `void`).
  #[serde(default)]
  pub status: String,
  /// Status transition timestamps.
  #[serde(default)]
  pub status_transitions: Option<Value>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Treasury Transaction Entry (`trx_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TreasuryTransactionEntry {
  /// Entry id (`trx_...`).
  #[serde(default)]
  pub id: String,
  /// Always `treasury.transaction_entry`.
  #[serde(default)]
  pub object: String,
  /// Balance impact.
  #[serde(default)]
  pub balance_impact: Option<Value>,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Effective time (unix seconds).
  #[serde(default)]
  pub effective_at: Option<i64>,
  /// Financial account id.
  #[serde(default)]
  pub financial_account: Option<String>,
  /// Flow id.
  #[serde(default)]
  pub flow: Option<String>,
  /// Flow details.
  #[serde(default)]
  pub flow_details: Option<Value>,
  /// Flow type.
  #[serde(default)]
  pub flow_type: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction: Option<String>,
  /// Entry type (`credit` / `debit`).
  #[serde(default, rename = "type")]
  pub entry_type: String,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Treasury Outbound Payment (`obp_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TreasuryOutboundPayment {
  /// Outbound payment id (`obp_...`).
  #[serde(default)]
  pub id: String,
  /// Always `treasury.outbound_payment`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Whether the payment can still be canceled.
  #[serde(default)]
  pub cancelable: bool,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Customer id.
  #[serde(default)]
  pub customer: Option<String>,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Destination payment method id.
  #[serde(default)]
  pub destination_payment_method: Option<String>,
  /// Destination payment method details.
  #[serde(default)]
  pub destination_payment_method_details: Option<Value>,
  /// End user details.
  #[serde(default)]
  pub end_user_details: Option<Value>,
  /// Expected arrival date (unix seconds).
  #[serde(default)]
  pub expected_arrival_date: Option<i64>,
  /// Financial account id.
  #[serde(default)]
  pub financial_account: Option<String>,
  /// Hosted regulatory receipt URL.
  #[serde(default)]
  pub hosted_regulatory_receipt_url: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Returned details.
  #[serde(default)]
  pub returned_details: Option<Value>,
  /// Statement descriptor.
  #[serde(default)]
  pub statement_descriptor: Option<String>,
  /// Status (`processing`, `canceled`, `posted`, `failed`, `returned`).
  #[serde(default)]
  pub status: String,
  /// Status transition timestamps.
  #[serde(default)]
  pub status_transitions: Option<Value>,
  /// Tracking details.
  #[serde(default)]
  pub tracking_details: Option<Value>,
  /// Transaction id.
  #[serde(default)]
  pub transaction: Option<String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Treasury Outbound Transfer (`obt_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TreasuryOutboundTransfer {
  /// Outbound transfer id (`obt_...`).
  #[serde(default)]
  pub id: String,
  /// Always `treasury.outbound_transfer`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Whether the transfer can still be canceled.
  #[serde(default)]
  pub cancelable: bool,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Destination payment method id.
  #[serde(default)]
  pub destination_payment_method: Option<String>,
  /// Destination payment method details.
  #[serde(default)]
  pub destination_payment_method_details: Option<Value>,
  /// Expected arrival date (unix seconds).
  #[serde(default)]
  pub expected_arrival_date: Option<i64>,
  /// Financial account id.
  #[serde(default)]
  pub financial_account: Option<String>,
  /// Hosted regulatory receipt URL.
  #[serde(default)]
  pub hosted_regulatory_receipt_url: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Returned details.
  #[serde(default)]
  pub returned_details: Option<Value>,
  /// Statement descriptor.
  #[serde(default)]
  pub statement_descriptor: Option<String>,
  /// Status (`processing`, `canceled`, `posted`, `failed`, `returned`).
  #[serde(default)]
  pub status: String,
  /// Status transition timestamps.
  #[serde(default)]
  pub status_transitions: Option<Value>,
  /// Tracking details.
  #[serde(default)]
  pub tracking_details: Option<Value>,
  /// Transaction id.
  #[serde(default)]
  pub transaction: Option<String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Treasury Inbound Transfer (`ibt_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TreasuryInboundTransfer {
  /// Inbound transfer id (`ibt_...`).
  #[serde(default)]
  pub id: String,
  /// Always `treasury.inbound_transfer`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Whether the transfer can still be canceled.
  #[serde(default)]
  pub cancelable: bool,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Failure details.
  #[serde(default)]
  pub failure_details: Option<Value>,
  /// Financial account id.
  #[serde(default)]
  pub financial_account: Option<String>,
  /// Hosted regulatory receipt URL.
  #[serde(default)]
  pub hosted_regulatory_receipt_url: Option<String>,
  /// Linked flows.
  #[serde(default)]
  pub linked_flows: Option<Value>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Origin payment method id.
  #[serde(default)]
  pub origin_payment_method: Option<String>,
  /// Origin payment method details.
  #[serde(default)]
  pub origin_payment_method_details: Option<Value>,
  /// Whether the transfer was returned.
  #[serde(default)]
  pub returned: Option<bool>,
  /// Statement descriptor.
  #[serde(default)]
  pub statement_descriptor: Option<String>,
  /// Status (`processing`, `succeeded`, `failed`, `canceled`).
  #[serde(default)]
  pub status: String,
  /// Status transition timestamps.
  #[serde(default)]
  pub status_transitions: Option<Value>,
  /// Transaction id.
  #[serde(default)]
  pub transaction: Option<String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Treasury Received Credit (`rc_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TreasuryReceivedCredit {
  /// Received credit id (`rc_...`).
  #[serde(default)]
  pub id: String,
  /// Always `treasury.received_credit`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Failure code.
  #[serde(default)]
  pub failure_code: Option<String>,
  /// Financial account id.
  #[serde(default)]
  pub financial_account: Option<String>,
  /// Hosted regulatory receipt URL.
  #[serde(default)]
  pub hosted_regulatory_receipt_url: Option<String>,
  /// Initiating payment method details.
  #[serde(default)]
  pub initiating_payment_method_details: Option<Value>,
  /// Linked flows.
  #[serde(default)]
  pub linked_flows: Option<Value>,
  /// Network (`ach` / `us_domestic_wire`).
  #[serde(default)]
  pub network: Option<String>,
  /// Reversal details.
  #[serde(default)]
  pub reversal_details: Option<Value>,
  /// Status (`succeeded` / `failed`).
  #[serde(default)]
  pub status: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction: Option<String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Treasury Received Debit (`rd_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TreasuryReceivedDebit {
  /// Received debit id (`rd_...`).
  #[serde(default)]
  pub id: String,
  /// Always `treasury.received_debit`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Description.
  #[serde(default)]
  pub description: Option<String>,
  /// Failure code.
  #[serde(default)]
  pub failure_code: Option<String>,
  /// Financial account id.
  #[serde(default)]
  pub financial_account: Option<String>,
  /// Hosted regulatory receipt URL.
  #[serde(default)]
  pub hosted_regulatory_receipt_url: Option<String>,
  /// Initiating payment method details.
  #[serde(default)]
  pub initiating_payment_method_details: Option<Value>,
  /// Linked flows.
  #[serde(default)]
  pub linked_flows: Option<Value>,
  /// Network (`ach` / `us_domestic_wire`).
  #[serde(default)]
  pub network: Option<String>,
  /// Reversal details.
  #[serde(default)]
  pub reversal_details: Option<Value>,
  /// Status (`succeeded` / `failed`).
  #[serde(default)]
  pub status: String,
  /// Transaction id.
  #[serde(default)]
  pub transaction: Option<String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Treasury Credit Reversal (`credrev_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TreasuryCreditReversal {
  /// Credit reversal id (`credrev_...`).
  #[serde(default)]
  pub id: String,
  /// Always `treasury.credit_reversal`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Financial account id.
  #[serde(default)]
  pub financial_account: Option<String>,
  /// Hosted regulatory receipt URL.
  #[serde(default)]
  pub hosted_regulatory_receipt_url: Option<String>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Network.
  #[serde(default)]
  pub network: Option<String>,
  /// Received credit id being reversed.
  #[serde(default)]
  pub received_credit: Option<String>,
  /// Status (`processing` / `posted`).
  #[serde(default)]
  pub status: String,
  /// Status transition timestamps.
  #[serde(default)]
  pub status_transitions: Option<Value>,
  /// Transaction id.
  #[serde(default)]
  pub transaction: Option<String>,
  /// Creation time (unix seconds).
  #[serde(default)]
  pub created: i64,
  /// Live mode flag.
  #[serde(default)]
  pub livemode: bool,
}

/// A Stripe Treasury Debit Reversal (`debrev_...`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TreasuryDebitReversal {
  /// Debit reversal id (`debrev_...`).
  #[serde(default)]
  pub id: String,
  /// Always `treasury.debit_reversal`.
  #[serde(default)]
  pub object: String,
  /// Amount in cents.
  #[serde(default)]
  pub amount: i64,
  /// Currency.
  #[serde(default)]
  pub currency: String,
  /// Financial account id.
  #[serde(default)]
  pub financial_account: Option<String>,
  /// Hosted regulatory receipt URL.
  #[serde(default)]
  pub hosted_regulatory_receipt_url: Option<String>,
  /// Linked flows.
  #[serde(default)]
  pub linked_flows: Option<Value>,
  /// Metadata.
  #[serde(default)]
  pub metadata: BTreeMap<String, String>,
  /// Network.
  #[serde(default)]
  pub network: Option<String>,
  /// Received debit id being reversed.
  #[serde(default)]
  pub received_debit: Option<String>,
  /// Status (`processing` / `posted`).
  #[serde(default)]
  pub status: String,
  /// Status transition timestamps.
  #[serde(default)]
  pub status_transitions: Option<Value>,
  /// Transaction id.
  #[serde(default)]
  pub transaction: Option<String>,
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
  // Financial accounts
  // ------------------------------------------------------------------

  /// `POST /v1/treasury/financial_accounts` — create a financial account.
  ///
  /// Required parameter: `supported_currencies`.
  pub async fn create_treasury_financial_account(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<TreasuryFinancialAccount> {
    validate_required(params, &["supported_currencies"])?;
    self
      .post_form("/v1/treasury/financial_accounts", params, idempotency_key)
      .await
  }

  /// `GET /v1/treasury/financial_accounts/{id}` — retrieve a financial
  /// account.
  pub async fn retrieve_treasury_financial_account(&self, id: &str) -> Result<TreasuryFinancialAccount> {
    require_non_empty(id, "financial account id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/treasury/financial_accounts/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/treasury/financial_accounts/{id}` — update a financial
  /// account.
  pub async fn update_treasury_financial_account(
    &self,
    id: &str,
    params: &Value,
  ) -> Result<TreasuryFinancialAccount> {
    require_non_empty(id, "financial account id")?;
    self
      .post_form(
        &format!("/v1/treasury/financial_accounts/{}", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/treasury/financial_accounts` — list financial accounts,
  /// optionally filtered by status.
  pub async fn list_treasury_financial_accounts(
    &self,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<TreasuryFinancialAccount>> {
    let mut params = Vec::new();
    push_query(&mut params, "status", status);
    push_limit(&mut params, limit);
    self.get_query("/v1/treasury/financial_accounts", &params).await
  }

  /// `POST /v1/treasury/financial_accounts/{id}/close` — close a financial
  /// account.
  pub async fn close_treasury_financial_account(
    &self,
    id: &str,
    params: &Value,
  ) -> Result<TreasuryFinancialAccount> {
    require_non_empty(id, "financial account id")?;
    self
      .post_form(
        &format!("/v1/treasury/financial_accounts/{}/close", urlencoding_encode(id)),
        params,
        None,
      )
      .await
  }

  /// `GET /v1/treasury/financial_accounts/{id}/features` — retrieve the
  /// financial account's features.
  pub async fn retrieve_treasury_financial_account_features(&self, id: &str) -> Result<Value> {
    require_non_empty(id, "financial account id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!(
          "/v1/treasury/financial_accounts/{}/features",
          urlencoding_encode(id)
        ),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/treasury/financial_accounts/{id}/features` — update the
  /// financial account's features.
  pub async fn update_treasury_financial_account_features(&self, id: &str, params: &Value) -> Result<Value> {
    require_non_empty(id, "financial account id")?;
    self
      .post_form(
        &format!(
          "/v1/treasury/financial_accounts/{}/features",
          urlencoding_encode(id)
        ),
        params,
        None,
      )
      .await
  }

  // ------------------------------------------------------------------
  // Transactions and entries
  // ------------------------------------------------------------------

  /// `GET /v1/treasury/transactions/{id}` — retrieve a transaction.
  pub async fn retrieve_treasury_transaction(&self, id: &str) -> Result<TreasuryTransaction> {
    require_non_empty(id, "transaction id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/treasury/transactions/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/treasury/transactions` — list transactions, optionally filtered
  /// by financial account or status.
  pub async fn list_treasury_transactions(
    &self,
    financial_account: Option<&str>,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<TreasuryTransaction>> {
    let mut params = Vec::new();
    push_query(&mut params, "financial_account", financial_account);
    push_query(&mut params, "status", status);
    push_limit(&mut params, limit);
    self.get_query("/v1/treasury/transactions", &params).await
  }

  /// `GET /v1/treasury/transaction_entries/{id}` — retrieve a transaction
  /// entry.
  pub async fn retrieve_treasury_transaction_entry(&self, id: &str) -> Result<TreasuryTransactionEntry> {
    require_non_empty(id, "transaction entry id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/treasury/transaction_entries/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/treasury/transaction_entries` — list transaction entries,
  /// optionally filtered by financial account or transaction.
  pub async fn list_treasury_transaction_entries(
    &self,
    financial_account: Option<&str>,
    transaction: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<TreasuryTransactionEntry>> {
    let mut params = Vec::new();
    push_query(&mut params, "financial_account", financial_account);
    push_query(&mut params, "transaction", transaction);
    push_limit(&mut params, limit);
    self.get_query("/v1/treasury/transaction_entries", &params).await
  }

  // ------------------------------------------------------------------
  // Outbound payments
  // ------------------------------------------------------------------

  /// `POST /v1/treasury/outbound_payments` — create an outbound payment.
  ///
  /// Required parameters: `amount`, `currency` and `financial_account`.
  pub async fn create_treasury_outbound_payment(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<TreasuryOutboundPayment> {
    validate_required(params, &["amount", "currency", "financial_account"])?;
    self
      .post_form("/v1/treasury/outbound_payments", params, idempotency_key)
      .await
  }

  /// `GET /v1/treasury/outbound_payments/{id}` — retrieve an outbound
  /// payment.
  pub async fn retrieve_treasury_outbound_payment(&self, id: &str) -> Result<TreasuryOutboundPayment> {
    require_non_empty(id, "outbound payment id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/treasury/outbound_payments/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/treasury/outbound_payments/{id}/cancel` — cancel an outbound
  /// payment.
  pub async fn cancel_treasury_outbound_payment(&self, id: &str) -> Result<TreasuryOutboundPayment> {
    require_non_empty(id, "outbound payment id")?;
    self
      .post_form(
        &format!("/v1/treasury/outbound_payments/{}/cancel", urlencoding_encode(id)),
        &serde_json::json!({}),
        None,
      )
      .await
  }

  /// `GET /v1/treasury/outbound_payments` — list outbound payments.
  pub async fn list_treasury_outbound_payments(
    &self,
    financial_account: Option<&str>,
    customer: Option<&str>,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<TreasuryOutboundPayment>> {
    let mut params = Vec::new();
    push_query(&mut params, "financial_account", financial_account);
    push_query(&mut params, "customer", customer);
    push_query(&mut params, "status", status);
    push_limit(&mut params, limit);
    self.get_query("/v1/treasury/outbound_payments", &params).await
  }

  // ------------------------------------------------------------------
  // Outbound transfers
  // ------------------------------------------------------------------

  /// `POST /v1/treasury/outbound_transfers` — create an outbound transfer.
  ///
  /// Required parameters: `amount`, `currency` and `financial_account`.
  pub async fn create_treasury_outbound_transfer(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<TreasuryOutboundTransfer> {
    validate_required(params, &["amount", "currency", "financial_account"])?;
    self
      .post_form("/v1/treasury/outbound_transfers", params, idempotency_key)
      .await
  }

  /// `GET /v1/treasury/outbound_transfers/{id}` — retrieve an outbound
  /// transfer.
  pub async fn retrieve_treasury_outbound_transfer(&self, id: &str) -> Result<TreasuryOutboundTransfer> {
    require_non_empty(id, "outbound transfer id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/treasury/outbound_transfers/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/treasury/outbound_transfers/{id}/cancel` — cancel an outbound
  /// transfer.
  pub async fn cancel_treasury_outbound_transfer(&self, id: &str) -> Result<TreasuryOutboundTransfer> {
    require_non_empty(id, "outbound transfer id")?;
    self
      .post_form(
        &format!(
          "/v1/treasury/outbound_transfers/{}/cancel",
          urlencoding_encode(id)
        ),
        &serde_json::json!({}),
        None,
      )
      .await
  }

  /// `GET /v1/treasury/outbound_transfers` — list outbound transfers.
  pub async fn list_treasury_outbound_transfers(
    &self,
    financial_account: Option<&str>,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<TreasuryOutboundTransfer>> {
    let mut params = Vec::new();
    push_query(&mut params, "financial_account", financial_account);
    push_query(&mut params, "status", status);
    push_limit(&mut params, limit);
    self.get_query("/v1/treasury/outbound_transfers", &params).await
  }

  // ------------------------------------------------------------------
  // Inbound transfers
  // ------------------------------------------------------------------

  /// `POST /v1/treasury/inbound_transfers` — create an inbound transfer.
  ///
  /// Required parameters: `amount`, `currency`, `financial_account` and
  /// `origin_payment_method`.
  pub async fn create_treasury_inbound_transfer(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<TreasuryInboundTransfer> {
    validate_required(
      params,
      &["amount", "currency", "financial_account", "origin_payment_method"],
    )?;
    self
      .post_form("/v1/treasury/inbound_transfers", params, idempotency_key)
      .await
  }

  /// `GET /v1/treasury/inbound_transfers/{id}` — retrieve an inbound
  /// transfer.
  pub async fn retrieve_treasury_inbound_transfer(&self, id: &str) -> Result<TreasuryInboundTransfer> {
    require_non_empty(id, "inbound transfer id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/treasury/inbound_transfers/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `POST /v1/treasury/inbound_transfers/{id}/cancel` — cancel an inbound
  /// transfer.
  pub async fn cancel_treasury_inbound_transfer(&self, id: &str) -> Result<TreasuryInboundTransfer> {
    require_non_empty(id, "inbound transfer id")?;
    self
      .post_form(
        &format!("/v1/treasury/inbound_transfers/{}/cancel", urlencoding_encode(id)),
        &serde_json::json!({}),
        None,
      )
      .await
  }

  /// `GET /v1/treasury/inbound_transfers` — list inbound transfers.
  pub async fn list_treasury_inbound_transfers(
    &self,
    financial_account: Option<&str>,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<TreasuryInboundTransfer>> {
    let mut params = Vec::new();
    push_query(&mut params, "financial_account", financial_account);
    push_query(&mut params, "status", status);
    push_limit(&mut params, limit);
    self.get_query("/v1/treasury/inbound_transfers", &params).await
  }

  // ------------------------------------------------------------------
  // Received credits and debits
  // ------------------------------------------------------------------

  /// `GET /v1/treasury/received_credits/{id}` — retrieve a received credit.
  pub async fn retrieve_treasury_received_credit(&self, id: &str) -> Result<TreasuryReceivedCredit> {
    require_non_empty(id, "received credit id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/treasury/received_credits/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/treasury/received_credits` — list received credits.
  pub async fn list_treasury_received_credits(
    &self,
    financial_account: Option<&str>,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<TreasuryReceivedCredit>> {
    let mut params = Vec::new();
    push_query(&mut params, "financial_account", financial_account);
    push_query(&mut params, "status", status);
    push_limit(&mut params, limit);
    self.get_query("/v1/treasury/received_credits", &params).await
  }

  /// `GET /v1/treasury/received_debits/{id}` — retrieve a received debit.
  pub async fn retrieve_treasury_received_debit(&self, id: &str) -> Result<TreasuryReceivedDebit> {
    require_non_empty(id, "received debit id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/treasury/received_debits/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/treasury/received_debits` — list received debits.
  pub async fn list_treasury_received_debits(
    &self,
    financial_account: Option<&str>,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<TreasuryReceivedDebit>> {
    let mut params = Vec::new();
    push_query(&mut params, "financial_account", financial_account);
    push_query(&mut params, "status", status);
    push_limit(&mut params, limit);
    self.get_query("/v1/treasury/received_debits", &params).await
  }

  // ------------------------------------------------------------------
  // Credit and debit reversals
  // ------------------------------------------------------------------

  /// `POST /v1/treasury/credit_reversals` — reverse a received credit.
  ///
  /// Required parameter: `received_credit`.
  pub async fn create_treasury_credit_reversal(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<TreasuryCreditReversal> {
    validate_required(params, &["received_credit"])?;
    self
      .post_form("/v1/treasury/credit_reversals", params, idempotency_key)
      .await
  }

  /// `GET /v1/treasury/credit_reversals/{id}` — retrieve a credit reversal.
  pub async fn retrieve_treasury_credit_reversal(&self, id: &str) -> Result<TreasuryCreditReversal> {
    require_non_empty(id, "credit reversal id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/treasury/credit_reversals/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/treasury/credit_reversals` — list credit reversals.
  pub async fn list_treasury_credit_reversals(
    &self,
    financial_account: Option<&str>,
    received_credit: Option<&str>,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<TreasuryCreditReversal>> {
    let mut params = Vec::new();
    push_query(&mut params, "financial_account", financial_account);
    push_query(&mut params, "received_credit", received_credit);
    push_query(&mut params, "status", status);
    push_limit(&mut params, limit);
    self.get_query("/v1/treasury/credit_reversals", &params).await
  }

  /// `POST /v1/treasury/debit_reversals` — reverse a received debit.
  ///
  /// Required parameter: `received_debit`.
  pub async fn create_treasury_debit_reversal(
    &self,
    params: &Value,
    idempotency_key: Option<&str>,
  ) -> Result<TreasuryDebitReversal> {
    validate_required(params, &["received_debit"])?;
    self
      .post_form("/v1/treasury/debit_reversals", params, idempotency_key)
      .await
  }

  /// `GET /v1/treasury/debit_reversals/{id}` — retrieve a debit reversal.
  pub async fn retrieve_treasury_debit_reversal(&self, id: &str) -> Result<TreasuryDebitReversal> {
    require_non_empty(id, "debit reversal id")?;
    let (status, response) = self
      .send(
        reqwest::Method::GET,
        &format!("/v1/treasury/debit_reversals/{}", urlencoding_encode(id)),
        None,
        None,
      )
      .await?;
    parse_json(status, &response)
  }

  /// `GET /v1/treasury/debit_reversals` — list debit reversals.
  pub async fn list_treasury_debit_reversals(
    &self,
    financial_account: Option<&str>,
    received_debit: Option<&str>,
    status: Option<&str>,
    limit: Option<i64>,
  ) -> Result<ListResponse<TreasuryDebitReversal>> {
    let mut params = Vec::new();
    push_query(&mut params, "financial_account", financial_account);
    push_query(&mut params, "received_debit", received_debit);
    push_query(&mut params, "status", status);
    push_limit(&mut params, limit);
    self.get_query("/v1/treasury/debit_reversals", &params).await
  }
}
