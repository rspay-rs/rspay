//! End-to-end tests for `rspay-paypal` against a local mock PayPal REST API.

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::Response;
use axum::routing::any;
use rspay_core::{
  Amount, CreatePaymentRequest, NotifyRequest, PaymentChannel, PaymentPayload, PaymentScene,
  QueryPaymentRequest, RefundRequest, RefundState, TradeState,
};
use rspay_paypal::{Patch, PaypalClient, PaypalConfig};

const CLIENT_ID: &str = "client-id-123";
const CLIENT_SECRET: &str = "client-secret-456";
const WEBHOOK_ID: &str = "WH-123456789";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  method: String,
  path: String,
  authorization: String,
  body: String,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  responses: Arc<Mutex<Vec<(u16, String)>>>,
}

async fn mock_api(
  State(state): State<MockState>,
  method: Method,
  uri: Uri,
  headers: HeaderMap,
  body: Bytes,
) -> Response {
  let path = uri
    .path_and_query()
    .map_or_else(|| uri.path().to_string(), |pq| pq.as_str().to_string());
  state.captured.lock().unwrap().push(CapturedRequest {
    method: method.as_str().to_string(),
    path,
    authorization: headers
      .get("authorization")
      .and_then(|v| v.to_str().ok())
      .unwrap_or_default()
      .to_string(),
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
    .header("content-type", "application/json")
    .body(axum::body::Body::from(body))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let app = Router::new().fallback(any(mock_api)).with_state(state);
  let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
  let addr = listener.local_addr().unwrap();
  tokio::spawn(async move {
    axum::serve(listener, app).await.unwrap();
  });
  format!("http://{addr}")
}

type Responses = Arc<Mutex<Vec<(u16, String)>>>;

fn setup(responses: Vec<(u16, &str)>) -> (MockState, Captured, Responses) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let responses: Arc<Mutex<Vec<(u16, String)>>> = Arc::new(Mutex::new(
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

async fn client_for(base_url: &str) -> PaypalClient {
  let config = PaypalConfig::new(CLIENT_ID, CLIENT_SECRET)
    .unwrap()
    .base_url(base_url)
    .webhook_id(WEBHOOK_ID)
    .auto_refresh_token(false);
  PaypalClient::new(config).await.unwrap()
}

const TOKEN_RESPONSE: &str = r#"{"scope":"https://uri.paypal.com/services/payments/payment","access_token":"A21AA-token","token_type":"Bearer","app_id":"APP-80W284485P519543T","expires_in":32400,"nonce":"nonce"}"#;

#[tokio::test]
async fn oauth_token_is_requested_with_basic_auth() {
  let (state, captured, _responses) = setup(vec![(200, TOKEN_RESPONSE)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;
  assert_eq!(client.config().client_id(), CLIENT_ID);
  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v1/oauth2/token");
  // Basic base64("client-id-123:client-secret-456")
  let expected = base64_encode(format!("{CLIENT_ID}:{CLIENT_SECRET}").as_bytes());
  assert_eq!(captured[0].authorization, format!("Basic {expected}"));
  assert_eq!(captured[0].body, "grant_type=client_credentials");
}

#[tokio::test]
async fn create_order_and_capture_payment() {
  let order_response = r#"{"id":"5O190127TN364715T","status":"CREATED","intent":"CAPTURE","purchase_units":[{"reference_id":"ORDER_1","amount":{"currency_code":"USD","value":"8.00"}}],"links":[{"href":"https://www.paypal.com/checkoutnow?token=5O190127TN364715T","rel":"approve","method":"GET"},{"href":"https://api-m.paypal.com/v2/checkout/orders/5O190127TN364715T","rel":"self","method":"GET"}],"create_time":"2024-01-01T12:00:00Z"}"#;
  let (state, captured, responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (201, order_response),
    (201, order_response),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let request = CreatePaymentRequest::new(
    "ORDER_1",
    Amount::from_yuan_str("8.00").unwrap(),
    "Test order",
    PaymentScene::H5,
  )
  .with_return_url("https://merchant.example.com/return");
  let resp = client.create_payment(&request).await.unwrap();
  assert_eq!(resp.out_trade_no, "ORDER_1");
  match resp.payload {
    PaymentPayload::RedirectUrl { url } => {
      assert_eq!(url, "https://www.paypal.com/checkoutnow?token=5O190127TN364715T");
    }
    other => panic!("unexpected payload: {other:?}"),
  }

  // Capture via the Payments channel is done with the raw API: verify the
  // request body sent for create_order.
  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[1].method, "POST");
    assert_eq!(captured[1].path, "/v2/checkout/orders");
    assert_eq!(captured[1].authorization, "Bearer A21AA-token");
    let sent: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
    assert_eq!(sent["intent"], "CAPTURE");
    assert_eq!(sent["purchase_units"][0]["reference_id"], "ORDER_1");
    assert_eq!(sent["purchase_units"][0]["amount"]["currency_code"], "USD");
    assert_eq!(sent["purchase_units"][0]["amount"]["value"], "8.00");
    assert_eq!(
      sent["application_context"]["return_url"],
      "https://merchant.example.com/return"
    );
  }

  // Direct order capture API call.
  let captured_order = r#"{"id":"5O190127TN364715T","status":"COMPLETED","intent":"CAPTURE","purchase_units":[{"reference_id":"ORDER_1","amount":{"currency_code":"USD","value":"8.00"},"payments":{"captures":[{"id":"CAP-1","status":"COMPLETED","amount":{"currency_code":"USD","value":"8.00"}}]}}]}"#;
  responses
    .lock()
    .unwrap()
    .insert(0, (201, captured_order.to_string()));
  let captured_resp = client.order_capture("5O190127TN364715T", None).await.unwrap();
  assert_eq!(captured_resp.status, "COMPLETED");
  let captured = captured.lock().unwrap();
  assert_eq!(captured[2].path, "/v2/checkout/orders/5O190127TN364715T/capture");
}

#[tokio::test]
async fn order_detail_and_patch_update() {
  let order = r#"{"id":"ORDER_2","status":"APPROVED","intent":"AUTHORIZE","purchase_units":[{"reference_id":"REF_2","invoice_id":"INV_2","amount":{"currency_code":"EUR","value":"12.34"}}],"payer":{"email_address":"buyer@example.com"}}"#;
  let (state, captured, _responses) = setup(vec![(200, TOKEN_RESPONSE), (200, order), (204, "")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let query = client
    .query_payment(&QueryPaymentRequest::by_trade_no("ORDER_2"))
    .await
    .unwrap();
  assert_eq!(query.state, TradeState::Pending);
  assert_eq!(query.trade_no.as_deref(), Some("ORDER_2"));
  assert_eq!(query.out_trade_no, "REF_2");
  assert_eq!(query.total_amount, Some(Amount::from_cents(1234)));
  assert_eq!(query.payer.as_deref(), Some("buyer@example.com"));

  let patches = vec![
    Patch::replace(
      "/purchase_units/@reference_id=='REF_2'/description",
      serde_json::json!("updated"),
    ),
    Patch::add(
      "/purchase_units/@reference_id=='REF_2'/custom_id",
      serde_json::json!("c1"),
    ),
  ];
  client.update_order("ORDER_2", &patches).await.unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].method, "GET");
  assert_eq!(captured[1].path, "/v2/checkout/orders/ORDER_2");
  assert_eq!(captured[2].method, "PATCH");
  let sent: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(sent[0]["op"], "replace");
  assert_eq!(sent[1]["op"], "add");
}

#[tokio::test]
async fn refund_flow_maps_capture_refund_to_unified_types() {
  let refund_response = r#"{"id":"REFUND-1","status":"COMPLETED","amount":{"currency_code":"USD","value":"2.50"},"invoice_id":"INV_3","note_to_payer":"partial refund","create_time":"2024-01-01T12:00:00Z"}"#;
  let (state, captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (201, refund_response),
    (200, refund_response),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let mut request = RefundRequest::new("CAPTURE-1", "REFUND-1", Amount::from_cents(250));
  request.reason = Some("partial refund".into());
  let refund = client.refund(&request).await.unwrap();
  assert_eq!(refund.state, RefundState::Success);
  assert_eq!(refund.refund_amount, Amount::from_cents(250));
  assert_eq!(refund.refund_id.as_deref(), Some("REFUND-1"));

  let query = client
    .query_refund(&rspay_core::QueryRefundRequest {
      out_trade_no: "CAPTURE-1".into(),
      out_refund_no: "REFUND-1".into(),
    })
    .await
    .unwrap();
  assert_eq!(query.state, RefundState::Success);
  assert_eq!(query.refund_amount, Some(Amount::from_cents(250)));

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].path, "/v2/payments/captures/CAPTURE-1/refund");
  let sent: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(sent["amount"]["value"], "2.50");
  assert_eq!(sent["note_to_payer"], "partial refund");
  assert_eq!(captured[2].path, "/v2/payments/refunds/REFUND-1");
}

#[tokio::test]
async fn webhook_signature_verification_and_event_mapping() {
  let (state, captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (200, r#"{"verification_status":"SUCCESS"}"#),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let event = serde_json::json!({
    "id": "WH-EVT-1",
    "create_time": "2024-01-01T12:00:00Z",
    "resource_type": "capture",
    "event_type": "PAYMENT.CAPTURE.COMPLETED",
    "resource": {
      "id": "CAPTURE-1",
      "status": "COMPLETED",
      "invoice_id": "ORDER_9",
      "amount": { "currency_code": "USD", "value": "8.00" }
    }
  });
  let body = serde_json::to_vec(&event).unwrap();
  let mut headers = std::collections::HashMap::new();
  headers.insert("PAYPAL-AUTH-ALGO".to_string(), "SHA256withRSA".to_string());
  headers.insert(
    "PAYPAL-CERT-URL".to_string(),
    "https://api.paypal.com/cert".to_string(),
  );
  headers.insert("PAYPAL-TRANSMISSION-ID".to_string(), "tx-1".to_string());
  headers.insert("PAYPAL-TRANSMISSION-SIG".to_string(), "sig".to_string());
  headers.insert(
    "PAYPAL-TRANSMISSION-TIME".to_string(),
    "2024-01-01T12:00:00Z".to_string(),
  );
  let request = NotifyRequest::new(headers, body);

  let notify = client.verify_notify_async(&request).await.unwrap();
  assert_eq!(notify.channel, "paypal");
  assert_eq!(notify.event_type, "PAYMENT.CAPTURE.COMPLETED");
  assert_eq!(notify.out_trade_no, "ORDER_9");
  assert_eq!(notify.trade_no.as_deref(), Some("CAPTURE-1"));
  assert_eq!(notify.state, TradeState::Paid);
  assert_eq!(notify.total_amount, Some(Amount::from_cents(800)));
  assert_eq!(notify.notify_id.as_deref(), Some("WH-EVT-1"));

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].path, "/v1/notifications/verify-webhook-signature");
  let sent: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(sent["webhook_id"], WEBHOOK_ID);
  assert_eq!(sent["transmission_id"], "tx-1");
  assert_eq!(sent["auth_algo"], "SHA256withRSA");
  assert_eq!(sent["webhook_event"]["event_type"], "PAYMENT.CAPTURE.COMPLETED");
}

#[tokio::test]
async fn failed_webhook_verification_is_rejected() {
  let (state, _captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (200, r#"{"verification_status":"FAILURE"}"#),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;
  let event = serde_json::json!({"id":"E1","event_type":"PAYMENT.CAPTURE.COMPLETED","resource":{}});
  let request = NotifyRequest::new(
    std::collections::HashMap::default(),
    serde_json::to_vec(&event).unwrap(),
  );
  let err = client.verify_notify_async(&request).await.unwrap_err();
  assert!(matches!(err, rspay_core::Error::Signature(_)), "got {err:?}");
}

#[tokio::test]
async fn payout_and_webhook_management_endpoints() {
  let payout = r#"{"batch_header":{"payout_batch_id":"BATCH-1","batch_status":"PENDING","sender_batch_id":"SB-1"},"links":[{"href":"https://api.paypal.com/v1/payments/payouts/BATCH-1","rel":"self"}]}"#;
  let webhook = r#"{"id":"WH-123","url":"https://merchant.example.com/webhook","event_types":[{"name":"PAYMENT.CAPTURE.COMPLETED","status":"ENABLED"}]}"#;
  let (state, captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (201, payout),
    (
      200,
      r#"{"webhooks":[{"id":"WH-123","url":"https://merchant.example.com/webhook"}]}"#,
    ),
    (201, webhook),
    (204, ""),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;

  let body = rspay_paypal::build_batch_payout_body(
    "SB-1",
    &[rspay_paypal::PayoutItem {
      recipient_type: "EMAIL".into(),
      receiver: "receiver@example.com".into(),
      amount: Some(rspay_paypal::Money {
        currency_code: "USD".into(),
        value: "1.00".into(),
      }),
      note: "payout".into(),
      sender_item_id: "ITEM-1".into(),
    }],
  );
  let created = client.create_batch_payout(body).await.unwrap();
  assert_eq!(created.batch_header.as_ref().unwrap().payout_batch_id, "BATCH-1");

  let list = client.list_webhooks().await.unwrap();
  assert_eq!(list.len(), 1);
  assert_eq!(list[0].url, "https://merchant.example.com/webhook");

  let created_webhook = client
    .create_webhook(
      "https://merchant.example.com/webhook",
      &["PAYMENT.CAPTURE.COMPLETED"],
    )
    .await
    .unwrap();
  assert_eq!(created_webhook.id, "WH-123");

  client.delete_webhook("WH-123").await.unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].path, "/v1/payments/payouts");
  let sent: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(sent["sender_batch_header"]["sender_batch_id"], "SB-1");
  assert_eq!(sent["items"][0]["receiver"], "receiver@example.com");
  assert_eq!(captured[2].path, "/v1/notifications/webhooks");
  assert_eq!(captured[3].method, "POST");
  assert_eq!(captured[4].method, "DELETE");
}

#[tokio::test]
async fn api_error_is_mapped_to_channel_error() {
  let (state, _captured, _responses) = setup(vec![
    (200, TOKEN_RESPONSE),
    (
      422,
      r#"{"name":"UNPROCESSABLE_ENTITY","message":"The requested action could not be performed","debug_id":"dbg","details":[{"issue":"ORDER_ALREADY_CAPTURED","description":"Order already captured"}]}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base).await;
  let err = client.order_capture("ORDER_X", None).await.unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "UNPROCESSABLE_ENTITY");
  assert!(channel.message.contains("ORDER_ALREADY_CAPTURED"));
}

fn base64_encode(data: &[u8]) -> String {
  use base64::Engine;
  base64::engine::general_purpose::STANDARD.encode(data)
}
