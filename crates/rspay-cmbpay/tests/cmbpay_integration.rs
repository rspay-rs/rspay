//! Integration tests for `rspay-cmbpay`.

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::any;
use rspay_cmbpay::crypto::{
  build_sign_string, load_private_key_hex, load_public_key_base64, sign_base64, verify_base64,
};
use rspay_cmbpay::{CmbpayClient, CmbpayConfig, OrderQueryReq, QrCodeApplyReq};
use rspay_core::{Amount, NotifyRequest, PaymentChannel, PaymentScene, TradeState};

const MERCHANT_PRIVATE_HEX: &str = include_str!("fixtures/sm2_private.hex");
const MERCHANT_PUBLIC_B64: &str = include_str!("fixtures/sm2_public.b64");
const CMB_PRIVATE_HEX: &str = include_str!("fixtures/cmb_private.hex");
const CMB_PUBLIC_B64: &str = include_str!("fixtures/cmb_public.b64");

const APP_ID: &str = "cmb_app";
const APP_SECRET: &str = "cmb_secret";
const MER_ID: &str = "MER_001";

#[derive(Clone)]
struct MockState {
  captured: Arc<Mutex<Vec<CapturedRequest>>>,
  response_body: Arc<Mutex<String>>,
  cmb_signer: sm2::dsa::SigningKey,
}

#[derive(Debug, Clone)]
struct CapturedRequest {
  path: String,
  appid: String,
  body: String,
}

async fn mock_api(
  State(state): State<MockState>,
  uri: axum::http::Uri,
  headers: HeaderMap,
  body: Bytes,
) -> Response {
  let text = String::from_utf8_lossy(&body).into_owned();
  let envelope: serde_json::Value = serde_json::from_str(&text).unwrap();
  // Verify header apisign.
  let body_sign = envelope["sign"].as_str().unwrap_or_default();
  let timestamp = headers
    .get("timestamp")
    .and_then(|v| v.to_str().ok())
    .unwrap_or_default();
  let appid = headers
    .get("appid")
    .and_then(|v| v.to_str().ok())
    .unwrap_or_default();
  let expected_header = rspay_cmbpay::header_sign(APP_ID, APP_SECRET, body_sign, timestamp);
  let apisign = headers
    .get("apisign")
    .and_then(|v| v.to_str().ok())
    .unwrap_or_default()
    .to_string();
  assert_eq!(apisign, expected_header, "CMB header apisign mismatch");
  // Verify body sign with merchant public key.
  let mut params = std::collections::BTreeMap::new();
  for (k, v) in envelope.as_object().unwrap() {
    if k == "sign" {
      continue;
    }
    let value = match v {
      serde_json::Value::String(s) => s.clone(),
      other => other.to_string(),
    };
    params.insert(k.clone(), value);
  }
  let merchant_verifier = load_public_key_base64(MERCHANT_PUBLIC_B64).unwrap();
  verify_base64(&merchant_verifier, &build_sign_string(&params), body_sign).unwrap();

  let _ = &apisign;
  state.captured.lock().unwrap().push(CapturedRequest {
    path: uri.path().to_string(),
    appid: appid.to_string(),
    body: text,
  });

  let mut response: serde_json::Value = serde_json::from_str(&state.response_body.lock().unwrap()).unwrap();
  // Sign the response with the CMB private key.
  let mut sign_params = std::collections::BTreeMap::new();
  if let Some(object) = response.as_object() {
    for (k, v) in object {
      if k == "sign" {
        continue;
      }
      let value = match v {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
      };
      sign_params.insert(k.clone(), value);
    }
  }
  let response_sign = sign_base64(&state.cmb_signer, &build_sign_string(&sign_params)).unwrap();
  response["sign"] = serde_json::json!(response_sign);
  Response::builder()
    .status(StatusCode::OK)
    .header("content-type", "application/json")
    .body(axum::body::Body::from(response.to_string()))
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

fn client_for(base_url: &str) -> CmbpayClient {
  let config = CmbpayConfig::new(APP_ID, APP_SECRET, MER_ID, MERCHANT_PRIVATE_HEX, CMB_PUBLIC_B64)
    .unwrap()
    .host(base_url);
  CmbpayClient::new(config).unwrap()
}

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;
type ResponseBody = Arc<Mutex<String>>;

fn mock_state(response: &serde_json::Value) -> (MockState, Captured, ResponseBody) {
  let captured = Arc::new(Mutex::new(Vec::new()));
  let response_body = Arc::new(Mutex::new(response.to_string()));
  let state = MockState {
    captured: captured.clone(),
    response_body: response_body.clone(),
    cmb_signer: load_private_key_hex(CMB_PRIVATE_HEX).unwrap(),
  };
  (state, captured, response_body)
}

#[tokio::test]
async fn qrcode_apply_and_order_query() {
  let (state, captured, response) = mock_state(&serde_json::json!({
    "returnCode": "SUCCESS",
    "respCode": "SUCCESS",
    "biz_content": {
      "merId": MER_ID,
      "orderId": "ORDER_1",
      "qrCode": "https://qr.cmbchina.com/abc",
      "cmbOrderId": "CMB_1",
      "txnTime": "20240101120000"
    }
  }));
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let resp = client
    .qr_code_apply(&QrCodeApplyReq {
      mer_id: MER_ID.into(),
      order_id: "ORDER_1".into(),
      user_id: "0001".into(),
      notify_url: "https://merchant.example.com/cmb/notify".into(),
      txn_amt: "100".into(),
      body: Some("招行测试".into()),
      ..QrCodeApplyReq::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.biz_content.qr_code, "https://qr.cmbchina.com/abc");
  assert_eq!(resp.biz_content.cmb_order_id, "CMB_1");

  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[0].path, "/polypay/v1.0/mchorders/qrcodeapply");
    assert_eq!(captured[0].appid, APP_ID);
    let envelope: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
    assert_eq!(envelope["version"], "0.0.1");
    assert_eq!(envelope["encoding"], "UTF-8");
    assert_eq!(envelope["signMethod"], "02");
    let biz: serde_json::Value = serde_json::from_str(envelope["biz_content"].as_str().unwrap()).unwrap();
    assert_eq!(biz["orderId"], "ORDER_1");
    assert_eq!(biz["txnAmt"], "100");
  }

  // Order query through the unified channel.
  *response.lock().unwrap() = serde_json::json!({
    "returnCode": "SUCCESS",
    "respCode": "SUCCESS",
    "biz_content": {
      "merId": MER_ID,
      "orderId": "ORDER_1",
      "cmbOrderId": "CMB_1",
      "txnAmt": "100",
      "tradeState": "S",
      "openId": "openid_1",
      "endDate": "20240101",
      "endTime": "120500"
    }
  })
  .to_string();
  let query = client
    .query_payment(&rspay_core::QueryPaymentRequest::by_out_trade_no("ORDER_1"))
    .await
    .unwrap();
  assert_eq!(query.state, TradeState::Paid);
  assert_eq!(query.trade_no.as_deref(), Some("CMB_1"));
  assert_eq!(query.total_amount, Some(Amount::from_cents(100)));
  assert_eq!(query.payer.as_deref(), Some("openid_1"));
}

#[tokio::test]
async fn unified_create_payment_qrcode_and_refund() {
  let (state, captured, response) = mock_state(&serde_json::json!({
    "returnCode": "SUCCESS",
    "respCode": "SUCCESS",
    "biz_content": {
      "merId": MER_ID,
      "orderId": "ORDER_2",
      "qrCode": "https://qr.cmbchina.com/xyz",
      "cmbOrderId": "CMB_2"
    }
  }));
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let request = rspay_core::CreatePaymentRequest::new(
    "ORDER_2",
    Amount::from_cents(250),
    "招行下单",
    PaymentScene::Native,
  )
  .with_notify_url("https://merchant.example.com/cmb/notify");
  let resp = client.create_payment(&request).await.unwrap();
  match resp.payload {
    rspay_core::PaymentPayload::QrCode { code_url } => assert_eq!(code_url, "https://qr.cmbchina.com/xyz"),
    other => panic!("unexpected payload: {other:?}"),
  }

  *response.lock().unwrap() = serde_json::json!({
    "returnCode": "SUCCESS",
    "respCode": "SUCCESS",
    "biz_content": {
      "merId": MER_ID,
      "orderId": "REFUND_1",
      "cmbOrderId": "CMB_RF_1",
      "refundAmt": "100",
      "refundState": "S"
    }
  })
  .to_string();
  let refund = client
    .refund(&rspay_core::RefundRequest::new(
      "ORDER_2",
      "REFUND_1",
      Amount::from_cents(100),
    ))
    .await
    .unwrap();
  assert_eq!(refund.refund_id.as_deref(), Some("CMB_RF_1"));
  assert_eq!(refund.state, rspay_core::RefundState::Success);

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/polypay/v1.0/mchorders/qrcodeapply");
  assert_eq!(captured[1].path, "/polypay/v1.0/mchorders/refund");
}

#[tokio::test]
async fn api_error_maps_to_channel_error() {
  let (state, _captured, _response) = mock_state(&serde_json::json!({
    "returnCode": "SUCCESS",
    "respCode": "FAIL",
    "errCode": "ERR_ORDER_NOT_EXIST",
    "respMsg": "订单不存在"
  }));
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let err = client
    .order_query(&OrderQueryReq {
      mer_id: MER_ID.into(),
      order_id: Some("MISSING".into()),
      cmb_order_id: None,
      user_id: "0001".into(),
    })
    .await
    .unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "ERR_ORDER_NOT_EXIST");
  assert_eq!(channel.message, "订单不存在");
}

#[tokio::test]
async fn notify_verification_and_ack() {
  let client = client_for("http://127.0.0.1:1");
  let mut fields = std::collections::BTreeMap::new();
  fields.insert("merId".to_string(), MER_ID.to_string());
  fields.insert("orderId".to_string(), "ORDER_3".to_string());
  fields.insert("cmbOrderId".to_string(), "CMB_3".to_string());
  fields.insert("txnAmt".to_string(), "100".to_string());
  fields.insert("tradeState".to_string(), "S".to_string());
  fields.insert("currencyCode".to_string(), "156".to_string());
  let cmb_signer = load_private_key_hex(CMB_PRIVATE_HEX).unwrap();
  let sign = sign_base64(&cmb_signer, &build_sign_string(&fields)).unwrap();
  fields.insert("sign".to_string(), sign);
  let mut serializer = form_urlencoded::Serializer::new(String::new());
  for (k, v) in &fields {
    serializer.append_pair(k, v);
  }
  let body = serializer.finish();
  let request = NotifyRequest::new(std::collections::HashMap::default(), body.into_bytes());
  let event = client.verify_notify(&request).unwrap();
  assert_eq!(event.channel, "cmbpay");
  assert_eq!(event.out_trade_no, "ORDER_3");
  assert_eq!(event.state, TradeState::Paid);
  assert_eq!(event.total_amount, Some(Amount::from_cents(100)));

  let ack = client.notify_success_body().unwrap();
  let ack_value: serde_json::Value = serde_json::from_slice(&ack).unwrap();
  assert_eq!(ack_value["returnCode"], "SUCCESS");
  assert_eq!(ack_value["respCode"], "SUCCESS");
  assert!(ack_value["sign"].as_str().unwrap().len() > 20);
}
