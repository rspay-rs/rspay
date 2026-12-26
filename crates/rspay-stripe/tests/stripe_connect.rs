//! End-to-end tests for Stripe Connect (accounts, account links, transfers,
//! reversals and application fees) against a local mock Stripe REST API.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::Error;
use rspay_stripe::{StripeClient, StripeConfig};

const SECRET_KEY: &str = "sk_test_51H8testsecretkey";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;
type Responses = Arc<Mutex<Vec<(u16, String)>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  method: String,
  path: String,
  idempotency_key: Option<String>,
  body: String,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  responses: Responses,
}

async fn mock_api(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let method = req.method().clone();
  let uri = req.uri().clone();
  let headers = req.hyper().headers().clone();
  let body = req.bytes().await.unwrap();
  let path = uri
    .path_and_query()
    .map_or_else(|| uri.path().to_string(), |pq| pq.as_str().to_string());
  state.captured.lock().unwrap().push(CapturedRequest {
    method: method.as_str().to_string(),
    path,
    idempotency_key: headers
      .get("idempotency-key")
      .and_then(|value| value.to_str().ok())
      .map(str::to_string),
    body: String::from_utf8_lossy(&body).into_owned(),
  });
  let (status, body) = {
    let mut responses = state.responses.lock().unwrap();
    if responses.len() > 1 {
      responses.remove(0)
    } else {
      responses.first().cloned().unwrap_or((200, "{}".to_string()))
    }
  };
  Response::builder()
    .status(StatusCode::from_u16(status).unwrap())
    .header_str("content-type", "application/json")
    .body(desirable::Body::from(body))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_api);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
}

fn setup(responses: Vec<(u16, &str)>) -> (MockState, Captured, Responses) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let responses: Responses = Arc::new(Mutex::new(
    responses
      .into_iter()
      .map(|(status, body)| (status, body.to_string()))
      .collect(),
  ));
  let state = MockState {
    captured: captured.clone(),
    responses: responses.clone(),
  };
  (state, captured, responses)
}

fn client_for(base_url: &str) -> StripeClient {
  StripeClient::new(StripeConfig::new(SECRET_KEY).unwrap().base_url(base_url)).unwrap()
}

fn form_fields(body: &str) -> HashMap<String, String> {
  form_urlencoded::parse(body.as_bytes())
    .map(|(key, value)| (key.into_owned(), value.into_owned()))
    .collect()
}

const ACCOUNT_RESPONSE: &str = r#"{
  "id": "acct_123",
  "object": "account",
  "type": "express",
  "country": "US",
  "email": "seller@example.com",
  "business_type": "individual",
  "capabilities": {"card_payments": "active", "transfers": "active"},
  "charges_enabled": true,
  "payouts_enabled": true,
  "details_submitted": true,
  "default_currency": "usd",
  "metadata": {"merchant_id": "M-1"},
  "created": 1735689600,
  "livemode": false
}"#;

const TRANSFER_RESPONSE: &str = r#"{
  "id": "tr_123",
  "object": "transfer",
  "amount": 5000,
  "amount_reversed": 0,
  "currency": "usd",
  "destination": "acct_123",
  "source_transaction": "ch_123",
  "transfer_group": "ORDER_1",
  "reversed": false,
  "description": "Seller payout",
  "metadata": {"out_trade_no": "ORDER_1"},
  "created": 1735689600,
  "livemode": false
}"#;

const REVERSAL_RESPONSE: &str = r#"{
  "id": "trr_123",
  "object": "transfer_reversal",
  "amount": 2000,
  "currency": "usd",
  "transfer": "tr_123",
  "destination_payment_refund": "pyr_123",
  "metadata": {"reason": "partial refund"},
  "created": 1735689700
}"#;

const FEE_RESPONSE: &str = r#"{
  "id": "fee_123",
  "object": "application_fee",
  "amount": 500,
  "amount_refunded": 0,
  "currency": "usd",
  "charge": "ch_123",
  "account": "acct_123",
  "application": "ca_123",
  "refunded": false,
  "created": 1735689600,
  "livemode": false
}"#;

const FEE_REFUND_RESPONSE: &str = r#"{
  "id": "fr_123",
  "object": "fee_refund",
  "amount": 100,
  "currency": "usd",
  "fee": "fee_123",
  "metadata": {"reason": "partial"},
  "created": 1735689700
}"#;

#[tokio::test]
async fn account_lifecycle_and_links() {
  let account_link = r#"{"object":"account_link","created":1735689600,"expires_at":1735693200,"url":"https://connect.stripe.com/setup/e/acct_123/abc"}"#;
  let login_link =
    r#"{"object":"login_link","created":1735689600,"url":"https://connect.stripe.com/express/abc"}"#;
  let deleted = r#"{"id":"acct_123","object":"account","deleted":true}"#;
  let list = format!(r#"{{"object":"list","has_more":false,"data":[{ACCOUNT_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, ACCOUNT_RESPONSE),
    (200, ACCOUNT_RESPONSE),
    (200, ACCOUNT_RESPONSE),
    (200, &list),
    (200, ACCOUNT_RESPONSE),
    (200, deleted),
    (200, account_link),
    (200, login_link),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_account(
      &serde_json::json!({
        "type": "express",
        "country": "US",
        "email": "seller@example.com",
        "capabilities": {"card_payments": {"requested": true}, "transfers": {"requested": true}},
        "metadata": {"merchant_id": "M-1"}
      }),
      Some("acct-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "acct_123");
  assert_eq!(created.account_type, "express");
  assert_eq!(created.country.as_deref(), Some("US"));
  assert_eq!(created.email.as_deref(), Some("seller@example.com"));
  assert!(created.charges_enabled);
  assert!(created.payouts_enabled);
  assert!(created.details_submitted);
  assert_eq!(created.capabilities.as_ref().unwrap()["transfers"], "active");
  assert_eq!(
    created.metadata.get("merchant_id").map(String::as_str),
    Some("M-1")
  );

  let retrieved = client.retrieve_account("acct_123").await.unwrap();
  assert_eq!(retrieved.id, "acct_123");

  let updated = client
    .update_account("acct_123", &serde_json::json!({"email": "new@example.com"}))
    .await
    .unwrap();
  assert_eq!(updated.id, "acct_123");

  let accounts = client.list_accounts(Some(5)).await.unwrap();
  assert_eq!(accounts.data.len(), 1);

  client
    .reject_account("acct_123", &serde_json::json!({"reason": "fraud"}))
    .await
    .unwrap();
  let deleted = client.delete_account("acct_123").await.unwrap();
  assert_eq!(deleted.deleted, Some(true));

  let link = client
    .create_account_link(&serde_json::json!({
      "account": "acct_123",
      "type": "account_onboarding",
      "refresh_url": "https://merchant.example.com/connect/refresh",
      "return_url": "https://merchant.example.com/connect/return"
    }))
    .await
    .unwrap();
  assert_eq!(link.url, "https://connect.stripe.com/setup/e/acct_123/abc");
  assert_eq!(link.expires_at, 1_735_693_200);

  let login = client.create_login_link("acct_123").await.unwrap();
  assert_eq!(login.url, "https://connect.stripe.com/express/abc");

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/accounts"),
      ("GET", "/v1/accounts/acct_123"),
      ("POST", "/v1/accounts/acct_123"),
      ("GET", "/v1/accounts?limit=5"),
      ("POST", "/v1/accounts/acct_123/reject"),
      ("DELETE", "/v1/accounts/acct_123"),
      ("POST", "/v1/account_links"),
      ("POST", "/v1/accounts/acct_123/login_links"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("acct-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("type").map(String::as_str), Some("express"));
  assert_eq!(fields.get("country").map(String::as_str), Some("US"));
  assert_eq!(
    fields.get("email").map(String::as_str),
    Some("seller@example.com")
  );
  assert_eq!(
    fields
      .get("capabilities[card_payments][requested]")
      .map(String::as_str),
    Some("true")
  );
  assert_eq!(
    fields.get("metadata[merchant_id]").map(String::as_str),
    Some("M-1")
  );
  let fields = form_fields(&captured[6].body);
  assert_eq!(fields.get("account").map(String::as_str), Some("acct_123"));
  assert_eq!(fields.get("type").map(String::as_str), Some("account_onboarding"));
  let fields = form_fields(&captured[4].body);
  assert_eq!(fields.get("reason").map(String::as_str), Some("fraud"));
}

#[tokio::test]
async fn transfer_and_reversal_lifecycle() {
  let list = format!(r#"{{"object":"list","has_more":false,"data":[{TRANSFER_RESPONSE}]}}"#);
  let reversal_list = format!(r#"{{"object":"list","has_more":false,"data":[{REVERSAL_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, TRANSFER_RESPONSE),
    (200, TRANSFER_RESPONSE),
    (200, TRANSFER_RESPONSE),
    (200, &list),
    (200, REVERSAL_RESPONSE),
    (200, REVERSAL_RESPONSE),
    (200, REVERSAL_RESPONSE),
    (200, &reversal_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_transfer(
      &serde_json::json!({
        "amount": 5000,
        "currency": "usd",
        "destination": "acct_123",
        "source_transaction": "ch_123",
        "transfer_group": "ORDER_1",
        "description": "Seller payout",
        "metadata": {"out_trade_no": "ORDER_1"}
      }),
      Some("transfer-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "tr_123");
  assert_eq!(created.amount, 5000);
  assert_eq!(created.destination.as_deref(), Some("acct_123"));
  assert_eq!(created.source_transaction.as_deref(), Some("ch_123"));
  assert_eq!(created.transfer_group.as_deref(), Some("ORDER_1"));
  assert!(!created.reversed);

  let retrieved = client.retrieve_transfer("tr_123").await.unwrap();
  assert_eq!(retrieved.id, "tr_123");

  let updated = client
    .update_transfer("tr_123", &serde_json::json!({"description": "Updated"}))
    .await
    .unwrap();
  assert_eq!(updated.id, "tr_123");

  let transfers = client
    .list_transfers(Some("acct_123"), Some("ORDER_1"), Some(10))
    .await
    .unwrap();
  assert_eq!(transfers.data.len(), 1);

  let reversal = client
    .create_transfer_reversal(
      "tr_123",
      &serde_json::json!({"amount": 2000, "refund_application_fee": true, "metadata": {"reason": "partial refund"}}),
      Some("reversal-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(reversal.id, "trr_123");
  assert_eq!(reversal.amount, 2000);
  assert_eq!(reversal.transfer.as_deref(), Some("tr_123"));
  assert_eq!(reversal.destination_payment_refund.as_deref(), Some("pyr_123"));

  let retrieved_reversal = client
    .retrieve_transfer_reversal("tr_123", "trr_123")
    .await
    .unwrap();
  assert_eq!(retrieved_reversal.id, "trr_123");

  let updated_reversal = client
    .update_transfer_reversal(
      "tr_123",
      "trr_123",
      &serde_json::json!({"metadata": {"reason": "updated"}}),
    )
    .await
    .unwrap();
  assert_eq!(updated_reversal.id, "trr_123");

  let reversals = client.list_transfer_reversals("tr_123", Some(5)).await.unwrap();
  assert_eq!(reversals.data.len(), 1);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/transfers"),
      ("GET", "/v1/transfers/tr_123"),
      ("POST", "/v1/transfers/tr_123"),
      (
        "GET",
        "/v1/transfers?destination=acct_123&transfer_group=ORDER_1&limit=10"
      ),
      ("POST", "/v1/transfers/tr_123/reversals"),
      ("GET", "/v1/transfers/tr_123/reversals/trr_123"),
      ("POST", "/v1/transfers/tr_123/reversals/trr_123"),
      ("GET", "/v1/transfers/tr_123/reversals?limit=5"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("transfer-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("amount").map(String::as_str), Some("5000"));
  assert_eq!(fields.get("currency").map(String::as_str), Some("usd"));
  assert_eq!(fields.get("destination").map(String::as_str), Some("acct_123"));
  assert_eq!(
    fields.get("source_transaction").map(String::as_str),
    Some("ch_123")
  );
  assert_eq!(fields.get("transfer_group").map(String::as_str), Some("ORDER_1"));
  assert_eq!(
    fields.get("metadata[out_trade_no]").map(String::as_str),
    Some("ORDER_1")
  );
  assert_eq!(captured[4].idempotency_key.as_deref(), Some("reversal-key-1"));
  let fields = form_fields(&captured[4].body);
  assert_eq!(fields.get("amount").map(String::as_str), Some("2000"));
  assert_eq!(
    fields.get("refund_application_fee").map(String::as_str),
    Some("true")
  );
  let fields = form_fields(&captured[6].body);
  assert_eq!(
    fields.get("metadata[reason]").map(String::as_str),
    Some("updated")
  );
}

#[tokio::test]
async fn application_fee_and_refund_endpoints() {
  let fee_list = format!(r#"{{"object":"list","has_more":false,"data":[{FEE_RESPONSE}]}}"#);
  let refund_list = format!(r#"{{"object":"list","has_more":false,"data":[{FEE_REFUND_RESPONSE}]}}"#);
  let refunded_fee = FEE_RESPONSE
    .replace(r#""amount_refunded": 0"#, r#""amount_refunded": 500"#)
    .replace(r#""refunded": false"#, r#""refunded": true"#);
  let (state, captured, _responses) = setup(vec![
    (200, FEE_RESPONSE),
    (200, &fee_list),
    (200, FEE_REFUND_RESPONSE),
    (200, FEE_REFUND_RESPONSE),
    (200, FEE_REFUND_RESPONSE),
    (200, &refund_list),
    (200, &refunded_fee),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let fee = client.retrieve_application_fee("fee_123").await.unwrap();
  assert_eq!(fee.id, "fee_123");
  assert_eq!(fee.amount, 500);
  assert_eq!(fee.charge.as_deref(), Some("ch_123"));
  assert_eq!(fee.account.as_deref(), Some("acct_123"));

  let fees = client
    .list_application_fees(Some("ch_123"), Some(10))
    .await
    .unwrap();
  assert_eq!(fees.data.len(), 1);

  let refund = client
    .create_application_fee_refund(
      "fee_123",
      &serde_json::json!({"amount": 100, "metadata": {"reason": "partial"}}),
      Some("fee-refund-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(refund.id, "fr_123");
  assert_eq!(refund.amount, 100);
  assert_eq!(refund.fee.as_deref(), Some("fee_123"));

  let retrieved = client
    .retrieve_application_fee_refund("fee_123", "fr_123")
    .await
    .unwrap();
  assert_eq!(retrieved.id, "fr_123");

  let updated = client
    .update_application_fee_refund(
      "fee_123",
      "fr_123",
      &serde_json::json!({"metadata": {"reason": "updated"}}),
    )
    .await
    .unwrap();
  assert_eq!(updated.id, "fr_123");

  let refunds = client
    .list_application_fee_refunds("fee_123", Some(5))
    .await
    .unwrap();
  assert_eq!(refunds.data.len(), 1);

  let legacy = client
    .refund_application_fee("fee_123", &serde_json::json!({"amount": 500}))
    .await
    .unwrap();
  assert!(legacy.refunded);
  assert_eq!(legacy.amount_refunded, 500);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("GET", "/v1/application_fees/fee_123"),
      ("GET", "/v1/application_fees?charge=ch_123&limit=10"),
      ("POST", "/v1/application_fees/fee_123/refunds"),
      ("GET", "/v1/application_fees/fee_123/refunds/fr_123"),
      ("POST", "/v1/application_fees/fee_123/refunds/fr_123"),
      ("GET", "/v1/application_fees/fee_123/refunds?limit=5"),
      ("POST", "/v1/application_fees/fee_123/refund"),
    ]
  );
  assert_eq!(captured[2].idempotency_key.as_deref(), Some("fee-refund-key-1"));
  let fields = form_fields(&captured[2].body);
  assert_eq!(fields.get("amount").map(String::as_str), Some("100"));
  assert_eq!(
    fields.get("metadata[reason]").map(String::as_str),
    Some("partial")
  );
  let fields = form_fields(&captured[6].body);
  assert_eq!(fields.get("amount").map(String::as_str), Some("500"));
}

#[tokio::test]
async fn connect_validation_rejects_missing_or_empty_fields() {
  let (state, captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  // account link requires account, type, refresh_url and return_url.
  for params in [
    serde_json::json!({"type": "account_onboarding", "refresh_url": "https://a", "return_url": "https://b"}),
    serde_json::json!({"account": "acct_123", "refresh_url": "https://a", "return_url": "https://b"}),
    serde_json::json!({"account": "acct_123", "type": "account_onboarding", "return_url": "https://b"}),
    serde_json::json!({"account": "acct_123", "type": "account_onboarding", "refresh_url": "https://a"}),
  ] {
    let err = client.create_account_link(&params).await.unwrap_err();
    assert!(matches!(err, Error::InvalidParam(_)), "got {err:?}");
  }

  // transfer requires amount, currency and destination.
  for params in [
    serde_json::json!({"currency": "usd", "destination": "acct_123"}),
    serde_json::json!({"amount": 5000, "destination": "acct_123"}),
    serde_json::json!({"amount": 5000, "currency": "usd"}),
  ] {
    let err = client.create_transfer(&params, None).await.unwrap_err();
    assert!(matches!(err, Error::InvalidParam(_)), "got {err:?}");
  }

  assert!(matches!(
    client.retrieve_account(" ").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.create_login_link("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_transfer("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_transfer_reversal("tr_123", "").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.list_transfer_reversals("", None).await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_application_fee("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.list_application_fee_refunds("", None).await.unwrap_err(),
    Error::InvalidParam(_)
  ));

  // No requests were issued for rejected calls.
  assert!(captured.lock().unwrap().is_empty());
}
