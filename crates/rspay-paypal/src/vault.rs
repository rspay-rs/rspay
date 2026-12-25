//! PayPal Payment Tokens v3 (vault) APIs.
//!
//! - Setup tokens: create / retrieve
//! - Payment tokens: create / list / retrieve / delete

use rspay_core::{Error, Result};
use serde_json::Value;

use crate::client::{PaypalClient, with_query};
use crate::models::{PaymentToken, PaymentTokenList, SetupToken};

impl PaypalClient {
  /// `POST /v3/vault/payment-tokens` — create a payment token from a payment
  /// source (e.g. a setup token).
  pub async fn create_payment_token(&self, body: Value) -> Result<PaymentToken> {
    let value = self.post_json("/v3/vault/payment-tokens", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/vault/payment-tokens` — list payment tokens for a customer.
  ///
  /// `total_required` adds `total_items` / `total_pages` to the response.
  pub async fn list_payment_tokens(
    &self,
    customer_id: &str,
    total_required: bool,
  ) -> Result<PaymentTokenList> {
    if customer_id.trim().is_empty() {
      return Err(Error::invalid_param("customer_id must not be empty"));
    }
    let mut query = vec![("customer_id", customer_id)];
    if total_required {
      query.push(("total_required", "true"));
    }
    let path = with_query("/v3/vault/payment-tokens", &query);
    let value = self.get_json(&path).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/vault/payment-tokens/{id}` — retrieve a payment token.
  pub async fn payment_token_detail(&self, token_id: &str) -> Result<PaymentToken> {
    if token_id.trim().is_empty() {
      return Err(Error::invalid_param("token_id must not be empty"));
    }
    let value = self
      .get_json(&format!("/v3/vault/payment-tokens/{token_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `DELETE /v3/vault/payment-tokens/{id}` — delete a payment token.
  pub async fn delete_payment_token(&self, token_id: &str) -> Result<()> {
    if token_id.trim().is_empty() {
      return Err(Error::invalid_param("token_id must not be empty"));
    }
    self
      .delete_no_content(&format!("/v3/vault/payment-tokens/{token_id}"))
      .await
  }

  /// `POST /v3/vault/setup-tokens` — create a setup token to vault a payment
  /// source.
  pub async fn create_setup_token(&self, body: Value) -> Result<SetupToken> {
    let value = self.post_json("/v3/vault/setup-tokens", body).await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `GET /v3/vault/setup-tokens/{id}` — retrieve a setup token.
  pub async fn setup_token_detail(&self, setup_token_id: &str) -> Result<SetupToken> {
    if setup_token_id.trim().is_empty() {
      return Err(Error::invalid_param("setup_token_id must not be empty"));
    }
    let value = self
      .get_json(&format!("/v3/vault/setup-tokens/{setup_token_id}"))
      .await?;
    Ok(serde_json::from_value(value)?)
  }
}
