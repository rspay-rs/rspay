//! Integration tests for `rspay-lakala`.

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
use rspay_lakala::sign;
use rspay_lakala::{LakalaClient, LakalaConfig};

const PARTNER: &str = "PARTNER123";
const CREDENTIAL: &str = "cred123";
const BASE: &str = "http://127.0.0.1:1";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  method: String,
  path: String,
  body: String,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  response_body: Arc<Mutex<String>>,
  response_status: u16,
}

async fn mock_api(
  State(state): State<MockState>,
  method: Method,
  uri: Uri,
  _headers: HeaderMap,
  body: Bytes,
) -> Response {
  let path = uri
    .path_and_query()
    .map_or_else(|| uri.path().to_string(), |pq| pq.as_str().to_string());
  // Verify signature from query params.
  let query = uri.query().unwrap_or_default();
  let params: std::collections::BTreeMap<String, String> = url_decode_query(query);
  let expected = sign::sign(
    PARTNER,
    params.get("time").map(String::as_str).unwrap_or_default(),
    params.get("nonce_str").map(String::as_str).unwrap_or_default(),
    CREDENTIAL,
  );
  assert_eq!(params.get("sign").map(String::as_str), Some(expected.as_str()));
  state.captured.lock().unwrap().push(CapturedRequest {
    method: method.as_str().to_string(),
    path,
    body: String::from_utf8_lossy(&body).into_owned(),
  });
  let body = state.response_body.lock().unwrap().clone();
  Response::builder()
    .status(StatusCode::from_u16(state.response_status).unwrap())
    .header("content-type", "application/json")
    .body(axum::body::Body::from(body))
    .unwrap()
}

fn url_decode_query(query: &str) -> std::collections::BTreeMap<String, String> {
  let mut map = std::collections::BTreeMap::new();
  for pair in query.split('&') {
    if let Some((k, v)) = pair.split_once('=') {
      map.insert(decode(k), decode(v));
    }
  }
  map
}

fn decode(s: &str) -> String {
  let mut out = Vec::new();
  let bytes = s.as_bytes();
  let mut i = 0;
  while i < bytes.len() {
    if bytes[i] == b'%'
      && i + 2 < bytes.len()
      && let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16)
    {
      out.push(v);
      i += 3;
      continue;
    }
    out.push(bytes[i]);
    i += 1;
  }
  String::from_utf8_lossy(&out).into_owned()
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

fn setup(response_body: &str) -> (MockState, Captured, Arc<Mutex<String>>) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let response = Arc::new(Mutex::new(response_body.to_string()));
  let state = MockState {
    captured: captured.clone(),
    response_body: response.clone(),
    response_status: 200,
  };
  (state, captured, response)
}

fn client_for(base_url: &str) -> LakalaClient {
  let config = LakalaConfig::new(PARTNER, CREDENTIAL)
    .unwrap()
    .base_url(base_url)
    .notify_url("https://merchant.example.com/lakala/notify");
  LakalaClient::new(config).unwrap()
}

#[tokio::test]
async fn native_qrcode_payment() {
  let (state, captured, _response) = setup(
    r#"{"return_code":"SUCCESS","result_code":"SUCCESS","order_id":"LK_1","partner_order_id":"ORDER_1","code_url":"https://qr.lakala.com/abc","channel":"Wechat"}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let request = CreatePaymentRequest::new(
    "ORDER_1",
    Amount::from_cents(100),
    "拉卡拉测试",
    PaymentScene::Native,
  )
  .with_notify_url("https://merchant.example.com/notify");
  let resp = client.create_payment(&request).await.unwrap();
  assert_eq!(resp.out_trade_no, "ORDER_1");
  match resp.payload {
    PaymentPayload::QrCode { code_url } => assert_eq!(code_url, "https://qr.lakala.com/abc"),
    other => panic!("unexpected payload: {other:?}"),
  }
  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "PUT");
  assert!(
    captured[0]
      .path
      .starts_with("/api/v1.0/gateway/partners/PARTNER123/orders/ORDER_1?")
  );
  let body: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(body["price"], 100);
  assert_eq!(body["channel"], "Wechat");
}

#[tokio::test]
async fn query_and_refund() {
  let (state, captured, response) = setup(
    r#"{"return_code":"SUCCESS","result_code":"SUCCESS","order_id":"LK_2","partner_order_id":"ORDER_2","total_fee":100,"real_fee":100,"status":"SUCCESS","pay_time":"2024-01-01 12:00:00","customer_id":"cust_1","channel":"Wechat"}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let query = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_2"))
    .await
    .unwrap();
  assert_eq!(query.state, TradeState::Paid);
  assert_eq!(query.trade_no.as_deref(), Some("LK_2"));
  assert_eq!(query.total_amount, Some(Amount::from_cents(100)));

  *response.lock().unwrap() = r#"{"return_code":"SUCCESS","result_code":"SUCCESS","refund_id":"RF_1","partner_refund_id":"REFUND_1","amount":50,"currency":"JPY"}"#.to_string();
  let refund = client
    .refund(&RefundRequest::new("ORDER_2", "REFUND_1", Amount::from_cents(50)))
    .await
    .unwrap();
  assert_eq!(refund.refund_id.as_deref(), Some("RF_1"));
  assert_eq!(refund.refund_amount, Amount::from_cents(50));
  assert_eq!(refund.state, RefundState::Success);

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "GET");
  assert_eq!(captured[1].method, "PUT");
  assert!(
    captured[1]
      .path
      .starts_with("/api/v1.0/gateway/partners/PARTNER123/orders/ORDER_2/refunds/REFUND_1?")
  );
}

#[tokio::test]
async fn notify_verification() {
  let client = client_for(BASE);
  let mut fields = serde_json::Map::new();
  fields.insert("time".into(), serde_json::json!("1700000000000"));
  fields.insert("nonce_str".into(), serde_json::json!("nonce123"));
  fields.insert("partner_order_id".into(), serde_json::json!("ORDER_3"));
  fields.insert("order_id".into(), serde_json::json!("LK_3"));
  fields.insert("total_fee".into(), serde_json::json!(99));
  fields.insert("pay_time".into(), serde_json::json!("2024-01-01 12:00:00"));
  fields.insert("payment_id".into(), serde_json::json!("PAY_1"));
  let signature = sign::sign(PARTNER, "1700000000000", "nonce123", CREDENTIAL);
  fields.insert("sign".into(), serde_json::json!(signature));
  let body = serde_json::to_vec(&serde_json::Value::Object(fields)).unwrap();
  let request = NotifyRequest::new(std::collections::HashMap::default(), body);
  let event = client.verify_notify(&request).unwrap();
  assert_eq!(event.channel, "lakala");
  assert_eq!(event.out_trade_no, "ORDER_3");
  assert_eq!(event.state, TradeState::Paid);
  assert_eq!(event.total_amount, Some(Amount::from_cents(99)));
}
