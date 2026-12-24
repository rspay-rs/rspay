//! Integration tests for `rspay-saobei`.

use std::collections::BTreeMap;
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
use rspay_saobei::{SaobeiClient, SaobeiConfig, sign};

const INST_NO: &str = "INST_001";
const MERCHANT_NO: &str = "MCH_001";
const TERMINAL_ID: &str = "TERM_001";
const ACCESS_TOKEN: &str = "TOKEN_ABC";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  path: String,
  body: String,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  response: Arc<Mutex<BTreeMap<String, String>>>,
}

async fn mock_api(
  State(state): State<MockState>,
  _method: Method,
  uri: Uri,
  _headers: HeaderMap,
  body: Bytes,
) -> Response {
  let text = String::from_utf8_lossy(&body).into_owned();
  let params: BTreeMap<String, String> = serde_json::from_str(&text).unwrap_or_default();
  // Verify request signature.
  let expected = sign::sign(&params, ACCESS_TOKEN);
  assert_eq!(
    params.get("key_sign").map(String::as_str),
    Some(expected.as_str())
  );
  state.captured.lock().unwrap().push(CapturedRequest {
    path: uri.path().to_string(),
    body: text,
  });
  let mut response = state.response.lock().unwrap().clone();
  response.insert("return_code".into(), "01".into());
  response.insert("result_code".into(), "01".into());
  let mut sign_map = response.clone();
  sign_map.remove("key_sign");
  let signature = sign::sign(&sign_map, ACCESS_TOKEN);
  response.insert("key_sign".into(), signature);
  let json = serde_json::to_string(&response).unwrap();
  Response::builder()
    .status(StatusCode::OK)
    .header("content-type", "application/json")
    .body(axum::body::Body::from(json))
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

fn setup(response: &[(&str, &str)]) -> (MockState, Captured, Arc<Mutex<BTreeMap<String, String>>>) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let map: BTreeMap<String, String> = response
    .iter()
    .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
    .collect();
  let response = Arc::new(Mutex::new(map));
  let state = MockState {
    captured: captured.clone(),
    response: response.clone(),
  };
  (state, captured, response)
}

fn client_for(base_url: &str) -> SaobeiClient {
  let config = SaobeiConfig::new(INST_NO, "key", MERCHANT_NO, TERMINAL_ID, ACCESS_TOKEN)
    .unwrap()
    .base_url(base_url);
  SaobeiClient::new(config).unwrap()
}

#[tokio::test]
async fn mini_pay_returns_sdk_params() {
  let (state, captured, _response) = setup(&[
    ("pay_type", "010"),
    ("merchant_no", MERCHANT_NO),
    ("terminal_id", TERMINAL_ID),
    ("terminal_trace", "ORDER_1"),
    ("total_fee", "100"),
    ("out_trade_no", "LC_1"),
    ("appId", "wx_app"),
    ("timeStamp", "1700000000"),
    ("nonceStr", "nonce"),
    ("package_str", "prepay_id=wx123"),
    ("signType", "MD5"),
    ("paySign", "sign_value"),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let request = CreatePaymentRequest::new(
    "ORDER_1",
    Amount::from_cents(100),
    "扫呗测试",
    PaymentScene::Jsapi {
      openid: "openid_1".into(),
    },
  );
  let resp = client.create_payment(&request).await.unwrap();
  match resp.payload {
    PaymentPayload::SdkParams { params } => {
      assert_eq!(params["appId"], "wx_app");
      assert_eq!(params["package"], "prepay_id=wx123");
      assert_eq!(params["paySign"], "sign_value");
    }
    other => panic!("unexpected payload: {other:?}"),
  }
  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/pay/open/minipay");
  let sent: BTreeMap<String, String> = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent.get("pay_ver").map(String::as_str), Some("201"));
  assert_eq!(sent.get("service_id").map(String::as_str), Some("015"));
  assert_eq!(sent.get("merchant_no").map(String::as_str), Some(MERCHANT_NO));
  assert_eq!(sent.get("terminal_id").map(String::as_str), Some(TERMINAL_ID));
  assert_eq!(sent.get("open_id").map(String::as_str), Some("openid_1"));
  assert_eq!(sent.get("total_fee").map(String::as_str), Some("100"));
}

#[tokio::test]
async fn query_and_refund() {
  let (state, captured, response) = setup(&[
    ("pay_type", "010"),
    ("terminal_trace", "ORDER_2"),
    ("total_fee", "100"),
    ("out_trade_no", "LC_2"),
    ("trade_state", "SUCCESS"),
    ("channel_trade_no", "WX_2"),
    ("user_id", "user_1"),
    ("pay_time", "20240101120000"),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let query = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_2"))
    .await
    .unwrap();
  assert_eq!(query.state, TradeState::Paid);
  assert_eq!(query.trade_no.as_deref(), Some("LC_2"));
  assert_eq!(query.total_amount, Some(Amount::from_cents(100)));

  *response.lock().unwrap() = [
    ("pay_type", "010"),
    ("terminal_trace", "REFUND_1"),
    ("refund_fee", "50"),
    ("out_trade_no", "LC_2"),
    ("out_refund_no", "RF_1"),
  ]
  .into_iter()
  .map(|(k, v)| (k.to_string(), v.to_string()))
  .collect();
  let refund = client
    .refund(&RefundRequest::new("ORDER_2", "REFUND_1", Amount::from_cents(50)))
    .await
    .unwrap();
  assert_eq!(refund.state, RefundState::Success);
  assert_eq!(refund.refund_amount, Amount::from_cents(50));

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/pay/open/query");
  assert_eq!(captured[1].path, "/pay/open/refund");
}

#[tokio::test]
async fn notify_verification() {
  let client = client_for("http://127.0.0.1:1");
  let mut fields = BTreeMap::new();
  fields.insert("terminal_trace".to_string(), "ORDER_3".to_string());
  fields.insert("out_trade_no".to_string(), "LC_3".to_string());
  fields.insert("total_fee".to_string(), "99".to_string());
  fields.insert("trade_state".to_string(), "SUCCESS".to_string());
  let signature = sign::sign(&fields, ACCESS_TOKEN);
  fields.insert("key_sign".to_string(), signature);
  let body = serde_json::to_vec(&fields).unwrap();
  let request = NotifyRequest::new(std::collections::HashMap::default(), body);
  let event = client.verify_notify(&request).unwrap();
  assert_eq!(event.channel, "saobei");
  assert_eq!(event.out_trade_no, "ORDER_3");
  assert_eq!(event.state, TradeState::Paid);
  assert_eq!(event.total_amount, Some(Amount::from_cents(99)));
}
