//! Integration tests for `rspay-allinpay`.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_allinpay::{AllinpayClient, AllinpayConfig};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};
use rspay_core::{
  Amount, CreatePaymentRequest, NotifyRequest, PaymentChannel, PaymentPayload, PaymentScene,
  QueryPaymentRequest, RefundRequest, RefundState, TradeState,
};

const APP_PRIVATE: &str = include_str!("fixtures/app_private.pem");
const APP_PUBLIC: &str = include_str!("fixtures/app_public.pem");
const ALLINPAY_PRIVATE: &str = include_str!("fixtures/alipay_private.pem");
const ALLINPAY_PUBLIC: &str = include_str!("fixtures/alipay_public.pem");
const CUS_ID: &str = "1900000001";
const APP_ID: &str = "app_001";

type Captured = Arc<Mutex<Vec<BTreeMap<String, String>>>>;

#[derive(Clone)]
struct MockState {
  captured: Captured,
  signer: RsaSigner,
  verifier: RsaVerifier,
  response: Arc<Mutex<BTreeMap<String, String>>>,
}

async fn mock_api(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let body = req.bytes().await.unwrap();
  let params: BTreeMap<String, String> = form_urlencoded::parse(&body)
    .map(|(k, v)| (k.into_owned(), v.into_owned()))
    .collect();
  // Verify merchant request signature (SHA1, canonical string excluding sign).
  let sign = params.get("sign").cloned().unwrap_or_default();
  let mut verify_map = params.clone();
  verify_map.remove("sign");
  let canonical = rspay_allinpay::canonicalize(&verify_map);
  state
    .verifier
    .verify(HashAlgorithm::Sha1, canonical.as_bytes(), &sign)
    .expect("merchant signature must verify");
  state.captured.lock().unwrap().push(params);

  let mut response = state.response.lock().unwrap().clone();
  response.insert("cusid".into(), CUS_ID.into());
  response.insert("appid".into(), APP_ID.into());
  let mut sign_map = response.clone();
  sign_map.remove("sign");
  let canonical = rspay_allinpay::canonicalize(&sign_map);
  let signature = state
    .signer
    .sign(HashAlgorithm::Sha1, canonical.as_bytes())
    .unwrap();
  response.insert("sign".into(), signature);
  let json = serde_json::to_string(&response).unwrap();
  Response::builder()
    .status(StatusCode::OK)
    .header_str("content-type", "application/json")
    .body(desirable::Body::from(json))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_api);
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
    signer: RsaSigner::from_pem(ALLINPAY_PRIVATE).unwrap(),
    verifier: RsaVerifier::from_pem(APP_PUBLIC).unwrap(),
    response: response.clone(),
  };
  (state, captured, response)
}

fn client_for(base_url: &str) -> AllinpayClient {
  let config = AllinpayConfig::new(CUS_ID, APP_ID, APP_PRIVATE, ALLINPAY_PUBLIC)
    .unwrap()
    .base_url(base_url)
    .notify_url("https://merchant.example.com/allinpay/notify");
  AllinpayClient::new(config).unwrap()
}

#[tokio::test]
async fn native_payment_and_query() {
  let (state, captured, response) = setup(&[
    ("retcode", "SUCCESS"),
    ("retmsg", "ok"),
    ("trxid", "TRX_1"),
    ("reqsn", "ORDER_1"),
    ("trxstatus", "0000"),
    ("payinfo", "https://syb.allinpay.com/qr/abc"),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let request = CreatePaymentRequest::new(
    "ORDER_1",
    Amount::from_cents(100),
    "通联测试",
    PaymentScene::Native,
  )
  .with_notify_url("https://merchant.example.com/notify");
  let resp = client.create_payment(&request).await.unwrap();
  assert_eq!(resp.out_trade_no, "ORDER_1");
  match resp.payload {
    PaymentPayload::QrCode { code_url } => assert_eq!(code_url, "https://syb.allinpay.com/qr/abc"),
    other => panic!("unexpected payload: {other:?}"),
  }
  {
    let captured_guard = captured.lock().unwrap();
    let sent = &captured_guard[0];
    assert_eq!(sent.get("cusid").map(String::as_str), Some(CUS_ID));
    assert_eq!(sent.get("appid").map(String::as_str), Some(APP_ID));
    assert_eq!(sent.get("signtype").map(String::as_str), Some("RSA"));
    assert_eq!(sent.get("version").map(String::as_str), Some("11"));
    assert_eq!(sent.get("reqsn").map(String::as_str), Some("ORDER_1"));
    assert_eq!(sent.get("trxamt").map(String::as_str), Some("100"));
    assert_eq!(sent.get("paytype").map(String::as_str), Some("W11"));
  }

  // query
  response.lock().unwrap().insert("acct".into(), "user_1".into());
  let query = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_1"))
    .await
    .unwrap();
  assert_eq!(query.state, TradeState::Paid);
  assert_eq!(query.trade_no.as_deref(), Some("TRX_1"));
}

#[tokio::test]
async fn refund_maps_state() {
  let (state, _captured, _response) = setup(&[
    ("retcode", "SUCCESS"),
    ("retmsg", "ok"),
    ("trxid", "RF_1"),
    ("reqsn", "REFUND_1"),
    ("trxstatus", "0000"),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let refund = client
    .refund(&RefundRequest::new("ORDER_1", "REFUND_1", Amount::from_cents(50)))
    .await
    .unwrap();
  assert_eq!(refund.state, RefundState::Success);
  assert_eq!(refund.refund_id.as_deref(), Some("RF_1"));
}

#[tokio::test]
async fn notify_verification() {
  let client = client_for("http://127.0.0.1:1");
  let mut fields = BTreeMap::new();
  fields.insert("trxstatus".to_string(), "0000".to_string());
  fields.insert("reqsn".to_string(), "ORDER_2".to_string());
  fields.insert("trxid".to_string(), "TRX_2".to_string());
  fields.insert("trxamt".to_string(), "100".to_string());
  let canonical = rspay_allinpay::canonicalize(&fields);
  let signer = RsaSigner::from_pem(ALLINPAY_PRIVATE).unwrap();
  let sign = signer.sign(HashAlgorithm::Sha1, canonical.as_bytes()).unwrap();
  fields.insert("sign".to_string(), sign);
  let mut serializer = form_urlencoded::Serializer::new(String::new());
  for (k, v) in &fields {
    serializer.append_pair(k, v);
  }
  let body = serializer.finish();
  let request = NotifyRequest::new(std::collections::HashMap::default(), body.into_bytes());
  let event = client.verify_notify(&request).unwrap();
  assert_eq!(event.channel, "allinpay");
  assert_eq!(event.out_trade_no, "ORDER_2");
  assert_eq!(event.state, TradeState::Paid);
  assert_eq!(event.total_amount, Some(Amount::from_cents(100)));
}

#[tokio::test]
async fn parse_notify_data_returns_typed_fields() {
  let client = client_for("http://127.0.0.1:1");
  let mut fields = BTreeMap::new();
  fields.insert("trxstatus".to_string(), "0000".to_string());
  fields.insert("reqsn".to_string(), "ORDER_TYPED".to_string());
  fields.insert("trxid".to_string(), "TRX_TYPED".to_string());
  fields.insert("chnltrxid".to_string(), "CHNL_TYPED".to_string());
  fields.insert("trxamt".to_string(), "250".to_string());
  fields.insert("trxcode".to_string(), "VSP001".to_string());
  fields.insert("fintime".to_string(), "20240101120000".to_string());
  fields.insert("acct".to_string(), "openid_1".to_string());
  fields.insert("trxreserve".to_string(), "reserved".to_string());
  fields.insert("custom_ext".to_string(), "ext".to_string());
  let canonical = rspay_allinpay::canonicalize(&fields);
  let signer = RsaSigner::from_pem(ALLINPAY_PRIVATE).unwrap();
  let sign = signer.sign(HashAlgorithm::Sha1, canonical.as_bytes()).unwrap();
  fields.insert("sign".to_string(), sign);
  let mut serializer = form_urlencoded::Serializer::new(String::new());
  for (k, v) in &fields {
    serializer.append_pair(k, v);
  }
  let body = serializer.finish();

  let notify = client.parse_notify_data(body.as_bytes()).unwrap();
  assert_eq!(notify.reqsn, "ORDER_TYPED");
  assert_eq!(notify.trxid, "TRX_TYPED");
  assert_eq!(notify.chnltrxid, "CHNL_TYPED");
  assert_eq!(notify.trxstatus, "0000");
  assert_eq!(notify.trxamt, "250");
  assert_eq!(notify.trxcode, "VSP001");
  assert_eq!(notify.fintime, "20240101120000");
  assert_eq!(notify.acct, "openid_1");
  assert_eq!(notify.trxreserve, "reserved");
  assert_eq!(notify.fields.get("custom_ext").map(String::as_str), Some("ext"));

  // Tampered amount fails signature verification.
  let tampered = body.replace("trxamt=250", "trxamt=1");
  assert!(client.parse_notify_data(tampered.as_bytes()).is_err());
}
