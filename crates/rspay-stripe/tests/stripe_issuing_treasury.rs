//! End-to-end tests for Stripe Issuing and Treasury against a local mock
//! Stripe REST API.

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

const AUTHORIZATION_RESPONSE: &str = r#"{
  "id": "iauth_123",
  "object": "issuing.authorization",
  "amount": 5000,
  "approved": true,
  "authorization_method": "chip",
  "balance_transactions": [],
  "card": "ic_123",
  "cardholder": "ich_123",
  "currency": "usd",
  "merchant_amount": 5000,
  "merchant_currency": "usd",
  "merchant_data": {"name": "Coffee Shop", "category": "eating_places_restaurants"},
  "metadata": {"order": "1"},
  "network_data": {"authorization_id": "auth_1"},
  "request_history": [],
  "status": "pending",
  "transactions": [],
  "wallet": null,
  "created": 1735689600,
  "livemode": false
}"#;

const CARDHOLDER_RESPONSE: &str = r#"{
  "id": "ich_123",
  "object": "issuing.cardholder",
  "billing": {"address": {"line1": "123 Market St", "city": "San Francisco", "state": "CA", "postal_code": "94103", "country": "US"}},
  "email": "buyer@example.com",
  "name": "Buyer",
  "phone_number": "+15555550100",
  "preferred_locales": ["en-US"],
  "status": "active",
  "type": "individual",
  "metadata": {"team": "ops"},
  "created": 1735689600,
  "livemode": false
}"#;

const CARD_RESPONSE: &str = r#"{
  "id": "ic_123",
  "object": "issuing.card",
  "brand": "Visa",
  "cardholder": "ich_123",
  "currency": "usd",
  "exp_month": 12,
  "exp_year": 2030,
  "last4": "4242",
  "number": "4242424242424242",
  "cvc": "123",
  "status": "active",
  "type": "virtual",
  "spending_controls": {"spending_limits": [{"amount": 10000, "interval": "all_time"}]},
  "metadata": {"purpose": "expenses"},
  "created": 1735689600,
  "livemode": false
}"#;

const DISPUTE_RESPONSE: &str = r#"{
  "id": "idp_123",
  "object": "issuing.dispute",
  "amount": 5000,
  "balance_transactions": [],
  "currency": "usd",
  "evidence": {"reason": "fraudulent", "additional_documentation": "file_123"},
  "metadata": {"case": "1"},
  "status": "unsubmitted",
  "transaction": "ipi_123",
  "created": 1735689600,
  "livemode": false
}"#;

const TRANSACTION_RESPONSE: &str = r#"{
  "id": "ipi_123",
  "object": "issuing.transaction",
  "amount": -5000,
  "authorization": "iauth_123",
  "balance_transaction": "txn_123",
  "card": "ic_123",
  "cardholder": "ich_123",
  "currency": "usd",
  "merchant_amount": -5000,
  "merchant_currency": "usd",
  "merchant_data": {"name": "Coffee Shop"},
  "metadata": {},
  "type": "capture",
  "wallet": null,
  "created": 1735689600,
  "livemode": false
}"#;

const TOKEN_RESPONSE: &str = r#"{
  "id": "ic_tkn_123",
  "object": "issuing.token",
  "card": "ic_123",
  "device_fingerprint": "fp_123",
  "last4": "4242",
  "network": "visa",
  "network_data": {"token_reference_id": "ref_1"},
  "network_updated_at": 1735689600,
  "status": "active",
  "wallet_provider": "apple_pay",
  "created": 1735689600,
  "livemode": false
}"#;

const FINANCIAL_ACCOUNT_RESPONSE: &str = r#"{
  "id": "fa_123",
  "object": "treasury.financial_account",
  "active_features": ["inbound_transfers", "outbound_payments"],
  "balance": {"cash": {"usd": 10000}, "inbound_pending": {"usd": 0}, "outbound_pending": {"usd": 0}},
  "country": "US",
  "financial_addresses": [{"type": "aba", "aba": {"account_number": "123456789", "routing_number": "021000021"}}],
  "is_default": true,
  "metadata": {"entity": "us"},
  "nickname": "Treasury USD",
  "pending_features": [],
  "restricted_features": [],
  "status": "open",
  "supported_currencies": ["usd"],
  "created": 1735689600,
  "livemode": false
}"#;

const FINANCIAL_ACCOUNT_FEATURES_RESPONSE: &str = r#"{
  "object": "treasury.financial_account_features",
  "card_issuing": {"requested": true, "status": "active"},
  "inbound_transfers": {"requested": true, "status": "active"},
  "outbound_payments": {"requested": true, "status": "active"},
  "outbound_transfers": {"requested": false, "status": "restricted"}
}"#;

const TREASURY_TRANSACTION_RESPONSE: &str = r#"{
  "id": "tr_123",
  "object": "treasury.transaction",
  "amount": 10000,
  "balance_impact": {"cash": 10000, "inbound_pending": 0, "outbound_pending": 0},
  "currency": "usd",
  "description": "Inbound transfer",
  "financial_account": "fa_123",
  "flow": "ibt_123",
  "flow_type": "inbound_transfer",
  "status": "posted",
  "status_transitions": {"posted_at": 1735689700},
  "created": 1735689600,
  "livemode": false
}"#;

const TREASURY_ENTRY_RESPONSE: &str = r#"{
  "id": "trx_123",
  "object": "treasury.transaction_entry",
  "balance_impact": {"cash": 10000, "inbound_pending": -10000, "outbound_pending": 0},
  "currency": "usd",
  "effective_at": 1735689700,
  "financial_account": "fa_123",
  "flow": "ibt_123",
  "flow_type": "inbound_transfer",
  "transaction": "tr_123",
  "type": "credit",
  "created": 1735689600,
  "livemode": false
}"#;

const OUTBOUND_PAYMENT_RESPONSE: &str = r#"{
  "id": "obp_123",
  "object": "treasury.outbound_payment",
  "amount": 5000,
  "cancelable": true,
  "currency": "usd",
  "customer": "cus_123",
  "description": "Payout to seller",
  "destination_payment_method": "pm_123",
  "expected_arrival_date": 1735776000,
  "financial_account": "fa_123",
  "hosted_regulatory_receipt_url": "https://pay.stripe.com/receipts/obp_123",
  "metadata": {"order": "1"},
  "statement_descriptor": "STRIPE PAYOUT",
  "status": "processing",
  "status_transitions": {"processing_at": 1735689600},
  "transaction": "tr_123",
  "created": 1735689600,
  "livemode": false
}"#;

const OUTBOUND_TRANSFER_RESPONSE: &str = r#"{
  "id": "obt_123",
  "object": "treasury.outbound_transfer",
  "amount": 3000,
  "cancelable": true,
  "currency": "usd",
  "description": "Transfer to bank",
  "destination_payment_method": "ba_123",
  "expected_arrival_date": 1735776000,
  "financial_account": "fa_123",
  "hosted_regulatory_receipt_url": "https://pay.stripe.com/receipts/obt_123",
  "metadata": {},
  "statement_descriptor": "STRIPE TRANSFER",
  "status": "processing",
  "status_transitions": {"processing_at": 1735689600},
  "transaction": "tr_124",
  "created": 1735689600,
  "livemode": false
}"#;

const INBOUND_TRANSFER_RESPONSE: &str = r#"{
  "id": "ibt_123",
  "object": "treasury.inbound_transfer",
  "amount": 10000,
  "cancelable": true,
  "currency": "usd",
  "description": "Top up",
  "financial_account": "fa_123",
  "hosted_regulatory_receipt_url": "https://pay.stripe.com/receipts/ibt_123",
  "metadata": {},
  "origin_payment_method": "pm_123",
  "origin_payment_method_details": {"type": "us_bank_account"},
  "returned": false,
  "statement_descriptor": "STRIPE TOP UP",
  "status": "processing",
  "status_transitions": {"processing_at": 1735689600},
  "transaction": "tr_125",
  "created": 1735689600,
  "livemode": false
}"#;

const RECEIVED_CREDIT_RESPONSE: &str = r#"{
  "id": "rc_123",
  "object": "treasury.received_credit",
  "amount": 10000,
  "currency": "usd",
  "description": "ACH credit",
  "financial_account": "fa_123",
  "hosted_regulatory_receipt_url": "https://pay.stripe.com/receipts/rc_123",
  "network": "ach",
  "status": "succeeded",
  "transaction": "tr_126",
  "created": 1735689600,
  "livemode": false
}"#;

const RECEIVED_DEBIT_RESPONSE: &str = r#"{
  "id": "rd_123",
  "object": "treasury.received_debit",
  "amount": 2000,
  "currency": "usd",
  "description": "ACH debit",
  "financial_account": "fa_123",
  "hosted_regulatory_receipt_url": "https://pay.stripe.com/receipts/rd_123",
  "network": "ach",
  "status": "succeeded",
  "transaction": "tr_127",
  "created": 1735689600,
  "livemode": false
}"#;

const CREDIT_REVERSAL_RESPONSE: &str = r#"{
  "id": "credrev_123",
  "object": "treasury.credit_reversal",
  "amount": 10000,
  "currency": "usd",
  "financial_account": "fa_123",
  "hosted_regulatory_receipt_url": "https://pay.stripe.com/receipts/credrev_123",
  "metadata": {},
  "network": "ach",
  "received_credit": "rc_123",
  "status": "posted",
  "status_transitions": {"posted_at": 1735689700},
  "transaction": "tr_128",
  "created": 1735689600,
  "livemode": false
}"#;

const DEBIT_REVERSAL_RESPONSE: &str = r#"{
  "id": "debrev_123",
  "object": "treasury.debit_reversal",
  "amount": 2000,
  "currency": "usd",
  "financial_account": "fa_123",
  "hosted_regulatory_receipt_url": "https://pay.stripe.com/receipts/debrev_123",
  "metadata": {},
  "network": "ach",
  "received_debit": "rd_123",
  "status": "posted",
  "status_transitions": {"posted_at": 1735689700},
  "transaction": "tr_129",
  "created": 1735689600,
  "livemode": false
}"#;

#[tokio::test]
async fn issuing_authorizations_and_cardholders() {
  let auth_list = format!(r#"{{"object":"list","has_more":false,"data":[{AUTHORIZATION_RESPONSE}]}}"#);
  let holder_list = format!(r#"{{"object":"list","has_more":false,"data":[{CARDHOLDER_RESPONSE}]}}"#);
  let approved = AUTHORIZATION_RESPONSE.replace(r#""status": "pending""#, r#""status": "closed""#);
  let (state, captured, _responses) = setup(vec![
    (200, &auth_list),
    (200, AUTHORIZATION_RESPONSE),
    (200, AUTHORIZATION_RESPONSE),
    (200, &approved),
    (200, AUTHORIZATION_RESPONSE),
    (200, CARDHOLDER_RESPONSE),
    (200, CARDHOLDER_RESPONSE),
    (200, CARDHOLDER_RESPONSE),
    (200, &holder_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let authorizations = client
    .list_issuing_authorizations(Some("ic_123"), Some("ich_123"), Some("pending"), Some(10))
    .await
    .unwrap();
  assert_eq!(authorizations.data.len(), 1);
  let auth = &authorizations.data[0];
  assert_eq!(auth.id, "iauth_123");
  assert_eq!(auth.amount, 5000);
  assert_eq!(auth.approved, Some(true));
  assert_eq!(auth.authorization_method, "chip");
  assert_eq!(auth.card.as_deref(), Some("ic_123"));
  assert_eq!(auth.cardholder.as_deref(), Some("ich_123"));
  assert_eq!(auth.merchant_data.as_ref().unwrap()["name"], "Coffee Shop");
  assert_eq!(auth.status, "pending");

  let retrieved = client.retrieve_issuing_authorization("iauth_123").await.unwrap();
  assert_eq!(retrieved.id, "iauth_123");

  let updated = client
    .update_issuing_authorization("iauth_123", &serde_json::json!({"metadata": {"order": "1"}}))
    .await
    .unwrap();
  assert_eq!(updated.id, "iauth_123");

  let approved = client
    .approve_issuing_authorization(
      "iauth_123",
      &serde_json::json!({"amount": 5000, "metadata": {"approved_by": "risk"}}),
    )
    .await
    .unwrap();
  assert_eq!(approved.status, "closed");

  let declined = client
    .decline_issuing_authorization("iauth_123", &serde_json::json!({"metadata": {"reason": "fraud"}}))
    .await
    .unwrap();
  assert_eq!(declined.id, "iauth_123");

  let holder = client
    .create_issuing_cardholder(
      &serde_json::json!({
        "billing": {"address": {"line1": "123 Market St", "city": "San Francisco", "state": "CA", "postal_code": "94103", "country": "US"}},
        "name": "Buyer",
        "email": "buyer@example.com",
        "phone_number": "+15555550100",
        "type": "individual",
        "metadata": {"team": "ops"}
      }),
      Some("cardholder-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(holder.id, "ich_123");
  assert_eq!(holder.name, "Buyer");
  assert_eq!(holder.email.as_deref(), Some("buyer@example.com"));
  assert_eq!(holder.cardholder_type, "individual");
  assert_eq!(holder.status, "active");
  assert_eq!(
    holder.billing.as_ref().unwrap()["address"]["city"],
    "San Francisco"
  );
  assert_eq!(holder.metadata.get("team").map(String::as_str), Some("ops"));

  let retrieved = client.retrieve_issuing_cardholder("ich_123").await.unwrap();
  assert_eq!(retrieved.id, "ich_123");

  let updated = client
    .update_issuing_cardholder("ich_123", &serde_json::json!({"phone_number": "+15555550101"}))
    .await
    .unwrap();
  assert_eq!(updated.id, "ich_123");

  let holders = client
    .list_issuing_cardholders(Some("buyer@example.com"), Some("active"), Some(10))
    .await
    .unwrap();
  assert_eq!(holders.data.len(), 1);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      (
        "GET",
        "/v1/issuing/authorizations?card=ic_123&cardholder=ich_123&status=pending&limit=10"
      ),
      ("GET", "/v1/issuing/authorizations/iauth_123"),
      ("POST", "/v1/issuing/authorizations/iauth_123"),
      ("POST", "/v1/issuing/authorizations/iauth_123/approve"),
      ("POST", "/v1/issuing/authorizations/iauth_123/decline"),
      ("POST", "/v1/issuing/cardholders"),
      ("GET", "/v1/issuing/cardholders/ich_123"),
      ("POST", "/v1/issuing/cardholders/ich_123"),
      (
        "GET",
        "/v1/issuing/cardholders?email=buyer%40example.com&status=active&limit=10"
      ),
    ]
  );
  let fields = form_fields(&captured[3].body);
  assert_eq!(fields.get("amount").map(String::as_str), Some("5000"));
  assert_eq!(
    fields.get("metadata[approved_by]").map(String::as_str),
    Some("risk")
  );
  let fields = form_fields(&captured[4].body);
  assert_eq!(fields.get("metadata[reason]").map(String::as_str), Some("fraud"));
  assert_eq!(captured[5].idempotency_key.as_deref(), Some("cardholder-key-1"));
  let fields = form_fields(&captured[5].body);
  assert_eq!(fields.get("name").map(String::as_str), Some("Buyer"));
  assert_eq!(
    fields.get("billing[address][city]").map(String::as_str),
    Some("San Francisco")
  );
  assert_eq!(fields.get("type").map(String::as_str), Some("individual"));
  assert_eq!(fields.get("metadata[team]").map(String::as_str), Some("ops"));
}

#[tokio::test]
async fn issuing_cards_disputes_transactions_and_tokens() {
  let card_list = format!(r#"{{"object":"list","has_more":false,"data":[{CARD_RESPONSE}]}}"#);
  let dispute_list = format!(r#"{{"object":"list","has_more":false,"data":[{DISPUTE_RESPONSE}]}}"#);
  let txn_list = format!(r#"{{"object":"list","has_more":false,"data":[{TRANSACTION_RESPONSE}]}}"#);
  let token_list = format!(r#"{{"object":"list","has_more":false,"data":[{TOKEN_RESPONSE}]}}"#);
  let canceled_card = CARD_RESPONSE
    .replace(r#""status": "active""#, r#""status": "canceled""#)
    .replace(
      r#""cvc": "123","#,
      r#""cvc": "123", "cancellation_reason": "lost","#,
    );
  let suspended_token = TOKEN_RESPONSE.replace(r#""status": "active""#, r#""status": "suspended""#);
  let submitted = DISPUTE_RESPONSE.replace(r#""status": "unsubmitted""#, r#""status": "submitted""#);
  let (state, captured, _responses) = setup(vec![
    (200, CARD_RESPONSE),
    (200, CARD_RESPONSE),
    (200, &canceled_card),
    (200, &card_list),
    (200, DISPUTE_RESPONSE),
    (200, DISPUTE_RESPONSE),
    (200, DISPUTE_RESPONSE),
    (200, &dispute_list),
    (200, &submitted),
    (200, TRANSACTION_RESPONSE),
    (200, TRANSACTION_RESPONSE),
    (200, &txn_list),
    (200, TOKEN_RESPONSE),
    (200, &suspended_token),
    (200, &token_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let card = client
    .create_issuing_card(
      &serde_json::json!({
        "cardholder": "ich_123",
        "currency": "usd",
        "type": "virtual",
        "spending_controls": {
          "spending_limits": [{"amount": 10000, "interval": "all_time"}]
        },
        "metadata": {"purpose": "expenses"}
      }),
      Some("card-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(card.id, "ic_123");
  assert_eq!(card.brand, "Visa");
  assert_eq!(card.cardholder.as_deref(), Some("ich_123"));
  assert_eq!(card.card_type, "virtual");
  assert_eq!(card.status, "active");
  assert_eq!(card.last4, "4242");
  assert_eq!(card.exp_month, 12);
  assert_eq!(card.exp_year, 2030);
  assert_eq!(card.number.as_deref(), Some("4242424242424242"));
  assert_eq!(card.cvc.as_deref(), Some("123"));
  assert_eq!(
    card.spending_controls.as_ref().unwrap()["spending_limits"][0]["amount"],
    10000
  );

  let retrieved_card = client.retrieve_issuing_card("ic_123").await.unwrap();
  assert_eq!(retrieved_card.id, "ic_123");

  let canceled = client
    .update_issuing_card(
      "ic_123",
      &serde_json::json!({"status": "canceled", "cancellation_reason": "lost"}),
    )
    .await
    .unwrap();
  assert_eq!(canceled.status, "canceled");
  assert_eq!(canceled.cancellation_reason.as_deref(), Some("lost"));

  let cards = client
    .list_issuing_cards(Some("ich_123"), Some(10))
    .await
    .unwrap();
  assert_eq!(cards.data.len(), 1);

  let dispute = client
    .create_issuing_dispute(
      &serde_json::json!({
        "transaction": "ipi_123",
        "evidence": {"reason": "fraudulent"},
        "metadata": {"case": "1"}
      }),
      Some("dispute-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(dispute.id, "idp_123");
  assert_eq!(dispute.amount, 5000);
  assert_eq!(dispute.status, "unsubmitted");
  assert_eq!(dispute.transaction.as_deref(), Some("ipi_123"));
  assert_eq!(dispute.evidence.as_ref().unwrap()["reason"], "fraudulent");

  let retrieved_dispute = client.retrieve_issuing_dispute("idp_123").await.unwrap();
  assert_eq!(retrieved_dispute.id, "idp_123");

  let updated_dispute = client
    .update_issuing_dispute(
      "idp_123",
      &serde_json::json!({"evidence": {"additional_documentation": "file_123"}, "metadata": {"case": "1"}}),
    )
    .await
    .unwrap();
  assert_eq!(updated_dispute.id, "idp_123");

  let disputes = client
    .list_issuing_disputes(Some("unsubmitted"), Some("ipi_123"), Some(10))
    .await
    .unwrap();
  assert_eq!(disputes.data.len(), 1);

  let submitted = client
    .submit_issuing_dispute("idp_123", &serde_json::json!({}))
    .await
    .unwrap();
  assert_eq!(submitted.status, "submitted");

  let txn = client.retrieve_issuing_transaction("ipi_123").await.unwrap();
  assert_eq!(txn.id, "ipi_123");
  assert_eq!(txn.amount, -5000);
  assert_eq!(txn.transaction_type, "capture");
  assert_eq!(txn.authorization.as_deref(), Some("iauth_123"));
  assert_eq!(txn.card.as_deref(), Some("ic_123"));

  let updated_txn = client
    .update_issuing_transaction(
      "ipi_123",
      &serde_json::json!({"metadata": {"note": "reconciled"}}),
    )
    .await
    .unwrap();
  assert_eq!(updated_txn.id, "ipi_123");

  let txns = client
    .list_issuing_transactions(Some("ic_123"), Some("ich_123"), Some("capture"), Some(10))
    .await
    .unwrap();
  assert_eq!(txns.data.len(), 1);

  let token = client.retrieve_issuing_token("ic_tkn_123").await.unwrap();
  assert_eq!(token.id, "ic_tkn_123");
  assert_eq!(token.card.as_deref(), Some("ic_123"));
  assert_eq!(token.wallet_provider.as_deref(), Some("apple_pay"));
  assert_eq!(token.status, "active");

  let suspended = client
    .update_issuing_token("ic_tkn_123", "suspended")
    .await
    .unwrap();
  assert_eq!(suspended.status, "suspended");

  let tokens = client
    .list_issuing_tokens(Some("ic_123"), Some("active"), Some(10))
    .await
    .unwrap();
  assert_eq!(tokens.data.len(), 1);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/issuing/cards"),
      ("GET", "/v1/issuing/cards/ic_123"),
      ("POST", "/v1/issuing/cards/ic_123"),
      ("GET", "/v1/issuing/cards?cardholder=ich_123&limit=10"),
      ("POST", "/v1/issuing/disputes"),
      ("GET", "/v1/issuing/disputes/idp_123"),
      ("POST", "/v1/issuing/disputes/idp_123"),
      (
        "GET",
        "/v1/issuing/disputes?status=unsubmitted&transaction=ipi_123&limit=10"
      ),
      ("POST", "/v1/issuing/disputes/idp_123/submit"),
      ("GET", "/v1/issuing/transactions/ipi_123"),
      ("POST", "/v1/issuing/transactions/ipi_123"),
      (
        "GET",
        "/v1/issuing/transactions?card=ic_123&cardholder=ich_123&type=capture&limit=10"
      ),
      ("GET", "/v1/issuing/tokens/ic_tkn_123"),
      ("POST", "/v1/issuing/tokens/ic_tkn_123"),
      ("GET", "/v1/issuing/tokens?card=ic_123&status=active&limit=10"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("card-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("cardholder").map(String::as_str), Some("ich_123"));
  assert_eq!(fields.get("currency").map(String::as_str), Some("usd"));
  assert_eq!(fields.get("type").map(String::as_str), Some("virtual"));
  assert_eq!(
    fields
      .get("spending_controls[spending_limits][0][amount]")
      .map(String::as_str),
    Some("10000")
  );
  let fields = form_fields(&captured[2].body);
  assert_eq!(fields.get("status").map(String::as_str), Some("canceled"));
  assert_eq!(
    fields.get("cancellation_reason").map(String::as_str),
    Some("lost")
  );
  assert_eq!(captured[4].idempotency_key.as_deref(), Some("dispute-key-1"));
  let fields = form_fields(&captured[4].body);
  assert_eq!(fields.get("transaction").map(String::as_str), Some("ipi_123"));
  assert_eq!(
    fields.get("evidence[reason]").map(String::as_str),
    Some("fraudulent")
  );
  let fields = form_fields(&captured[6].body);
  assert_eq!(
    fields
      .get("evidence[additional_documentation]")
      .map(String::as_str),
    Some("file_123")
  );
  let fields = form_fields(&captured[10].body);
  assert_eq!(
    fields.get("metadata[note]").map(String::as_str),
    Some("reconciled")
  );
  let fields = form_fields(&captured[13].body);
  assert_eq!(fields.get("status").map(String::as_str), Some("suspended"));
}

#[tokio::test]
async fn treasury_financial_accounts_and_ledger() {
  let fa_list = format!(r#"{{"object":"list","has_more":false,"data":[{FINANCIAL_ACCOUNT_RESPONSE}]}}"#);
  let txn_list = format!(r#"{{"object":"list","has_more":false,"data":[{TREASURY_TRANSACTION_RESPONSE}]}}"#);
  let entry_list = format!(r#"{{"object":"list","has_more":false,"data":[{TREASURY_ENTRY_RESPONSE}]}}"#);
  let closed = FINANCIAL_ACCOUNT_RESPONSE.replace(r#""status": "open""#, r#""status": "closed""#);
  let (state, captured, _responses) = setup(vec![
    (200, FINANCIAL_ACCOUNT_RESPONSE),
    (200, FINANCIAL_ACCOUNT_RESPONSE),
    (200, FINANCIAL_ACCOUNT_RESPONSE),
    (200, &fa_list),
    (200, FINANCIAL_ACCOUNT_FEATURES_RESPONSE),
    (200, FINANCIAL_ACCOUNT_FEATURES_RESPONSE),
    (200, &closed),
    (200, TREASURY_TRANSACTION_RESPONSE),
    (200, &txn_list),
    (200, TREASURY_ENTRY_RESPONSE),
    (200, &entry_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let fa = client
    .create_treasury_financial_account(
      &serde_json::json!({
        "supported_currencies": ["usd"],
        "features": {"card_issuing": {"requested": true}},
        "nickname": "Treasury USD",
        "metadata": {"entity": "us"}
      }),
      Some("fa-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(fa.id, "fa_123");
  assert_eq!(fa.country, "US");
  assert_eq!(fa.status, "open");
  assert!(fa.is_default);
  assert_eq!(fa.supported_currencies, vec!["usd"]);
  assert_eq!(fa.nickname.as_deref(), Some("Treasury USD"));
  assert_eq!(fa.balance.as_ref().unwrap()["cash"]["usd"], 10000);
  assert_eq!(fa.financial_addresses[0]["type"], "aba");
  assert_eq!(fa.metadata.get("entity").map(String::as_str), Some("us"));

  let retrieved = client
    .retrieve_treasury_financial_account("fa_123")
    .await
    .unwrap();
  assert_eq!(retrieved.id, "fa_123");

  let updated = client
    .update_treasury_financial_account("fa_123", &serde_json::json!({"nickname": "Treasury 2"}))
    .await
    .unwrap();
  assert_eq!(updated.id, "fa_123");

  let accounts = client
    .list_treasury_financial_accounts(Some("open"), Some(10))
    .await
    .unwrap();
  assert_eq!(accounts.data.len(), 1);

  let features = client
    .retrieve_treasury_financial_account_features("fa_123")
    .await
    .unwrap();
  assert_eq!(features["card_issuing"]["status"], "active");
  assert_eq!(features["outbound_transfers"]["requested"], false);

  let updated_features = client
    .update_treasury_financial_account_features(
      "fa_123",
      &serde_json::json!({"card_issuing": {"requested": true}}),
    )
    .await
    .unwrap();
  assert_eq!(updated_features["card_issuing"]["requested"], true);

  let closed = client
    .close_treasury_financial_account("fa_123", &serde_json::json!({}))
    .await
    .unwrap();
  assert_eq!(closed.status, "closed");

  let txn = client.retrieve_treasury_transaction("tr_123").await.unwrap();
  assert_eq!(txn.id, "tr_123");
  assert_eq!(txn.amount, 10000);
  assert_eq!(txn.flow_type, "inbound_transfer");
  assert_eq!(txn.status, "posted");
  assert_eq!(txn.financial_account.as_deref(), Some("fa_123"));
  assert_eq!(txn.balance_impact.as_ref().unwrap()["cash"], 10000);

  let txns = client
    .list_treasury_transactions(Some("fa_123"), Some("posted"), Some(10))
    .await
    .unwrap();
  assert_eq!(txns.data.len(), 1);

  let entry = client
    .retrieve_treasury_transaction_entry("trx_123")
    .await
    .unwrap();
  assert_eq!(entry.id, "trx_123");
  assert_eq!(entry.entry_type, "credit");
  assert_eq!(entry.transaction.as_deref(), Some("tr_123"));
  assert_eq!(entry.effective_at, Some(1_735_689_700));

  let entries = client
    .list_treasury_transaction_entries(Some("fa_123"), Some("tr_123"), Some(10))
    .await
    .unwrap();
  assert_eq!(entries.data.len(), 1);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/treasury/financial_accounts"),
      ("GET", "/v1/treasury/financial_accounts/fa_123"),
      ("POST", "/v1/treasury/financial_accounts/fa_123"),
      ("GET", "/v1/treasury/financial_accounts?status=open&limit=10"),
      ("GET", "/v1/treasury/financial_accounts/fa_123/features"),
      ("POST", "/v1/treasury/financial_accounts/fa_123/features"),
      ("POST", "/v1/treasury/financial_accounts/fa_123/close"),
      ("GET", "/v1/treasury/transactions/tr_123"),
      (
        "GET",
        "/v1/treasury/transactions?financial_account=fa_123&status=posted&limit=10"
      ),
      ("GET", "/v1/treasury/transaction_entries/trx_123"),
      (
        "GET",
        "/v1/treasury/transaction_entries?financial_account=fa_123&transaction=tr_123&limit=10"
      ),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("fa-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(
    fields.get("supported_currencies[0]").map(String::as_str),
    Some("usd")
  );
  assert_eq!(
    fields
      .get("features[card_issuing][requested]")
      .map(String::as_str),
    Some("true")
  );
  assert_eq!(fields.get("nickname").map(String::as_str), Some("Treasury USD"));
  assert_eq!(fields.get("metadata[entity]").map(String::as_str), Some("us"));
  let fields = form_fields(&captured[5].body);
  assert_eq!(
    fields.get("card_issuing[requested]").map(String::as_str),
    Some("true")
  );
}

#[tokio::test]
async fn treasury_money_movement() {
  let op_list = format!(r#"{{"object":"list","has_more":false,"data":[{OUTBOUND_PAYMENT_RESPONSE}]}}"#);
  let ot_list = format!(r#"{{"object":"list","has_more":false,"data":[{OUTBOUND_TRANSFER_RESPONSE}]}}"#);
  let it_list = format!(r#"{{"object":"list","has_more":false,"data":[{INBOUND_TRANSFER_RESPONSE}]}}"#);
  let rc_list = format!(r#"{{"object":"list","has_more":false,"data":[{RECEIVED_CREDIT_RESPONSE}]}}"#);
  let rd_list = format!(r#"{{"object":"list","has_more":false,"data":[{RECEIVED_DEBIT_RESPONSE}]}}"#);
  let cr_list = format!(r#"{{"object":"list","has_more":false,"data":[{CREDIT_REVERSAL_RESPONSE}]}}"#);
  let dr_list = format!(r#"{{"object":"list","has_more":false,"data":[{DEBIT_REVERSAL_RESPONSE}]}}"#);
  let canceled_op = OUTBOUND_PAYMENT_RESPONSE
    .replace(r#""status": "processing""#, r#""status": "canceled""#)
    .replace(r#""cancelable": true"#, r#""cancelable": false"#);
  let canceled_ot = OUTBOUND_TRANSFER_RESPONSE
    .replace(r#""status": "processing""#, r#""status": "canceled""#)
    .replace(r#""cancelable": true"#, r#""cancelable": false"#);
  let canceled_it = INBOUND_TRANSFER_RESPONSE
    .replace(r#""status": "processing""#, r#""status": "canceled""#)
    .replace(r#""cancelable": true"#, r#""cancelable": false"#);
  let (state, captured, _responses) = setup(vec![
    (200, OUTBOUND_PAYMENT_RESPONSE),
    (200, OUTBOUND_PAYMENT_RESPONSE),
    (200, &canceled_op),
    (200, &op_list),
    (200, OUTBOUND_TRANSFER_RESPONSE),
    (200, OUTBOUND_TRANSFER_RESPONSE),
    (200, &canceled_ot),
    (200, &ot_list),
    (200, INBOUND_TRANSFER_RESPONSE),
    (200, INBOUND_TRANSFER_RESPONSE),
    (200, &canceled_it),
    (200, &it_list),
    (200, RECEIVED_CREDIT_RESPONSE),
    (200, &rc_list),
    (200, RECEIVED_DEBIT_RESPONSE),
    (200, &rd_list),
    (200, CREDIT_REVERSAL_RESPONSE),
    (200, CREDIT_REVERSAL_RESPONSE),
    (200, &cr_list),
    (200, DEBIT_REVERSAL_RESPONSE),
    (200, DEBIT_REVERSAL_RESPONSE),
    (200, &dr_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let op = client
    .create_treasury_outbound_payment(
      &serde_json::json!({
        "amount": 5000,
        "currency": "usd",
        "financial_account": "fa_123",
        "destination_payment_method": "pm_123",
        "customer": "cus_123",
        "description": "Payout to seller",
        "metadata": {"order": "1"}
      }),
      Some("op-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(op.id, "obp_123");
  assert_eq!(op.amount, 5000);
  assert!(op.cancelable);
  assert_eq!(op.customer.as_deref(), Some("cus_123"));
  assert_eq!(op.destination_payment_method.as_deref(), Some("pm_123"));
  assert_eq!(op.status, "processing");
  assert_eq!(op.expected_arrival_date, Some(1_735_776_000));

  let retrieved_op = client
    .retrieve_treasury_outbound_payment("obp_123")
    .await
    .unwrap();
  assert_eq!(retrieved_op.id, "obp_123");

  let canceled_op = client.cancel_treasury_outbound_payment("obp_123").await.unwrap();
  assert_eq!(canceled_op.status, "canceled");
  assert!(!canceled_op.cancelable);

  let ops = client
    .list_treasury_outbound_payments(Some("fa_123"), Some("cus_123"), Some("processing"), Some(10))
    .await
    .unwrap();
  assert_eq!(ops.data.len(), 1);

  let ot = client
    .create_treasury_outbound_transfer(
      &serde_json::json!({
        "amount": 3000,
        "currency": "usd",
        "financial_account": "fa_123",
        "destination_payment_method": "ba_123",
        "description": "Transfer to bank"
      }),
      Some("ot-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(ot.id, "obt_123");
  assert_eq!(ot.amount, 3000);
  assert_eq!(ot.destination_payment_method.as_deref(), Some("ba_123"));
  let retrieved_ot = client
    .retrieve_treasury_outbound_transfer("obt_123")
    .await
    .unwrap();
  assert_eq!(retrieved_ot.id, "obt_123");
  assert_eq!(
    client
      .cancel_treasury_outbound_transfer("obt_123")
      .await
      .unwrap()
      .status,
    "canceled"
  );
  let ots = client
    .list_treasury_outbound_transfers(Some("fa_123"), Some("processing"), Some(10))
    .await
    .unwrap();
  assert_eq!(ots.data.len(), 1);

  let it = client
    .create_treasury_inbound_transfer(
      &serde_json::json!({
        "amount": 10000,
        "currency": "usd",
        "financial_account": "fa_123",
        "origin_payment_method": "pm_123",
        "description": "Top up"
      }),
      Some("it-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(it.id, "ibt_123");
  assert_eq!(it.amount, 10000);
  assert_eq!(it.origin_payment_method.as_deref(), Some("pm_123"));
  assert_eq!(it.returned, Some(false));
  let retrieved_it = client
    .retrieve_treasury_inbound_transfer("ibt_123")
    .await
    .unwrap();
  assert_eq!(retrieved_it.id, "ibt_123");
  assert_eq!(
    client
      .cancel_treasury_inbound_transfer("ibt_123")
      .await
      .unwrap()
      .status,
    "canceled"
  );
  let its = client
    .list_treasury_inbound_transfers(Some("fa_123"), Some("processing"), Some(10))
    .await
    .unwrap();
  assert_eq!(its.data.len(), 1);

  let rc = client.retrieve_treasury_received_credit("rc_123").await.unwrap();
  assert_eq!(rc.id, "rc_123");
  assert_eq!(rc.amount, 10000);
  assert_eq!(rc.network.as_deref(), Some("ach"));
  let rcs = client
    .list_treasury_received_credits(Some("fa_123"), Some("succeeded"), Some(10))
    .await
    .unwrap();
  assert_eq!(rcs.data.len(), 1);

  let rd = client.retrieve_treasury_received_debit("rd_123").await.unwrap();
  assert_eq!(rd.id, "rd_123");
  assert_eq!(rd.amount, 2000);
  let rds = client
    .list_treasury_received_debits(Some("fa_123"), Some("succeeded"), Some(10))
    .await
    .unwrap();
  assert_eq!(rds.data.len(), 1);

  let cr = client
    .create_treasury_credit_reversal(
      &serde_json::json!({"received_credit": "rc_123", "metadata": {"reason": "returned"}}),
      Some("cr-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(cr.id, "credrev_123");
  assert_eq!(cr.amount, 10000);
  assert_eq!(cr.received_credit.as_deref(), Some("rc_123"));
  assert_eq!(cr.status, "posted");
  let retrieved_cr = client
    .retrieve_treasury_credit_reversal("credrev_123")
    .await
    .unwrap();
  assert_eq!(retrieved_cr.id, "credrev_123");
  let crs = client
    .list_treasury_credit_reversals(Some("fa_123"), Some("rc_123"), Some("posted"), Some(10))
    .await
    .unwrap();
  assert_eq!(crs.data.len(), 1);

  let dr = client
    .create_treasury_debit_reversal(&serde_json::json!({"received_debit": "rd_123"}), Some("dr-key-1"))
    .await
    .unwrap();
  assert_eq!(dr.id, "debrev_123");
  assert_eq!(dr.amount, 2000);
  assert_eq!(dr.received_debit.as_deref(), Some("rd_123"));
  let retrieved_dr = client
    .retrieve_treasury_debit_reversal("debrev_123")
    .await
    .unwrap();
  assert_eq!(retrieved_dr.id, "debrev_123");
  let drs = client
    .list_treasury_debit_reversals(Some("fa_123"), Some("rd_123"), Some("posted"), Some(10))
    .await
    .unwrap();
  assert_eq!(drs.data.len(), 1);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/treasury/outbound_payments"),
      ("GET", "/v1/treasury/outbound_payments/obp_123"),
      ("POST", "/v1/treasury/outbound_payments/obp_123/cancel"),
      (
        "GET",
        "/v1/treasury/outbound_payments?financial_account=fa_123&customer=cus_123&status=processing&limit=10"
      ),
      ("POST", "/v1/treasury/outbound_transfers"),
      ("GET", "/v1/treasury/outbound_transfers/obt_123"),
      ("POST", "/v1/treasury/outbound_transfers/obt_123/cancel"),
      (
        "GET",
        "/v1/treasury/outbound_transfers?financial_account=fa_123&status=processing&limit=10"
      ),
      ("POST", "/v1/treasury/inbound_transfers"),
      ("GET", "/v1/treasury/inbound_transfers/ibt_123"),
      ("POST", "/v1/treasury/inbound_transfers/ibt_123/cancel"),
      (
        "GET",
        "/v1/treasury/inbound_transfers?financial_account=fa_123&status=processing&limit=10"
      ),
      ("GET", "/v1/treasury/received_credits/rc_123"),
      (
        "GET",
        "/v1/treasury/received_credits?financial_account=fa_123&status=succeeded&limit=10"
      ),
      ("GET", "/v1/treasury/received_debits/rd_123"),
      (
        "GET",
        "/v1/treasury/received_debits?financial_account=fa_123&status=succeeded&limit=10"
      ),
      ("POST", "/v1/treasury/credit_reversals"),
      ("GET", "/v1/treasury/credit_reversals/credrev_123"),
      (
        "GET",
        "/v1/treasury/credit_reversals?financial_account=fa_123&received_credit=rc_123&status=posted&limit=10"
      ),
      ("POST", "/v1/treasury/debit_reversals"),
      ("GET", "/v1/treasury/debit_reversals/debrev_123"),
      (
        "GET",
        "/v1/treasury/debit_reversals?financial_account=fa_123&received_debit=rd_123&status=posted&limit=10"
      ),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("op-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("amount").map(String::as_str), Some("5000"));
  assert_eq!(fields.get("currency").map(String::as_str), Some("usd"));
  assert_eq!(
    fields.get("financial_account").map(String::as_str),
    Some("fa_123")
  );
  assert_eq!(
    fields.get("destination_payment_method").map(String::as_str),
    Some("pm_123")
  );
  assert_eq!(fields.get("customer").map(String::as_str), Some("cus_123"));
  assert_eq!(fields.get("metadata[order]").map(String::as_str), Some("1"));
  assert_eq!(captured[4].idempotency_key.as_deref(), Some("ot-key-1"));
  assert_eq!(captured[8].idempotency_key.as_deref(), Some("it-key-1"));
  let fields = form_fields(&captured[8].body);
  assert_eq!(
    fields.get("origin_payment_method").map(String::as_str),
    Some("pm_123")
  );
  assert_eq!(captured[16].idempotency_key.as_deref(), Some("cr-key-1"));
  let fields = form_fields(&captured[16].body);
  assert_eq!(fields.get("received_credit").map(String::as_str), Some("rc_123"));
  assert_eq!(
    fields.get("metadata[reason]").map(String::as_str),
    Some("returned")
  );
  assert_eq!(captured[19].idempotency_key.as_deref(), Some("dr-key-1"));
  let fields = form_fields(&captured[19].body);
  assert_eq!(fields.get("received_debit").map(String::as_str), Some("rd_123"));
}

#[tokio::test]
async fn issuing_treasury_validation_rejects_missing_fields() {
  let (state, captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  // issuing cardholder requires billing and name.
  assert!(matches!(
    client
      .create_issuing_cardholder(&serde_json::json!({"name": "Buyer"}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .create_issuing_cardholder(&serde_json::json!({"billing": {}}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  // issuing card requires currency and type.
  assert!(matches!(
    client
      .create_issuing_card(&serde_json::json!({"type": "virtual"}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .create_issuing_card(&serde_json::json!({"currency": "usd"}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.update_issuing_token("ic_tkn_123", " ").await.unwrap_err(),
    Error::InvalidParam(_)
  ));

  // treasury financial account requires supported_currencies.
  assert!(matches!(
    client
      .create_treasury_financial_account(&serde_json::json!({"nickname": "x"}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  // outbound payments / transfers require amount, currency, financial_account.
  for params in [
    serde_json::json!({"currency": "usd", "financial_account": "fa_123"}),
    serde_json::json!({"amount": 100, "financial_account": "fa_123"}),
    serde_json::json!({"amount": 100, "currency": "usd"}),
  ] {
    assert!(matches!(
      client
        .create_treasury_outbound_payment(&params, None)
        .await
        .unwrap_err(),
      Error::InvalidParam(_)
    ));
    assert!(matches!(
      client
        .create_treasury_outbound_transfer(&params, None)
        .await
        .unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  // inbound transfer requires origin_payment_method too.
  assert!(matches!(
    client
      .create_treasury_inbound_transfer(
        &serde_json::json!({"amount": 100, "currency": "usd", "financial_account": "fa_123"}),
        None,
      )
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  // reversals require the received credit / debit id.
  assert!(matches!(
    client
      .create_treasury_credit_reversal(&serde_json::json!({}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .create_treasury_debit_reversal(&serde_json::json!({}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));

  for err in [
    client.retrieve_issuing_authorization("").await.unwrap_err(),
    client
      .approve_issuing_authorization("", &serde_json::json!({}))
      .await
      .unwrap_err(),
    client.retrieve_issuing_cardholder("").await.unwrap_err(),
    client.retrieve_issuing_card("").await.unwrap_err(),
    client.retrieve_issuing_dispute("").await.unwrap_err(),
    client
      .submit_issuing_dispute("", &serde_json::json!({}))
      .await
      .unwrap_err(),
    client.retrieve_issuing_transaction("").await.unwrap_err(),
    client.retrieve_issuing_token("").await.unwrap_err(),
    client.retrieve_treasury_financial_account("").await.unwrap_err(),
    client
      .retrieve_treasury_financial_account_features("")
      .await
      .unwrap_err(),
    client.retrieve_treasury_transaction("").await.unwrap_err(),
    client.retrieve_treasury_transaction_entry("").await.unwrap_err(),
    client.retrieve_treasury_outbound_payment("").await.unwrap_err(),
    client.cancel_treasury_outbound_payment("").await.unwrap_err(),
    client.retrieve_treasury_outbound_transfer("").await.unwrap_err(),
    client.cancel_treasury_outbound_transfer("").await.unwrap_err(),
    client.retrieve_treasury_inbound_transfer("").await.unwrap_err(),
    client.cancel_treasury_inbound_transfer("").await.unwrap_err(),
    client.retrieve_treasury_received_credit("").await.unwrap_err(),
    client.retrieve_treasury_received_debit("").await.unwrap_err(),
    client.retrieve_treasury_credit_reversal("").await.unwrap_err(),
    client.retrieve_treasury_debit_reversal("").await.unwrap_err(),
  ] {
    assert!(matches!(err, Error::InvalidParam(_)), "got {err:?}");
  }

  assert!(captured.lock().unwrap().is_empty());
}
