//! End-to-end tests for `rspay-qq` against a local mock XML gateway.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::{
  Amount, BillChannel, BillRequest, BillType, CreatePaymentRequest, NotifyRequest, PaymentChannel,
  PaymentPayload, PaymentScene, QueryPaymentRequest, RefundRequest, RefundState, TradeState,
};
use rspay_qq::sign::{SignType, sign_params};
use rspay_qq::xml::{parse_xml, to_xml};
use rspay_qq::{QqClient, QqConfig};

const MCH_ID: &str = "1368139502";
const API_KEY: &str = "GFDS8j98rewnmgl45wHTt980jg543abc";

type Captured = Arc<Mutex<Vec<BTreeMap<String, String>>>>;

#[derive(Clone)]
struct MockState {
  captured: Captured,
  api_key: String,
  sign_type: SignType,
  response: Arc<Mutex<BTreeMap<String, String>>>,
}

async fn mock_gateway(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let body = req.bytes().await.unwrap();
  let text = String::from_utf8_lossy(&body).into_owned();
  let params = parse_xml(&text).expect("valid QQ XML request");
  state.captured.lock().unwrap().push(params.clone());

  // Verify the merchant request signature.
  let sign = params.get("sign").cloned().unwrap_or_default();
  let mut verify_map = params.clone();
  verify_map.remove("sign");
  let expected = sign_params(&verify_map, state.sign_type, &state.api_key).unwrap();
  assert_eq!(sign, expected, "merchant request signature must verify");

  let mut response = state.response.lock().unwrap().clone();
  response
    .entry("return_code".to_string())
    .or_insert_with(|| "SUCCESS".to_string());
  response
    .entry("result_code".to_string())
    .or_insert_with(|| "SUCCESS".to_string());
  let sign = sign_params(&response, state.sign_type, &state.api_key).unwrap();
  response.insert("sign".to_string(), sign);
  let xml = to_xml(&response);
  Response::builder()
    .status(StatusCode::OK)
    .header_str("content-type", "text/xml")
    .body(desirable::Body::from(xml))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_gateway);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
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
    api_key: API_KEY.to_string(),
    sign_type: SignType::HmacSha256,
    response: response.clone(),
  };
  (state, captured, response)
}

fn client_for(base_url: &str) -> QqClient {
  let config = QqConfig::new(MCH_ID, API_KEY)
    .unwrap()
    .base_url(base_url)
    .notify_url("https://merchant.example.com/qq/notify");
  QqClient::new(config).unwrap()
}

#[tokio::test]
async fn native_payment_success() {
  let (state, captured, _response) = setup(&[("code_url", "weixin://wxpay/bizpayurl?pr=qq123")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let request = CreatePaymentRequest::new(
    "ORDER_1",
    Amount::from_cents(1),
    "QQ 测试商品",
    PaymentScene::Native,
  );
  let resp = client.create_payment(&request).await.unwrap();
  assert_eq!(resp.out_trade_no, "ORDER_1");
  match resp.payload {
    PaymentPayload::QrCode { code_url } => assert_eq!(code_url, "weixin://wxpay/bizpayurl?pr=qq123"),
    other => panic!("unexpected payload: {other:?}"),
  }

  let captured = captured.lock().unwrap();
  let sent = &captured[0];
  assert_eq!(sent.get("mch_id").map(String::as_str), Some(MCH_ID));
  assert_eq!(sent.get("trade_type").map(String::as_str), Some("NATIVE"));
  assert_eq!(sent.get("out_trade_no").map(String::as_str), Some("ORDER_1"));
  assert_eq!(sent.get("body").map(String::as_str), Some("QQ 测试商品"));
  assert_eq!(sent.get("total_fee").map(String::as_str), Some("1"));
  assert_eq!(sent.get("fee_type").map(String::as_str), Some("CNY"));
  assert_eq!(sent.get("sign_type").map(String::as_str), Some("HMAC-SHA256"));
  assert_eq!(
    sent.get("notify_url").map(String::as_str),
    Some("https://merchant.example.com/qq/notify")
  );
}

#[tokio::test]
async fn jsapi_and_app_payments() {
  let (state, captured, response) = setup(&[("prepay_id", "qq_prepay_001"), ("trade_type", "JSAPI")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let jsapi = CreatePaymentRequest::new(
    "ORDER_2",
    Amount::from_cents(250),
    "JSAPI 商品",
    PaymentScene::Jsapi {
      openid: "openid_001".into(),
    },
  );
  let resp = client.create_payment(&jsapi).await.unwrap();
  match resp.payload {
    PaymentPayload::PrepayId { prepay_id } => assert_eq!(prepay_id, "qq_prepay_001"),
    other => panic!("unexpected payload: {other:?}"),
  }
  {
    let captured_guard = captured.lock().unwrap();
    assert_eq!(
      captured_guard[0].get("trade_type").map(String::as_str),
      Some("JSAPI")
    );
    assert_eq!(
      captured_guard[0].get("openid").map(String::as_str),
      Some("openid_001")
    );
  }

  response.lock().unwrap().insert("trade_type".into(), "APP".into());
  let app = CreatePaymentRequest::new("ORDER_3", Amount::from_cents(100), "App 商品", PaymentScene::App);
  let resp = client.create_payment(&app).await.unwrap();
  match resp.payload {
    PaymentPayload::SdkParams { params } => assert_eq!(params["prepay_id"], "qq_prepay_001"),
    other => panic!("unexpected payload: {other:?}"),
  }
  let captured = captured.lock().unwrap();
  assert_eq!(captured[1].get("trade_type").map(String::as_str), Some("APP"));
}

#[tokio::test]
async fn query_close_and_refund() {
  let (state, captured, response) = setup(&[
    ("out_trade_no", "ORDER_4"),
    ("transaction_id", "qq_tx_001"),
    ("trade_state", "SUCCESS"),
    ("trade_state_desc", "支付成功"),
    ("total_fee", "100"),
    ("openid", "o1"),
    ("time_end", "2024-01-01 12:00:00"),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let query = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_4"))
    .await
    .unwrap();
  assert_eq!(query.state, TradeState::Paid);
  assert_eq!(query.trade_no.as_deref(), Some("qq_tx_001"));
  assert_eq!(query.total_amount, Some(Amount::from_cents(100)));
  assert_eq!(query.payer.as_deref(), Some("o1"));

  // close
  response.lock().unwrap().clear();
  client
    .close_payment(&rspay_core::ClosePaymentRequest {
      out_trade_no: "ORDER_4".into(),
    })
    .await
    .unwrap();

  // refund
  {
    let mut guard = response.lock().unwrap();
    guard.insert("out_trade_no".into(), "ORDER_4".into());
    guard.insert("out_refund_no".into(), "REFUND_1".into());
    guard.insert("refund_id".into(), "qq_refund_001".into());
    guard.insert("refund_fee".into(), "50".into());
    guard.insert("total_fee".into(), "100".into());
  }
  let mut refund_req = RefundRequest::new("ORDER_4", "REFUND_1", Amount::from_cents(50));
  refund_req.total_amount = Some(Amount::from_cents(100));
  let refund = client.refund(&refund_req).await.unwrap();
  assert_eq!(refund.state, RefundState::Success);
  assert_eq!(refund.refund_amount, Amount::from_cents(50));
  assert_eq!(refund.refund_id.as_deref(), Some("qq_refund_001"));

  // refund query
  {
    let mut guard = response.lock().unwrap();
    guard.clear();
    guard.insert("out_trade_no".into(), "ORDER_4".into());
    guard.insert("out_refund_no_0".into(), "REFUND_1".into());
    guard.insert("refund_id_0".into(), "qq_refund_001".into());
    guard.insert("refund_fee_0".into(), "50".into());
    guard.insert("refund_status_0".into(), "SUCCESS".into());
  }
  let refund_query = client
    .query_refund(&rspay_core::QueryRefundRequest {
      out_trade_no: "ORDER_4".into(),
      out_refund_no: "REFUND_1".into(),
    })
    .await
    .unwrap();
  assert_eq!(refund_query.state, RefundState::Success);
  assert_eq!(refund_query.refund_amount, Some(Amount::from_cents(50)));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("out_trade_no").map(String::as_str),
    Some("ORDER_4")
  );
  assert_eq!(
    captured[1].get("out_trade_no").map(String::as_str),
    Some("ORDER_4")
  );
  assert_eq!(captured[2].get("refund_fee").map(String::as_str), Some("50"));
  assert_eq!(captured[2].get("op_user_id").map(String::as_str), Some(MCH_ID));
  assert_eq!(
    captured[3].get("out_refund_no").map(String::as_str),
    Some("REFUND_1")
  );
}

#[tokio::test]
async fn notify_verification_and_parsing() {
  let config = QqConfig::new(MCH_ID, API_KEY).unwrap();
  let client = QqClient::new(config).unwrap();

  let mut fields = BTreeMap::new();
  fields.insert("appid".to_string(), "1000001".to_string());
  fields.insert("mch_id".to_string(), MCH_ID.to_string());
  fields.insert("nonce_str".to_string(), "abc123".to_string());
  fields.insert("trade_state".to_string(), "SUCCESS".to_string());
  fields.insert("out_trade_no".to_string(), "ORDER_5".to_string());
  fields.insert("transaction_id".to_string(), "qq_tx_005".to_string());
  fields.insert("total_fee".to_string(), "99".to_string());
  fields.insert("openid".to_string(), "o1".to_string());
  let sign = sign_params(&fields, SignType::HmacSha256, API_KEY).unwrap();
  fields.insert("sign".to_string(), sign);
  let xml = to_xml(&fields);

  let request = NotifyRequest::new(std::collections::HashMap::default(), xml.clone().into_bytes());
  let event = client.verify_notify(&request).unwrap();
  assert_eq!(event.channel, "qq");
  assert_eq!(event.event_type, "SUCCESS");
  assert_eq!(event.out_trade_no, "ORDER_5");
  assert_eq!(event.trade_no.as_deref(), Some("qq_tx_005"));
  assert_eq!(event.state, TradeState::Paid);
  assert_eq!(event.total_amount, Some(Amount::from_cents(99)));

  // Tampered amount must invalidate the signature.
  let tampered = xml.replace("<total_fee>99</total_fee>", "<total_fee>1</total_fee>");
  let request = NotifyRequest::new(std::collections::HashMap::default(), tampered.into_bytes());
  assert!(client.verify_notify(&request).is_err());
}

#[tokio::test]
async fn md5_sign_type_works() {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let mut response = BTreeMap::new();
  response.insert("code_url".to_string(), "qq://qr/md5".to_string());
  let response = Arc::new(Mutex::new(response));
  let state = MockState {
    captured: captured.clone(),
    api_key: API_KEY.to_string(),
    sign_type: SignType::Md5,
    response: response.clone(),
  };
  let base = spawn_mock(state).await;
  let config = QqConfig::new(MCH_ID, API_KEY)
    .unwrap()
    .base_url(&base)
    .sign_type(SignType::Md5);
  let client = QqClient::new(config).unwrap();
  let request = CreatePaymentRequest::new("ORDER_6", Amount::from_cents(1), "md5", PaymentScene::Native)
    .with_notify_url("https://merchant.example.com/qq/notify");
  let resp = client.create_payment(&request).await.unwrap();
  match resp.payload {
    PaymentPayload::QrCode { code_url } => assert_eq!(code_url, "qq://qr/md5"),
    other => panic!("unexpected payload: {other:?}"),
  }
  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].get("sign_type").map(String::as_str), Some("MD5"));
}

#[tokio::test]
async fn business_error_maps_to_channel_error() {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let mut response = BTreeMap::new();
  response.insert("return_code".to_string(), "SUCCESS".to_string());
  response.insert("result_code".to_string(), "FAIL".to_string());
  response.insert("err_code".to_string(), "ORDERPAID".to_string());
  response.insert("err_code_des".to_string(), "订单已支付".to_string());
  let response = Arc::new(Mutex::new(response));
  let state = MockState {
    captured,
    api_key: API_KEY.to_string(),
    sign_type: SignType::HmacSha256,
    response,
  };
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let err = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_7"))
    .await
    .unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "ORDERPAID");
  assert_eq!(channel.message, "订单已支付");
}

#[tokio::test]
async fn bill_requests_validate_required_fields() {
  let client = client_for("http://127.0.0.1:1");
  let mut fields = BTreeMap::new();
  fields.insert("bill_date".to_string(), "2024-01-01".to_string());
  fields.insert("bill_type".to_string(), "INVALID".to_string());
  assert!(client.statement_down(fields).await.is_err());

  let mut fields = BTreeMap::new();
  fields.insert("bill_date".to_string(), "2024-01-01".to_string());
  fields.insert("bill_type".to_string(), "ALL".to_string());
  fields.remove("bill_date");
  assert!(client.statement_down(fields).await.is_err());

  let mut fields = BTreeMap::new();
  fields.insert("bill_date".to_string(), "2024-01-01".to_string());
  fields.insert("acc_type".to_string(), "INVALID".to_string());
  assert!(client.acc_roll(fields).await.is_err());

  let mut fields = BTreeMap::new();
  fields.insert("acc_type".to_string(), "CASH".to_string());
  assert!(client.acc_roll(fields).await.is_err());
}

#[tokio::test]
async fn bill_channel_apply_and_download() {
  let (state, captured, response) = setup(&[("data", "order_id,total_fee\nQQ_ORDER_1,100\n")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let bill = client
    .apply_bill(&BillRequest {
      bill_date: "2024-01-01".into(),
      bill_type: BillType::Trade,
      account_type: None,
      extra: None,
    })
    .await
    .unwrap();
  assert!(bill.download_url.starts_with("data:text/csv;base64,"));
  let decoded = client.download_bill(&bill.download_url).await.unwrap();
  assert_eq!(
    String::from_utf8(decoded).unwrap(),
    "order_id,total_fee\nQQ_ORDER_1,100\n"
  );

  response
    .lock()
    .unwrap()
    .insert("data".into(), "order_id,amount\nQQ_ORDER_1,100\n".into());
  let fund_bill = client
    .apply_bill(&BillRequest {
      bill_date: "2024-01-01".into(),
      bill_type: BillType::FundFlow,
      account_type: None,
      extra: None,
    })
    .await
    .unwrap();
  let decoded = client.download_bill(&fund_bill.download_url).await.unwrap();
  assert_eq!(
    String::from_utf8(decoded).unwrap(),
    "order_id,amount\nQQ_ORDER_1,100\n"
  );

  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured.len(), 2);
    assert_eq!(
      captured[0].get("bill_date").map(String::as_str),
      Some("2024-01-01")
    );
    assert_eq!(captured[0].get("bill_type").map(String::as_str), Some("ALL"));
    assert_eq!(
      captured[1].get("bill_date").map(String::as_str),
      Some("2024-01-01")
    );
    assert_eq!(captured[1].get("acc_type").map(String::as_str), Some("CASH"));
  }

  // Validation.
  assert!(
    client
      .apply_bill(&BillRequest {
        bill_date: String::new(),
        bill_type: BillType::Trade,
        account_type: None,
        extra: None,
      })
      .await
      .is_err()
  );
  assert!(
    client
      .download_bill("https://example.com/bill.csv")
      .await
      .is_err()
  );
}
