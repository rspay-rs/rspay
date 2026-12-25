//! End-to-end tests for `rspay-stripe` against a local mock Stripe REST API.
//!
//! The mock server captures method, path, headers and the form-encoded body of
//! every request and replays queued responses, so each test can assert the
//! exact wire format Stripe expects (HTTP Basic auth, `Stripe-Version`,
//! `Idempotency-Key`, bracketed form fields).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::{
  Amount, BillChannel, BillRequest, BillType, ClosePaymentRequest, CreatePaymentRequest, Error,
  NotifyRequest, PaymentChannel, PaymentPayload, PaymentScene, QueryPaymentRequest, QueryRefundRequest,
  RefundRequest, RefundState, TradeState,
};
use rspay_stripe::{StripeClient, StripeConfig, sign_payload};

const SECRET_KEY: &str = "sk_test_51H8testsecretkey";
const WEBHOOK_SECRET: &str = "whsec_test_secret";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;
type Responses = Arc<Mutex<Vec<(u16, String)>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  method: String,
  path: String,
  authorization: String,
  stripe_version: String,
  idempotency_key: Option<String>,
  content_type: Option<String>,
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
  let header = |name: &str| {
    headers
      .get(name)
      .and_then(|value| value.to_str().ok())
      .map(str::to_string)
  };
  state.captured.lock().unwrap().push(CapturedRequest {
    method: method.as_str().to_string(),
    path,
    authorization: header("authorization").unwrap_or_default(),
    stripe_version: header("stripe-version").unwrap_or_default(),
    idempotency_key: header("idempotency-key"),
    content_type: header("content-type"),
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
  let config = StripeConfig::new(SECRET_KEY)
    .unwrap()
    .base_url(base_url)
    .files_base_url(base_url)
    .webhook_secret(WEBHOOK_SECRET)
    .publishable_key("pk_test_publishable")
    .default_currency("usd");
  StripeClient::new(config).unwrap()
}

fn form_fields(body: &str) -> HashMap<String, String> {
  form_urlencoded::parse(body.as_bytes())
    .map(|(key, value)| (key.into_owned(), value.into_owned()))
    .collect()
}

fn expected_basic_auth() -> String {
  // base64("sk_test_51H8testsecretkey:")
  format!("Basic {}", base64_encode(format!("{SECRET_KEY}:").as_bytes()))
}

fn base64_encode(input: &[u8]) -> String {
  use base64::Engine as _;
  base64::engine::general_purpose::STANDARD.encode(input)
}

fn header_map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
  pairs
    .iter()
    .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
    .collect()
}

const SESSION_RESPONSE: &str = r#"{
  "id": "cs_test_a1b2c3",
  "object": "checkout.session",
  "url": "https://checkout.stripe.com/c/pay/cs_test_a1b2c3",
  "status": "open",
  "payment_status": "unpaid",
  "mode": "payment",
  "client_reference_id": "ORDER_1",
  "amount_total": 800,
  "currency": "usd",
  "metadata": {"out_trade_no": "ORDER_1", "attach": "a1"},
  "created": 1735689600,
  "livemode": false
}"#;

const INTENT_RESPONSE: &str = r#"{
  "id": "pi_3TestIntent",
  "object": "payment_intent",
  "amount": 800,
  "amount_received": 0,
  "currency": "usd",
  "status": "requires_payment_method",
  "client_secret": "pi_3TestIntent_secret_abc",
  "metadata": {"out_trade_no": "ORDER_2", "openid": "o_123"},
  "created": 1735689600,
  "livemode": false
}"#;

#[tokio::test]
async fn checkout_session_create_for_page_scene() {
  let (state, captured, _responses) = setup(vec![(200, SESSION_RESPONSE)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let request = CreatePaymentRequest::new(
    "ORDER_1",
    Amount::from_cents(800),
    "Demo order",
    PaymentScene::Page,
  )
  .with_return_url("https://merchant.example.com/return")
  .with_notify_url("https://merchant.example.com/stripe/notify");
  let mut request = request;
  request.body = Some("Order body".to_string());
  request.attach = Some("a1".to_string());
  request.timeout_express = Some("30m".to_string());

  let resp = client.create_payment(&request).await.unwrap();
  assert_eq!(resp.out_trade_no, "ORDER_1");
  match resp.payload {
    PaymentPayload::RedirectUrl { url } => {
      assert_eq!(url, "https://checkout.stripe.com/c/pay/cs_test_a1b2c3");
    }
    other => panic!("unexpected payload: {other:?}"),
  }
  assert_eq!(resp.raw.as_ref().unwrap()["id"], "cs_test_a1b2c3");

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 1);
  let sent = &captured[0];
  assert_eq!(sent.method, "POST");
  assert_eq!(sent.path, "/v1/checkout/sessions");
  assert_eq!(sent.authorization, expected_basic_auth());
  assert_eq!(sent.stripe_version, rspay_stripe::STRIPE_API_VERSION);
  assert_eq!(sent.idempotency_key.as_deref(), Some("pay-ORDER_1"));
  assert_eq!(
    sent.content_type.as_deref(),
    Some("application/x-www-form-urlencoded")
  );
  let fields = form_fields(&sent.body);
  assert_eq!(fields.get("mode").map(String::as_str), Some("payment"));
  assert_eq!(
    fields.get("client_reference_id").map(String::as_str),
    Some("ORDER_1")
  );
  assert_eq!(
    fields.get("success_url").map(String::as_str),
    Some("https://merchant.example.com/return")
  );
  assert_eq!(
    fields.get("cancel_url").map(String::as_str),
    Some("https://merchant.example.com/return")
  );
  assert_eq!(
    fields
      .get("line_items[0][price_data][currency]")
      .map(String::as_str),
    Some("usd")
  );
  assert_eq!(
    fields
      .get("line_items[0][price_data][product_data][name]")
      .map(String::as_str),
    Some("Demo order")
  );
  assert_eq!(
    fields
      .get("line_items[0][price_data][product_data][description]")
      .map(String::as_str),
    Some("Order body")
  );
  assert_eq!(
    fields
      .get("line_items[0][price_data][unit_amount]")
      .map(String::as_str),
    Some("800")
  );
  assert_eq!(
    fields.get("line_items[0][quantity]").map(String::as_str),
    Some("1")
  );
  assert_eq!(
    fields.get("metadata[out_trade_no]").map(String::as_str),
    Some("ORDER_1")
  );
  assert_eq!(fields.get("metadata[attach]").map(String::as_str), Some("a1"));
  assert_eq!(
    fields.get("metadata[notify_url]").map(String::as_str),
    Some("https://merchant.example.com/stripe/notify")
  );
  let expires_at: i64 = fields.get("expires_at").unwrap().parse().unwrap();
  assert!(expires_at > chrono::Utc::now().timestamp());
}

#[tokio::test]
async fn native_scene_returns_qr_code_and_extra_currency() {
  let (state, captured, _responses) = setup(vec![(200, SESSION_RESPONSE)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let mut request = CreatePaymentRequest::new(
    "ORDER_1",
    Amount::from_cents(1234),
    "Native order",
    PaymentScene::Native,
  )
  .with_return_url("https://merchant.example.com/return");
  request.extra = Some(serde_json::json!({
    "currency": "EUR",
    "payment_method_types": ["card", "alipay"],
    "metadata": {"shop_id": "s-1"}
  }));

  let resp = client.create_payment(&request).await.unwrap();
  match resp.payload {
    PaymentPayload::QrCode { code_url } => {
      assert_eq!(code_url, "https://checkout.stripe.com/c/pay/cs_test_a1b2c3");
    }
    other => panic!("unexpected payload: {other:?}"),
  }

  let captured = captured.lock().unwrap();
  let fields = form_fields(&captured[0].body);
  assert_eq!(
    fields
      .get("line_items[0][price_data][currency]")
      .map(String::as_str),
    Some("eur")
  );
  assert_eq!(
    fields.get("payment_method_types[0]").map(String::as_str),
    Some("card")
  );
  assert_eq!(
    fields.get("payment_method_types[1]").map(String::as_str),
    Some("alipay")
  );
  assert_eq!(fields.get("metadata[shop_id]").map(String::as_str), Some("s-1"));
  assert_eq!(
    fields.get("metadata[out_trade_no]").map(String::as_str),
    Some("ORDER_1")
  );
}

#[tokio::test]
async fn page_scene_requires_return_url() {
  let (state, _captured, _responses) = setup(vec![(200, SESSION_RESPONSE)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let request = CreatePaymentRequest::new("ORDER_1", Amount::from_cents(800), "Demo order", PaymentScene::H5);
  let err = client.create_payment(&request).await.unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)), "got {err:?}");
}

#[tokio::test]
async fn app_scene_creates_payment_intent_with_sdk_params() {
  let (state, captured, _responses) = setup(vec![(200, INTENT_RESPONSE)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let mut request =
    CreatePaymentRequest::new("ORDER_2", Amount::from_cents(800), "App order", PaymentScene::App);
  request.attach = Some("a2".to_string());
  request.extra = Some(serde_json::json!({"receipt_email": "buyer@example.com"}));

  let resp = client.create_payment(&request).await.unwrap();
  match resp.payload {
    PaymentPayload::SdkParams { params } => {
      assert_eq!(params["payment_intent_id"], "pi_3TestIntent");
      assert_eq!(params["client_secret"], "pi_3TestIntent_secret_abc");
      assert_eq!(params["amount"], 800);
      assert_eq!(params["currency"], "usd");
      assert_eq!(params["publishable_key"], "pk_test_publishable");
    }
    other => panic!("unexpected payload: {other:?}"),
  }

  let captured = captured.lock().unwrap();
  let sent = &captured[0];
  assert_eq!(sent.path, "/v1/payment_intents");
  assert_eq!(sent.idempotency_key.as_deref(), Some("pay-ORDER_2"));
  let fields = form_fields(&sent.body);
  assert_eq!(fields.get("amount").map(String::as_str), Some("800"));
  assert_eq!(fields.get("currency").map(String::as_str), Some("usd"));
  assert_eq!(fields.get("description").map(String::as_str), Some("App order"));
  assert_eq!(
    fields.get("metadata[out_trade_no]").map(String::as_str),
    Some("ORDER_2")
  );
  assert_eq!(fields.get("metadata[attach]").map(String::as_str), Some("a2"));
  assert_eq!(
    fields
      .get("automatic_payment_methods[enabled]")
      .map(String::as_str),
    Some("true")
  );
  assert_eq!(
    fields.get("receipt_email").map(String::as_str),
    Some("buyer@example.com")
  );
}

#[tokio::test]
async fn jsapi_scene_records_openid_in_metadata() {
  let (state, captured, _responses) = setup(vec![(200, INTENT_RESPONSE)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let request = CreatePaymentRequest::new(
    "ORDER_2",
    Amount::from_cents(800),
    "Jsapi order",
    PaymentScene::Jsapi {
      openid: "o_123".to_string(),
    },
  );
  client.create_payment(&request).await.unwrap();

  let captured = captured.lock().unwrap();
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("metadata[openid]").map(String::as_str), Some("o_123"));
}

#[tokio::test]
async fn query_payment_by_trade_no_retrieves_intent() {
  let paid_intent = r#"{
    "id": "pi_3Paid",
    "object": "payment_intent",
    "amount": 1500,
    "amount_received": 1500,
    "currency": "usd",
    "status": "succeeded",
    "customer": "cus_123",
    "metadata": {"out_trade_no": "ORDER_3"},
    "created": 1735689600,
    "livemode": false
  }"#;
  let (state, captured, _responses) = setup(vec![(200, paid_intent)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let query = client
    .query_payment(&QueryPaymentRequest::by_trade_no("pi_3Paid"))
    .await
    .unwrap();
  assert_eq!(query.out_trade_no, "ORDER_3");
  assert_eq!(query.trade_no.as_deref(), Some("pi_3Paid"));
  assert_eq!(query.state, TradeState::Paid);
  assert_eq!(query.total_amount, Some(Amount::from_cents(1500)));
  assert_eq!(query.payer.as_deref(), Some("cus_123"));
  assert!(
    query
      .paid_at
      .as_deref()
      .unwrap()
      .starts_with("2025-01-01T00:00:00")
  );

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "GET");
  assert_eq!(captured[0].path, "/v1/payment_intents/pi_3Paid");
  assert_eq!(captured[0].authorization, expected_basic_auth());
  assert_eq!(captured[0].stripe_version, rspay_stripe::STRIPE_API_VERSION);
}

#[tokio::test]
async fn query_payment_by_out_trade_no_searches_metadata() {
  let search_response = r#"{
    "object": "search_result",
    "has_more": false,
    "data": [{
      "id": "pi_3Search",
      "object": "payment_intent",
      "amount": 500,
      "currency": "usd",
      "status": "processing",
      "metadata": {"out_trade_no": "ORDER_4"},
      "created": 1735689600,
      "livemode": false
    }]
  }"#;
  let (state, captured, _responses) = setup(vec![(200, search_response)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let query = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_4"))
    .await
    .unwrap();
  assert_eq!(query.out_trade_no, "ORDER_4");
  assert_eq!(query.trade_no.as_deref(), Some("pi_3Search"));
  assert_eq!(query.state, TradeState::Pending);
  assert!(query.paid_at.is_none());

  let captured = captured.lock().unwrap();
  let path = &captured[0].path;
  assert!(path.starts_with("/v1/payment_intents/search?"), "path={path}");
  assert!(path.contains("limit=1"), "path={path}");
  let (_, query_string) = path.split_once('?').unwrap();
  let params: HashMap<String, String> = form_urlencoded::parse(query_string.as_bytes())
    .map(|(key, value)| (key.into_owned(), value.into_owned()))
    .collect();
  assert_eq!(
    params.get("query").map(String::as_str),
    Some("metadata['out_trade_no']:'ORDER_4'")
  );
}

#[tokio::test]
async fn query_payment_missing_intent_is_channel_error() {
  let (state, _captured, _responses) = setup(vec![(
    200,
    r#"{"object":"search_result","has_more":false,"data":[]}"#,
  )]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let err = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_MISSING"))
    .await
    .unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "resource_missing");
  assert!(channel.message.contains("ORDER_MISSING"));
}

#[tokio::test]
async fn close_payment_cancels_found_intent() {
  let search_response = r#"{
    "object": "search_result",
    "has_more": false,
    "data": [{
      "id": "pi_3Close",
      "object": "payment_intent",
      "amount": 500,
      "currency": "usd",
      "status": "requires_payment_method",
      "metadata": {"out_trade_no": "ORDER_5"},
      "created": 1735689600
    }]
  }"#;
  let canceled = r#"{"id":"pi_3Close","object":"payment_intent","amount":500,"currency":"usd","status":"canceled","metadata":{"out_trade_no":"ORDER_5"},"created":1735689600}"#;
  let (state, captured, _responses) = setup(vec![(200, search_response), (200, canceled), (200, canceled)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  client
    .close_payment(&ClosePaymentRequest {
      out_trade_no: "ORDER_5".to_string(),
    })
    .await
    .unwrap();
  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured.len(), 2);
    assert_eq!(captured[0].method, "GET");
    assert!(captured[0].path.starts_with("/v1/payment_intents/search?"));
    assert_eq!(captured[1].method, "POST");
    assert_eq!(captured[1].path, "/v1/payment_intents/pi_3Close/cancel");
  }

  // A PaymentIntent id can be passed directly, and an already-canceled intent
  // is a no-op.
  client
    .close_payment(&ClosePaymentRequest {
      out_trade_no: "pi_3Close".to_string(),
    })
    .await
    .unwrap();
  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 3);
  assert_eq!(captured[2].method, "GET");
  assert_eq!(captured[2].path, "/v1/payment_intents/pi_3Close");
}

#[tokio::test]
async fn refund_resolves_intent_and_query_matches_metadata() {
  let search_response = r#"{
    "object": "search_result",
    "has_more": false,
    "data": [{
      "id": "pi_3Refund",
      "object": "payment_intent",
      "amount": 800,
      "currency": "usd",
      "status": "succeeded",
      "metadata": {"out_trade_no": "ORDER_6"},
      "created": 1735689600
    }]
  }"#;
  let refund_response = r#"{
    "id": "re_3Refund1",
    "object": "refund",
    "amount": 250,
    "currency": "usd",
    "status": "succeeded",
    "payment_intent": "pi_3Refund",
    "metadata": {"out_trade_no": "ORDER_6", "out_refund_no": "REFUND_1"},
    "created": 1735689700
  }"#;
  let list_response = format!(r#"{{"object":"list","has_more":false,"data":[{refund_response}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, search_response),
    (200, refund_response),
    (200, search_response),
    (200, &list_response),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let mut request = RefundRequest::new("ORDER_6", "REFUND_1", Amount::from_cents(250));
  request.reason = Some("requested_by_customer".to_string());
  let resp = client.refund(&request).await.unwrap();
  assert_eq!(resp.out_trade_no, "ORDER_6");
  assert_eq!(resp.out_refund_no, "REFUND_1");
  assert_eq!(resp.refund_id.as_deref(), Some("re_3Refund1"));
  assert_eq!(resp.state, RefundState::Success);
  assert_eq!(resp.refund_amount, Amount::from_cents(250));

  let query = client
    .query_refund(&QueryRefundRequest {
      out_trade_no: "ORDER_6".to_string(),
      out_refund_no: "REFUND_1".to_string(),
    })
    .await
    .unwrap();
  assert_eq!(query.state, RefundState::Success);
  assert_eq!(query.refund_id.as_deref(), Some("re_3Refund1"));
  assert_eq!(query.refund_amount, Some(Amount::from_cents(250)));

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 4);
  assert!(captured[0].path.starts_with("/v1/payment_intents/search?"));
  assert_eq!(captured[1].method, "POST");
  assert_eq!(captured[1].path, "/v1/refunds");
  assert_eq!(captured[1].idempotency_key.as_deref(), Some("refund-REFUND_1"));
  let fields = form_fields(&captured[1].body);
  assert_eq!(
    fields.get("payment_intent").map(String::as_str),
    Some("pi_3Refund")
  );
  assert_eq!(fields.get("amount").map(String::as_str), Some("250"));
  assert_eq!(
    fields.get("reason").map(String::as_str),
    Some("requested_by_customer")
  );
  assert_eq!(
    fields.get("metadata[out_refund_no]").map(String::as_str),
    Some("REFUND_1")
  );
  assert_eq!(
    fields.get("metadata[out_trade_no]").map(String::as_str),
    Some("ORDER_6")
  );

  assert!(captured[2].path.starts_with("/v1/payment_intents/search?"));
  let path = &captured[3].path;
  assert!(path.starts_with("/v1/refunds?"), "path={path}");
  assert!(path.contains("payment_intent=pi_3Refund"), "path={path}");
}

#[tokio::test]
async fn refund_by_refund_id_retrieves_directly() {
  let refund_response = r#"{
    "id": "re_3Direct",
    "object": "refund",
    "amount": 100,
    "currency": "usd",
    "status": "pending",
    "payment_intent": "pi_3Refund",
    "metadata": {"out_trade_no": "ORDER_7", "out_refund_no": "re_3Direct"},
    "created": 1735689700
  }"#;
  let (state, captured, _responses) = setup(vec![(200, refund_response)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let query = client
    .query_refund(&QueryRefundRequest {
      out_trade_no: "ORDER_7".to_string(),
      out_refund_no: "re_3Direct".to_string(),
    })
    .await
    .unwrap();
  assert_eq!(query.state, RefundState::Processing);
  assert_eq!(query.out_trade_no, "ORDER_7");
  assert_eq!(query.out_refund_no, "re_3Direct");

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 1);
  assert_eq!(captured[0].path, "/v1/refunds/re_3Direct");
}

#[tokio::test]
async fn api_error_maps_to_channel_error() {
  let error_body = r#"{
    "error": {
      "type": "card_error",
      "code": "card_declined",
      "decline_code": "insufficient_funds",
      "message": "Your card has insufficient funds.",
      "param": "payment_method",
      "doc_url": "https://stripe.com/docs/error-codes/card-declined"
    }
  }"#;
  let (state, _captured, _responses) = setup(vec![(402, error_body)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let err = client
    .create_payment_intent(&serde_json::json!({"amount": 800, "currency": "usd"}))
    .await
    .unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "card_declined");
  assert_eq!(channel.message, "Your card has insufficient funds.");
  assert_eq!(channel.sub_code.as_deref(), Some("insufficient_funds"));
  assert_eq!(channel.sub_msg.as_deref(), Some("payment_method"));
}

#[tokio::test]
async fn non_json_error_body_falls_back_to_status_code() {
  let (state, _captured, _responses) = setup(vec![(502, "upstream gateway error")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let err = client.retrieve_balance().await.unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "502");
  assert!(channel.message.contains("upstream gateway error"));
}

#[tokio::test]
async fn retries_transient_failures_and_reuses_idempotency_key() {
  let intent = r#"{
    "id": "pi_3Retry",
    "object": "payment_intent",
    "amount": 800,
    "currency": "usd",
    "status": "requires_payment_method",
    "client_secret": "pi_3Retry_secret",
    "metadata": {"out_trade_no": "ORDER_RETRY"},
    "created": 1735689600
  }"#;
  let (state, captured, _responses) = setup(vec![
    (500, r#"{"error":{"type":"api_error","message":"boom"}}"#),
    (
      429,
      r#"{"error":{"type":"rate_limit_error","message":"slow down"}}"#,
    ),
    (200, intent),
  ]);
  let base = spawn_mock(state).await;
  let config = StripeConfig::new(SECRET_KEY)
    .unwrap()
    .base_url(&base)
    .max_network_retries(2);
  let client = StripeClient::new(config).unwrap();

  let request = CreatePaymentRequest::new(
    "ORDER_RETRY",
    Amount::from_cents(800),
    "Retry order",
    PaymentScene::App,
  );
  let resp = client.create_payment(&request).await.unwrap();
  assert!(matches!(resp.payload, PaymentPayload::SdkParams { .. }));

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 3);
  for sent in captured.iter() {
    assert_eq!(sent.path, "/v1/payment_intents");
    assert_eq!(sent.idempotency_key.as_deref(), Some("pay-ORDER_RETRY"));
  }
}

#[tokio::test]
async fn webhook_signature_verification_and_notify_mapping() {
  let event = serde_json::json!({
    "id": "evt_1PaymentSucceeded",
    "object": "event",
    "api_version": "2026-09-30.endive",
    "created": 1_735_689_900,
    "type": "payment_intent.succeeded",
    "livemode": false,
    "pending_webhooks": 1,
    "data": {
      "object": {
        "id": "pi_3Notify",
        "object": "payment_intent",
        "amount": 800,
        "amount_received": 800,
        "currency": "usd",
        "status": "succeeded",
        "metadata": {"out_trade_no": "ORDER_8"},
        "created": 1_735_689_600
      }
    }
  });
  let body = serde_json::to_vec(&event).unwrap();
  let timestamp = chrono::Utc::now().timestamp();
  let header = sign_payload(timestamp, &body, WEBHOOK_SECRET);
  let request = NotifyRequest::new(header_map(&[("Stripe-Signature", &header)]), body.clone());

  let (state, _captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  // Typed webhook parsing.
  let parsed = client.parse_webhook(&request).unwrap();
  assert_eq!(parsed.id, "evt_1PaymentSucceeded");
  assert_eq!(parsed.event_type, "payment_intent.succeeded");
  assert_eq!(parsed.data.object["id"], "pi_3Notify");

  // Unified notification mapping.
  let notify = client.verify_notify(&request).unwrap();
  assert_eq!(notify.channel, "stripe");
  assert_eq!(notify.event_type, "payment_intent.succeeded");
  assert_eq!(notify.out_trade_no, "ORDER_8");
  assert_eq!(notify.trade_no.as_deref(), Some("pi_3Notify"));
  assert_eq!(notify.state, TradeState::Paid);
  assert_eq!(notify.total_amount, Some(Amount::from_cents(800)));
  assert_eq!(notify.notify_id.as_deref(), Some("evt_1PaymentSucceeded"));

  // Stripe acks.
  let ack = client.notify_ack();
  assert_eq!(ack.status, 200);
  assert_eq!(ack.body, b"OK");
  let failure = client.notify_failure_ack("boom");
  assert_eq!(failure.status, 400);
  assert_eq!(failure.body, b"FAIL");

  // Tampered body is rejected.
  let tampered = NotifyRequest::new(
    header_map(&[("Stripe-Signature", &header)]),
    br#"{"id":"evt_forged","object":"event"}"#.to_vec(),
  );
  let err = client.verify_notify(&tampered).unwrap_err();
  assert!(matches!(err, Error::Signature(_)), "got {err:?}");

  // Missing header is rejected.
  let missing = NotifyRequest::new(HashMap::new(), body.clone());
  assert!(matches!(
    client.parse_webhook(&missing).unwrap_err(),
    Error::Signature(_)
  ));
}

#[tokio::test]
async fn checkout_session_completed_event_is_mapped_to_paid() {
  let event = serde_json::json!({
    "id": "evt_checkout_done",
    "object": "event",
    "created": 1_735_689_900,
    "type": "checkout.session.completed",
    "data": {
      "object": {
        "id": "cs_test_done",
        "object": "checkout.session",
        "client_reference_id": "ORDER_9",
        "payment_intent": "pi_3Session",
        "amount_total": 2000,
        "payment_status": "paid",
        "status": "complete",
        "metadata": {}
      }
    }
  });
  let body = serde_json::to_vec(&event).unwrap();
  let header = sign_payload(chrono::Utc::now().timestamp(), &body, WEBHOOK_SECRET);
  let request = NotifyRequest::new(header_map(&[("stripe-signature", &header)]), body);

  let (state, _captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let notify = client.verify_notify(&request).unwrap();
  assert_eq!(notify.out_trade_no, "ORDER_9");
  assert_eq!(notify.trade_no.as_deref(), Some("pi_3Session"));
  assert_eq!(notify.state, TradeState::Paid);
  assert_eq!(notify.total_amount, Some(Amount::from_cents(2000)));
}

#[tokio::test]
async fn webhook_timestamp_tolerance_is_configurable() {
  let event = serde_json::json!({"id":"evt_old","object":"event","type":"charge.succeeded","data":{"object":{"id":"ch_1","amount":100}}});
  let body = serde_json::to_vec(&event).unwrap();
  let stale = chrono::Utc::now().timestamp() - 3600;
  let header = sign_payload(stale, &body, WEBHOOK_SECRET);
  let request = NotifyRequest::new(header_map(&[("Stripe-Signature", &header)]), body);

  let (state, _captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  // Default 5-minute tolerance rejects a one-hour-old signature.
  let err = client.parse_webhook(&request).unwrap_err();
  assert!(matches!(err, Error::Signature(_)), "got {err:?}");

  // Disabling the freshness check accepts it.
  let parsed = client.parse_webhook_with_tolerance(&request, 0).unwrap();
  assert_eq!(parsed.id, "evt_old");
}

#[tokio::test]
async fn webhook_requires_configured_secret() {
  let (state, _captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = StripeClient::new(StripeConfig::new(SECRET_KEY).unwrap().base_url(&base)).unwrap();
  let request = NotifyRequest::new(HashMap::new(), b"{}".to_vec());
  let err = client.parse_webhook(&request).unwrap_err();
  assert!(matches!(err, Error::Config(_)), "got {err:?}");
}

#[tokio::test]
async fn bill_channel_creates_report_run_and_downloads_file() {
  let pending_run = r#"{
    "id": "frr_1Trade",
    "object": "reporting.report_run",
    "created": 1735689600,
    "status": "pending",
    "report_type": "balance_change_from_activity.itemized.7",
    "parameters": {"interval_start": 1735689600, "interval_end": 1735776000},
    "livemode": false
  }"#;
  let succeeded_run = r#"{
    "id": "frr_1Trade",
    "object": "reporting.report_run",
    "created": 1735689600,
    "status": "succeeded",
    "report_type": "balance_change_from_activity.itemized.7",
    "succeeded_at": 1735689700,
    "parameters": {"interval_start": 1735689600, "interval_end": 1735776000},
    "result": {
      "id": "file_1Report",
      "object": "file",
      "created": 1735689700,
      "purpose": "finance_report_run",
      "size": 21,
      "url": "https://files.stripe.com/v1/files/file_1Report/contents"
    },
    "livemode": false
  }"#;
  let csv = "id,amount,currency\n1,800,usd\n";
  let (state, captured, _responses) = setup(vec![(200, pending_run), (200, succeeded_run), (200, csv)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let bill = client
    .apply_bill(&BillRequest {
      bill_date: "2025-01-01".to_string(),
      bill_type: BillType::Trade,
      account_type: Some("USD".to_string()),
      extra: None,
    })
    .await
    .unwrap();
  assert_eq!(
    bill.download_url,
    format!("{base}/v1/files/file_1Report/contents")
  );
  assert_eq!(bill.raw.as_ref().unwrap()["id"], "frr_1Trade");

  let content = client.download_bill(&bill.download_url).await.unwrap();
  assert_eq!(String::from_utf8(content).unwrap(), csv);

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 3);
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v1/reporting/report_runs");
  let fields = form_fields(&captured[0].body);
  assert_eq!(
    fields.get("report_type").map(String::as_str),
    Some("balance_change_from_activity.itemized.7")
  );
  // 2025-01-01T00:00:00Z .. +24h
  assert_eq!(
    fields.get("parameters[interval_start]").map(String::as_str),
    Some("1735689600")
  );
  assert_eq!(
    fields.get("parameters[interval_end]").map(String::as_str),
    Some("1735776000")
  );
  assert_eq!(
    fields.get("parameters[currency]").map(String::as_str),
    Some("usd")
  );
  assert_eq!(captured[1].method, "GET");
  assert_eq!(captured[1].path, "/v1/reporting/report_runs/frr_1Trade");
  assert_eq!(captured[2].method, "GET");
  assert_eq!(captured[2].path, "/v1/files/file_1Report/contents");
  assert_eq!(captured[2].authorization, expected_basic_auth());
}

#[tokio::test]
async fn bill_channel_maps_bill_types_to_report_types() {
  let succeeded = |report_type: &str| {
    format!(
      r#"{{"id":"frr_x","object":"reporting.report_run","created":1,"status":"succeeded","report_type":"{report_type}","result":{{"id":"file_x","object":"file","created":1,"purpose":"finance_report_run","size":1,"url":"https://files.stripe.com/v1/files/file_x/contents"}}}}"#
    )
  };
  let payout_report = succeeded("payouts.itemized.5");
  let custom_report = succeeded("balance.summary.1");
  let (state, captured, _responses) = setup(vec![
    (200, &payout_report),
    (200, &custom_report),
    (200, &custom_report),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let profit = client
    .apply_bill(&BillRequest {
      bill_date: "2025-01-02".to_string(),
      bill_type: BillType::ProfitShare,
      account_type: None,
      extra: None,
    })
    .await
    .unwrap();
  assert_eq!(profit.download_url, format!("{base}/v1/files/file_x/contents"));

  client
    .apply_bill(&BillRequest {
      bill_date: "2025-01-02".to_string(),
      bill_type: BillType::Other("balance.summary.1".to_string()),
      account_type: None,
      extra: Some(serde_json::json!({"parameters": {"columns": ["id", "amount"]}})),
    })
    .await
    .unwrap();

  // Other without a report type id is rejected before any request.
  let err = client
    .apply_bill(&BillRequest {
      bill_date: "2025-01-02".to_string(),
      bill_type: BillType::Other(String::new()),
      account_type: None,
      extra: None,
    })
    .await
    .unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)), "got {err:?}");

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 2);
  let fields = form_fields(&captured[0].body);
  assert_eq!(
    fields.get("report_type").map(String::as_str),
    Some("payouts.itemized.5")
  );
  assert!(!fields.contains_key("parameters[currency]"));
  let fields = form_fields(&captured[1].body);
  assert_eq!(
    fields.get("report_type").map(String::as_str),
    Some("balance.summary.1")
  );
  assert_eq!(
    fields.get("parameters[columns][0]").map(String::as_str),
    Some("id")
  );
}

#[tokio::test]
async fn report_run_failure_surfaces_channel_error() {
  let failed_run = r#"{
    "id": "frr_fail",
    "object": "reporting.report_run",
    "created": 1735689600,
    "status": "failed",
    "error": "report data not ready",
    "report_type": "balance_change_from_activity.itemized.7"
  }"#;
  let (state, _captured, _responses) = setup(vec![(200, failed_run)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let err = client
    .apply_bill(&BillRequest {
      bill_date: "2025-01-01".to_string(),
      bill_type: BillType::Trade,
      account_type: None,
      extra: None,
    })
    .await
    .unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "report_run_failed");
  assert!(channel.message.contains("report data not ready"));
}

#[tokio::test]
async fn bill_date_validation() {
  let (state, _captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let err = client
    .apply_bill(&BillRequest {
      bill_date: "20250101".to_string(),
      bill_type: BillType::Trade,
      account_type: None,
      extra: None,
    })
    .await
    .unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)), "got {err:?}");
}

#[tokio::test]
async fn download_file_resolves_references_and_ids() {
  let (state, captured, _responses) = setup(vec![
    (200, "a"),
    (200, "b"),
    (200, "c"),
    (
      400,
      r#"{"error":{"type":"invalid_request_error","message":"No such file"}}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  assert_eq!(client.download_file("file_abc").await.unwrap(), b"a");
  assert_eq!(client.download_file("stripe-file:file_def").await.unwrap(), b"b");
  assert_eq!(
    client
      .download_file(&format!("{base}/v1/files/file_ghi/contents"))
      .await
      .unwrap(),
    b"c"
  );
  let err = client.download_file("file_missing").await.unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "invalid_request_error");

  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[0].path, "/v1/files/file_abc/contents");
    assert_eq!(captured[1].path, "/v1/files/file_def/contents");
    assert_eq!(captured[2].path, "/v1/files/file_ghi/contents");
    assert_eq!(captured[3].path, "/v1/files/file_missing/contents");
    for sent in captured.iter() {
      assert_eq!(sent.authorization, expected_basic_auth());
    }
  }

  assert!(matches!(
    client.download_file("  ").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
}

#[tokio::test]
async fn customers_payouts_balance_and_catalog_endpoints() {
  let customer = r#"{"id":"cus_123","object":"customer","email":"buyer@example.com","name":"Buyer","metadata":{"tier":"gold"},"created":1735689600,"livemode":false}"#;
  let customer_list = format!(r#"{{"object":"list","has_more":false,"data":[{customer}]}}"#);
  let payout = r#"{"id":"po_123","object":"payout","amount":5000,"currency":"usd","status":"pending","arrival_date":1735776000,"method":"standard","type":"bank_account","created":1735689600,"automatic":false}"#;
  let payout_list = format!(r#"{{"object":"list","has_more":false,"data":[{payout}]}}"#);
  let balance = r#"{"object":"balance","available":[{"amount":10000,"currency":"usd"}],"pending":[{"amount":500,"currency":"usd"}],"livemode":false}"#;
  let txn_list = r#"{"object":"list","has_more":false,"data":[{"id":"txn_1","object":"balance_transaction","amount":800,"currency":"usd","fee":23,"net":777,"status":"available","type":"charge","source":"ch_1","created":1735689600}]}"#;
  let product = r#"{"id":"prod_1","object":"product","name":"Pro plan","active":true,"created":1735689600}"#;
  let product_list = format!(r#"{{"object":"list","has_more":false,"data":[{product}]}}"#);
  let price = r#"{"id":"price_1","object":"price","currency":"usd","unit_amount":800,"product":"prod_1","active":true,"type":"one_time","created":1735689600}"#;
  let price_list = format!(r#"{{"object":"list","has_more":false,"data":[{price}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, customer),
    (200, &customer_list),
    (200, customer),
    (200, customer),
    (200, payout),
    (200, &payout_list),
    (200, payout),
    (200, balance),
    (200, txn_list),
    (200, product),
    (200, &product_list),
    (200, price),
    (200, &price_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_customer(&serde_json::json!({"email": "buyer@example.com", "metadata": {"tier": "gold"}}))
    .await
    .unwrap();
  assert_eq!(created.id, "cus_123");
  assert_eq!(created.email.as_deref(), Some("buyer@example.com"));
  assert_eq!(
    client
      .list_customers(Some("buyer@example.com"), Some(5))
      .await
      .unwrap()
      .data
      .len(),
    1
  );
  assert_eq!(
    client
      .update_customer("cus_123", &serde_json::json!({"name": "Buyer"}))
      .await
      .unwrap()
      .name
      .as_deref(),
    Some("Buyer")
  );
  assert_eq!(client.delete_customer("cus_123").await.unwrap().id, "cus_123");

  let created_payout = client
    .create_payout(
      &serde_json::json!({"amount": 5000, "currency": "usd"}),
      Some("payout-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created_payout.id, "po_123");
  assert_eq!(
    client
      .list_payouts(Some("pending"), Some(10))
      .await
      .unwrap()
      .data
      .len(),
    1
  );
  assert_eq!(client.cancel_payout("po_123").await.unwrap().status, "pending");

  let balance = client.retrieve_balance().await.unwrap();
  assert_eq!(balance.available[0].amount, 10000);
  assert_eq!(balance.pending[0].amount, 500);
  assert_eq!(
    client
      .list_balance_transactions(Some("po_123"), Some(3))
      .await
      .unwrap()
      .data[0]
      .net,
    777
  );

  assert_eq!(
    client
      .create_product(&serde_json::json!({"name": "Pro plan"}))
      .await
      .unwrap()
      .name,
    "Pro plan"
  );
  assert_eq!(
    client
      .list_products(Some(true), Some(20))
      .await
      .unwrap()
      .data
      .len(),
    1
  );
  assert_eq!(
    client
      .create_price(&serde_json::json!({"product": "prod_1", "currency": "usd", "unit_amount": 800}))
      .await
      .unwrap()
      .id,
    "price_1"
  );
  assert_eq!(
    client
      .list_prices(Some("prod_1"), Some(20))
      .await
      .unwrap()
      .data
      .len(),
    1
  );

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/customers"),
      ("GET", "/v1/customers?email=buyer%40example.com&limit=5"),
      ("POST", "/v1/customers/cus_123"),
      ("DELETE", "/v1/customers/cus_123"),
      ("POST", "/v1/payouts"),
      ("GET", "/v1/payouts?status=pending&limit=10"),
      ("POST", "/v1/payouts/po_123/cancel"),
      ("GET", "/v1/balance"),
      ("GET", "/v1/balance_transactions?payout=po_123&limit=3"),
      ("POST", "/v1/products"),
      ("GET", "/v1/products?active=true&limit=20"),
      ("POST", "/v1/prices"),
      ("GET", "/v1/prices?product=prod_1&limit=20"),
    ]
  );
  assert_eq!(captured[4].idempotency_key.as_deref(), Some("payout-key-1"));
  let payout_fields = form_fields(&captured[4].body);
  assert_eq!(payout_fields.get("amount").map(String::as_str), Some("5000"));
  assert_eq!(payout_fields.get("currency").map(String::as_str), Some("usd"));
}

#[tokio::test]
async fn setup_intents_events_and_webhook_endpoints() {
  let setup_intent = r#"{"id":"seti_1","object":"setup_intent","status":"requires_payment_method","client_secret":"seti_1_secret","customer":"cus_123","usage":"off_session","created":1735689600,"metadata":{},"livemode":false}"#;
  let event = r#"{"id":"evt_1","object":"event","created":1735689600,"type":"payment_intent.succeeded","data":{"object":{"id":"pi_1","object":"payment_intent","amount":800}},"livemode":false,"pending_webhooks":0}"#;
  let event_list = format!(r#"{{"object":"list","has_more":false,"data":[{event}]}}"#);
  let endpoint = r#"{"id":"we_1","object":"webhook_endpoint","url":"https://merchant.example.com/stripe/notify","status":"enabled","enabled_events":["payment_intent.succeeded"],"created":1735689600,"livemode":false,"secret":"whsec_created"}"#;
  let endpoint_list = format!(r#"{{"object":"list","has_more":false,"data":[{endpoint}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, setup_intent),
    (200, setup_intent),
    (200, setup_intent),
    (200, event),
    (200, &event_list),
    (200, endpoint),
    (200, &endpoint_list),
    (200, endpoint),
    (200, endpoint),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_setup_intent(&serde_json::json!({"customer": "cus_123", "usage": "off_session"}))
    .await
    .unwrap();
  assert_eq!(created.id, "seti_1");
  assert_eq!(created.client_secret.as_deref(), Some("seti_1_secret"));
  assert_eq!(
    client
      .confirm_setup_intent("seti_1", &serde_json::json!({}))
      .await
      .unwrap()
      .id,
    "seti_1"
  );
  assert_eq!(
    client.cancel_setup_intent("seti_1").await.unwrap().status,
    "requires_payment_method"
  );

  assert_eq!(
    client.retrieve_event("evt_1").await.unwrap().event_type,
    "payment_intent.succeeded"
  );
  assert_eq!(
    client
      .list_events(Some("payment_intent.succeeded"), Some(5))
      .await
      .unwrap()
      .data
      .len(),
    1
  );

  let endpoint = client
    .create_webhook_endpoint(&serde_json::json!({
      "url": "https://merchant.example.com/stripe/notify",
      "enabled_events": ["payment_intent.succeeded"]
    }))
    .await
    .unwrap();
  assert_eq!(endpoint.secret.as_deref(), Some("whsec_created"));
  assert_eq!(
    client.list_webhook_endpoints(Some(10)).await.unwrap().data.len(),
    1
  );
  assert_eq!(
    client
      .update_webhook_endpoint("we_1", &serde_json::json!({"description": "prod"}))
      .await
      .unwrap()
      .id,
    "we_1"
  );
  assert_eq!(client.delete_webhook_endpoint("we_1").await.unwrap().id, "we_1");

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/setup_intents"),
      ("POST", "/v1/setup_intents/seti_1/confirm"),
      ("POST", "/v1/setup_intents/seti_1/cancel"),
      ("GET", "/v1/events/evt_1"),
      ("GET", "/v1/events?type=payment_intent.succeeded&limit=5"),
      ("POST", "/v1/webhook_endpoints"),
      ("GET", "/v1/webhook_endpoints?limit=10"),
      ("POST", "/v1/webhook_endpoints/we_1"),
      ("DELETE", "/v1/webhook_endpoints/we_1"),
    ]
  );
  let endpoint_fields = form_fields(&captured[5].body);
  assert_eq!(
    endpoint_fields.get("url").map(String::as_str),
    Some("https://merchant.example.com/stripe/notify")
  );
  assert_eq!(
    endpoint_fields.get("enabled_events[0]").map(String::as_str),
    Some("payment_intent.succeeded")
  );
}

#[tokio::test]
async fn payment_intent_lifecycle_endpoints() {
  let intent = r#"{"id":"pi_3Life","object":"payment_intent","amount":800,"amount_capturable":800,"amount_received":0,"currency":"usd","status":"requires_capture","metadata":{},"created":1735689600}"#;
  let list = format!(r#"{{"object":"list","has_more":false,"data":[{intent}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, intent),
    (200, intent),
    (200, intent),
    (200, intent),
    (200, &list),
    (200, &list),
    (200, intent),
    (200, &list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_payment_intent_with_key(
      &serde_json::json!({
        "amount": 800,
        "currency": "usd",
        "capture_method": "manual",
        "metadata": {"out_trade_no": "ORDER_LIFE"}
      }),
      Some("intent-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "pi_3Life");
  client.retrieve_payment_intent("pi_3Life").await.unwrap();
  client
    .confirm_payment_intent("pi_3Life", &serde_json::json!({"payment_method": "pm_card_visa"}))
    .await
    .unwrap();
  client
    .capture_payment_intent("pi_3Life", &serde_json::json!({"amount_to_capture": 800}))
    .await
    .unwrap();
  assert_eq!(
    client
      .list_payment_intents(Some("cus_123"), Some(5))
      .await
      .unwrap()
      .data
      .len(),
    1
  );
  assert_eq!(
    client
      .search_payment_intents("status:'succeeded'", Some(2))
      .await
      .unwrap()
      .data
      .len(),
    1
  );
  client
    .cancel_payment_intent(
      "pi_3Life",
      &serde_json::json!({"cancellation_reason": "requested_by_customer"}),
    )
    .await
    .unwrap();

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/payment_intents"),
      ("GET", "/v1/payment_intents/pi_3Life"),
      ("POST", "/v1/payment_intents/pi_3Life/confirm"),
      ("POST", "/v1/payment_intents/pi_3Life/capture"),
      ("GET", "/v1/payment_intents?customer=cus_123&limit=5"),
      (
        "GET",
        "/v1/payment_intents/search?query=status%3A%27succeeded%27&limit=2"
      ),
      ("POST", "/v1/payment_intents/pi_3Life/cancel"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("intent-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("capture_method").map(String::as_str), Some("manual"));
  assert_eq!(
    fields.get("metadata[out_trade_no]").map(String::as_str),
    Some("ORDER_LIFE")
  );
  let fields = form_fields(&captured[2].body);
  assert_eq!(
    fields.get("payment_method").map(String::as_str),
    Some("pm_card_visa")
  );
  let fields = form_fields(&captured[3].body);
  assert_eq!(fields.get("amount_to_capture").map(String::as_str), Some("800"));
  let fields = form_fields(&captured[6].body);
  assert_eq!(
    fields.get("cancellation_reason").map(String::as_str),
    Some("requested_by_customer")
  );
}

#[tokio::test]
async fn checkout_session_endpoints() {
  let session = r#"{"id":"cs_1","object":"checkout.session","url":"https://checkout.stripe.com/c/pay/cs_1","status":"open","payment_status":"unpaid","mode":"payment","client_reference_id":"ORDER_CS","amount_total":800,"currency":"usd","created":1735689600}"#;
  let expired = r#"{"id":"cs_1","object":"checkout.session","status":"expired","payment_status":"unpaid","mode":"payment","client_reference_id":"ORDER_CS","amount_total":800,"currency":"usd","created":1735689600}"#;
  let session_list = format!(r#"{{"object":"list","has_more":false,"data":[{session}]}}"#);
  let line_items = r#"{"object":"list","has_more":false,"data":[{"id":"li_1","object":"item","amount_total":800,"currency":"usd","quantity":1}]}"#;
  let (state, captured, _responses) = setup(vec![
    (200, session),
    (200, session),
    (200, expired),
    (200, &session_list),
    (200, line_items),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_checkout_session(
      &serde_json::json!({
        "mode": "payment",
        "success_url": "https://merchant.example.com/return",
        "line_items": [{"price_data": {"currency": "usd", "product_data": {"name": "Demo"}, "unit_amount": 800}, "quantity": 1}],
        "metadata": {"out_trade_no": "ORDER_CS"}
      }),
      Some("cs-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "cs_1");
  assert_eq!(
    client
      .retrieve_checkout_session("cs_1")
      .await
      .unwrap()
      .payment_status,
    "unpaid"
  );
  assert_eq!(
    client.expire_checkout_session("cs_1").await.unwrap().status,
    "expired"
  );
  assert_eq!(
    client
      .list_checkout_sessions(Some("pi_1"), Some(10))
      .await
      .unwrap()
      .data
      .len(),
    1
  );
  assert_eq!(
    client
      .list_checkout_session_line_items("cs_1", Some(5))
      .await
      .unwrap()
      .data
      .len(),
    1
  );

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/checkout/sessions"),
      ("GET", "/v1/checkout/sessions/cs_1"),
      ("POST", "/v1/checkout/sessions/cs_1/expire"),
      ("GET", "/v1/checkout/sessions?payment_intent=pi_1&limit=10"),
      ("GET", "/v1/checkout/sessions/cs_1/line_items?limit=5"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("cs-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(
    fields
      .get("line_items[0][price_data][product_data][name]")
      .map(String::as_str),
    Some("Demo")
  );
  assert_eq!(
    fields
      .get("line_items[0][price_data][unit_amount]")
      .map(String::as_str),
    Some("800")
  );
}

#[tokio::test]
async fn report_types_endpoints() {
  let report_type = r#"{"id":"balance_change_from_activity.itemized.7","object":"reporting.report_type","name":"Balance change from activity itemized","default_columns":["id","created"],"updated":1735689600,"livemode":false}"#;
  let report_type_list = format!(r#"{{"object":"list","has_more":false,"data":[{report_type}]}}"#);
  let report_run = r#"{"id":"frr_2","object":"reporting.report_run","created":1735689600,"status":"pending","report_type":"balance_change_from_activity.itemized.7"}"#;
  let report_run_list = format!(r#"{{"object":"list","has_more":false,"data":[{report_run}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, &report_type_list),
    (200, report_run),
    (200, &report_run_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let types = client.list_report_types().await.unwrap();
  assert_eq!(types.data[0].id, "balance_change_from_activity.itemized.7");
  assert_eq!(
    client
      .create_report_run(&serde_json::json!({"report_type": "balance_change_from_activity.itemized.7"}))
      .await
      .unwrap()
      .id,
    "frr_2"
  );
  assert_eq!(client.list_report_runs(Some(5)).await.unwrap().data.len(), 1);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("GET", "/v1/reporting/report_types"),
      ("POST", "/v1/reporting/report_runs"),
      ("GET", "/v1/reporting/report_runs?limit=5"),
    ]
  );
}

#[tokio::test]
async fn request_validation_rejects_bad_arguments() {
  let (state, _captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  assert!(matches!(
    client
      .create_payment(&CreatePaymentRequest::new(
        "",
        Amount::from_cents(1),
        "x",
        PaymentScene::Page
      ))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .create_payment(&CreatePaymentRequest::new(
        "ORDER_1",
        Amount::from_cents(0),
        "x",
        PaymentScene::Page
      ))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .query_payment(&QueryPaymentRequest::default())
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .refund(&RefundRequest::new("ORDER_1", "", Amount::from_cents(1)))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_payment_intent(" ").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .create_payment_intent(&serde_json::json!([1, 2]))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(StripeConfig::new("  ").unwrap_err(), Error::Config(_)));
}
