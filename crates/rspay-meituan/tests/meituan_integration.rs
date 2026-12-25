//! End-to-end tests for `rspay-meituan` against a local mock JSON gateway.
//!
//! The mock gateway verifies the SHA-256 request signature, captures the
//! request path and fields, and returns a signed JSON response.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::{
  Amount, CreatePaymentRequest, Error, NotifyRequest, PaymentChannel, PaymentPayload, PaymentScene,
  QueryPaymentRequest, RefundRequest, RefundState, TradeState,
};
use rspay_meituan::{MeituanClient, MeituanConfig, sign};

const APP_ID: &str = "mt_app";
const APP_SECRET: &str = "mt_secret";
const MERCHANT_ID: &str = "mt_mch";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  path: String,
  fields: BTreeMap<String, String>,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  response: Arc<Mutex<String>>,
  response_status: u16,
  /// Sign response fields with `app_secret` when true.
  sign_response: bool,
}

fn value_to_map(value: &serde_json::Value) -> BTreeMap<String, String> {
  let mut map = BTreeMap::new();
  if let Some(object) = value.as_object() {
    for (key, item) in object {
      if let Some(text) = item.as_str() {
        map.insert(key.clone(), text.to_string());
      } else if item.is_number() || item.is_boolean() {
        map.insert(key.clone(), item.to_string());
      }
    }
  }
  map
}

async fn mock_gateway(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let uri = req.uri().clone();
  let body = req.bytes().await.unwrap();
  let text = String::from_utf8_lossy(&body).into_owned();
  let value: serde_json::Value = serde_json::from_str(&text).expect("request must be JSON");
  let fields = value_to_map(&value);
  if state.sign_response {
    let sign_value = fields.get("sign").cloned().unwrap_or_default();
    // `wxSubAppId` is sent but excluded from signing (reference behavior).
    let mut verify_fields = fields.clone();
    verify_fields.remove("wxSubAppId");
    if let Err(e) = sign::verify(&verify_fields, APP_SECRET, &sign_value) {
      panic!("request signature must verify: {e}; fields={fields:?}");
    }
    assert_eq!(fields.get("appId").map(String::as_str), Some(APP_ID));
    assert_eq!(fields.get("merchantId").map(String::as_str), Some(MERCHANT_ID));
  }
  state.captured.lock().unwrap().push(CapturedRequest {
    path: uri.path().to_string(),
    fields,
  });

  let response_text = state.response.lock().unwrap().clone();
  let mut response_value: serde_json::Value =
    serde_json::from_str(&response_text).expect("mock response must be JSON");
  if state.sign_response
    && let Some(object) = response_value.as_object_mut()
  {
    let mut map = BTreeMap::new();
    for (key, item) in object.iter() {
      if let Some(text) = item.as_str() {
        map.insert(key.clone(), text.to_string());
      } else if item.is_number() || item.is_boolean() {
        map.insert(key.clone(), item.to_string());
      }
    }
    let signature = sign::sign(&map, APP_SECRET);
    object.insert("sign".to_string(), serde_json::Value::String(signature));
  }
  Response::builder()
    .status(StatusCode::from_u16(state.response_status).unwrap())
    .header_str("content-type", "application/json")
    .body(desirable::Body::from(response_value.to_string()))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_gateway);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
}

fn mock_state(response: &str) -> (MockState, Captured, Arc<Mutex<String>>) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let response = Arc::new(Mutex::new(response.to_string()));
  let state = MockState {
    captured: captured.clone(),
    response: response.clone(),
    response_status: 200,
    sign_response: true,
  };
  (state, captured, response)
}

fn client_for(base_url: &str) -> MeituanClient {
  let config = MeituanConfig::new(APP_ID, APP_SECRET, MERCHANT_ID)
    .unwrap()
    .base_url(base_url)
    .notify_url("https://merchant.example.com/meituan/notify");
  MeituanClient::new(config).unwrap()
}

#[tokio::test]
async fn native_precreate_returns_qr_code() {
  let (state, captured, _) = mock_state(
    r#"{"status":"SUCCESS","outTradeNo":"ORDER_1","tradeNo":"MT_TRADE_1","orderStatus":"ORDER_PAYING","qrCode":"https://openpay.meituan.com/qr/abc"}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let request = CreatePaymentRequest::new(
    "ORDER_1",
    Amount::from_cents(100),
    "美团测试",
    PaymentScene::Native,
  )
  .with_notify_url("https://merchant.example.com/meituan/notify");
  let resp = client.create_payment(&request).await.unwrap();
  assert_eq!(resp.out_trade_no, "ORDER_1");
  match resp.payload {
    PaymentPayload::QrCode { code_url } => {
      assert_eq!(code_url, "https://openpay.meituan.com/qr/abc");
    }
    other => panic!("unexpected payload: {other:?}"),
  }
  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/api/precreate");
  let sent = &captured[0].fields;
  assert_eq!(sent.get("outTradeNo").map(String::as_str), Some("ORDER_1"));
  assert_eq!(sent.get("totalFee").map(String::as_str), Some("100"));
  assert_eq!(sent.get("tradeType").map(String::as_str), Some("NATIVE"));
  assert_eq!(sent.get("channel").map(String::as_str), Some("wx_scan_pay"));
  assert_eq!(sent.get("subject").map(String::as_str), Some("美团测试"));
  assert_eq!(sent.get("expireMinutes").map(String::as_str), Some("5"));
  assert_eq!(sent.get("random").map(String::as_str).map(str::len), Some(32));
  assert_eq!(sent.get("sign").map(String::as_str).map(str::len), Some(64));
}

#[tokio::test]
async fn jsapi_precreate_returns_sdk_params_and_cashier_url() {
  let (state, captured, _) = mock_state(
    r#"{"status":"SUCCESS","outTradeNo":"ORDER_2","tradeNo":"MT_TRADE_2","orderStatus":"ORDER_PAYING","prepayId":"wx_prepay_2","appId":"wx_app_2","timeStamp":"1700000000","nonceStr":"nonce2","signType":"RSA","paySign":"pay_sign_2"}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let request = CreatePaymentRequest::new(
    "ORDER_2",
    Amount::from_cents(250),
    "JSAPI 商品",
    PaymentScene::Jsapi {
      openid: "openid_1".into(),
    },
  )
  .with_return_url("https://merchant.example.com/return");
  let resp = client.create_payment(&request).await.unwrap();
  match resp.payload {
    PaymentPayload::SdkParams { params } => {
      assert_eq!(params["prepay_id"], "wx_prepay_2");
      assert_eq!(params["paySign"], "pay_sign_2");
      assert_eq!(params["timeStamp"], "1700000000");
      assert_eq!(params["nonceStr"], "nonce2");
      assert_eq!(params["signType"], "RSA");
      assert_eq!(params["appId"], "wx_app_2");
      let url = params["payUrl"].as_str().unwrap();
      assert!(url.starts_with("https://openpay.meituan.com/pay/?bizId=mt_app&appId=wx_app_2"));
      assert!(url.contains("prepay_id=wx_prepay_2"));
      assert!(url.contains("redirect_uri=https%3A%2F%2Fmerchant.example.com%2Freturn"));
    }
    other => panic!("unexpected payload: {other:?}"),
  }
  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].fields.get("tradeType").map(String::as_str),
    Some("JSAPI")
  );
  assert_eq!(
    captured[0].fields.get("openId").map(String::as_str),
    Some("openid_1")
  );
}

#[tokio::test]
async fn app_and_h5_payments() {
  let (state, captured, response) = mock_state(
    r#"{"status":"SUCCESS","outTradeNo":"ORDER_3","tradeNo":"MT_TRADE_3","prepayId":"wx_prepay_3","appId":"wx_app_3","timeStamp":"1700000001","nonceStr":"nonce3","signType":"RSA","paySign":"pay_sign_3"}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let app = client
    .create_payment(&CreatePaymentRequest::new(
      "ORDER_3",
      Amount::from_cents(100),
      "App 商品",
      PaymentScene::App,
    ))
    .await
    .unwrap();
  match app.payload {
    PaymentPayload::SdkParams { params } => {
      assert_eq!(params["prepay_id"], "wx_prepay_3");
      assert_eq!(params["tradeNo"], "MT_TRADE_3");
    }
    other => panic!("unexpected payload: {other:?}"),
  }
  assert_eq!(
    captured.lock().unwrap()[0]
      .fields
      .get("tradeType")
      .map(String::as_str),
    Some("APP")
  );

  *response.lock().unwrap() = r#"{"status":"SUCCESS","outTradeNo":"ORDER_4","tradeNo":"MT_TRADE_4","payUrl":"https://openpay.meituan.com/h5/pay?x=1"}"#.to_string();
  let h5 = client
    .create_payment(&CreatePaymentRequest::new(
      "ORDER_4",
      Amount::from_cents(100),
      "H5 商品",
      PaymentScene::H5,
    ))
    .await
    .unwrap();
  match h5.payload {
    PaymentPayload::RedirectUrl { url } => {
      assert_eq!(url, "https://openpay.meituan.com/h5/pay?x=1");
    }
    other => panic!("unexpected payload: {other:?}"),
  }
  assert_eq!(
    captured.lock().unwrap()[1]
      .fields
      .get("tradeType")
      .map(String::as_str),
    Some("WAP")
  );
}

#[tokio::test]
async fn micropay_query_and_refund() {
  let (state, captured, response) = mock_state(
    r#"{"status":"SUCCESS","outTradeNo":"ORDER_5","tradeNo":"MT_TRADE_5","orderStatus":"ORDER_SUCCESS","totalFee":"100"}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let mut fields = BTreeMap::new();
  fields.insert("channel".to_string(), "wx_barcode_pay".to_string());
  fields.insert("outTradeNo".to_string(), "ORDER_5".to_string());
  fields.insert("authCode".to_string(), "134567890123456789".to_string());
  fields.insert("totalFee".to_string(), "100".to_string());
  fields.insert("subject".to_string(), "扫码".to_string());
  fields.insert("body".to_string(), "扫码".to_string());
  fields.insert("expireMinutes".to_string(), "3".to_string());
  fields.insert("wxSubAppId".to_string(), "wx_sub_app".to_string());
  let resp = client.micropay(fields).await.unwrap();
  assert_eq!(resp.trade_no, "MT_TRADE_5");
  assert_eq!(resp.order_status, "ORDER_SUCCESS");
  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[0].path, "/api/pay/micropay");
    // wxSubAppId is sent but excluded from signing.
    assert_eq!(
      captured[0].fields.get("wxSubAppId").map(String::as_str),
      Some("wx_sub_app")
    );
  }

  *response.lock().unwrap() = r#"{"status":"SUCCESS","outTradeNo":"ORDER_5","tradeNo":"MT_TRADE_5","orderStatus":"ORDER_SUCCESS","totalFee":"100","channel":"wx_barcode_pay","userId":"u_1","payTime":"20240101120000"}"#.to_string();
  let query = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_5"))
    .await
    .unwrap();
  assert_eq!(query.out_trade_no, "ORDER_5");
  assert_eq!(query.trade_no.as_deref(), Some("MT_TRADE_5"));
  assert_eq!(query.state, TradeState::Paid);
  assert_eq!(query.total_amount, Some(Amount::from_cents(100)));
  assert_eq!(query.payer.as_deref(), Some("u_1"));
  assert_eq!(query.paid_at.as_deref(), Some("20240101120000"));

  *response.lock().unwrap() =
    r#"{"status":"SUCCESS","outTradeNo":"ORDER_5","refundNo":"REFUND_1","orderStatus":"ORDER_SUCCESS","refundFee":"50"}"#
      .to_string();
  let refund = client
    .refund(&RefundRequest::new("ORDER_5", "REFUND_1", Amount::from_cents(50)))
    .await
    .unwrap();
  assert_eq!(refund.out_refund_no, "REFUND_1");
  assert_eq!(refund.state, RefundState::Success);
  assert_eq!(refund.refund_amount, Amount::from_cents(50));
  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[2].path, "/api/refund");
    assert_eq!(
      captured[2].fields.get("refundFee").map(String::as_str),
      Some("50")
    );
    assert_eq!(
      captured[2].fields.get("refundNo").map(String::as_str),
      Some("REFUND_1")
    );
  }
}

#[tokio::test]
async fn query_refund_close_and_cancel() {
  let (state, captured, response) = mock_state(
    r#"{"status":"SUCCESS","outTradeNo":"ORDER_6","refundNo":"REFUND_6","orderStatus":"ORDER_SUCCESS","refundFee":"30"}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let query = client
    .query_refund(&rspay_core::QueryRefundRequest {
      out_trade_no: "ORDER_6".into(),
      out_refund_no: "REFUND_6".into(),
    })
    .await
    .unwrap();
  assert_eq!(query.state, RefundState::Success);
  assert_eq!(query.refund_amount, Some(Amount::from_cents(30)));
  assert_eq!(captured.lock().unwrap()[0].path, "/api/refund/query");

  *response.lock().unwrap() =
    r#"{"status":"SUCCESS","outTradeNo":"ORDER_6","orderStatus":"ORDER_CLOSE"}"#.to_string();
  client
    .close_payment(&rspay_core::ClosePaymentRequest {
      out_trade_no: "ORDER_6".into(),
    })
    .await
    .unwrap();
  assert_eq!(captured.lock().unwrap()[1].path, "/api/close");
  assert_eq!(
    captured.lock().unwrap()[1]
      .fields
      .get("outTradeNo")
      .map(String::as_str),
    Some("ORDER_6")
  );

  let mut fields = BTreeMap::new();
  fields.insert("outTradeNo".to_string(), "ORDER_6".to_string());
  client.cancel_order(fields).await.unwrap();
  assert_eq!(captured.lock().unwrap()[2].path, "/api/cancel");
}

#[tokio::test]
async fn business_error_is_mapped_to_channel_error() {
  let (state, _captured, _) = mock_state(
    r#"{"status":"FAIL","errCode":"TRADE_PAY_ERROR","errMsg":"支付失败","subCode":"SUB_1","subMsg":"子错误"}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let err = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_X"))
    .await
    .unwrap_err();
  match err {
    Error::Channel(channel) => {
      assert_eq!(channel.code, "TRADE_PAY_ERROR");
      assert_eq!(channel.message, "支付失败");
    }
    other => panic!("expected channel error, got {other:?}"),
  }
}

#[tokio::test]
async fn tampered_response_signature_fails() {
  let (state, _captured, response) = mock_state(
    r#"{"status":"SUCCESS","outTradeNo":"ORDER_7","tradeNo":"MT_TRADE_7","orderStatus":"ORDER_SUCCESS"}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  // Unsigned response: no sign field means no verification; test explicit
  // wrong signature by disabling mock signing and injecting a bad sign.
  *response.lock().unwrap() =
    r#"{"status":"SUCCESS","outTradeNo":"ORDER_7","tradeNo":"MT_TRADE_7","orderStatus":"ORDER_SUCCESS"}"#
      .to_string();
  let resp = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_7"))
    .await
    .unwrap();
  assert_eq!(resp.state, TradeState::Paid);

  // With a wrong sign present the call must be rejected.
  let (state2, _cap2, response2) = mock_state("");
  {
    let mut guard = response2.lock().unwrap();
    *guard = r#"{"status":"SUCCESS","outTradeNo":"ORDER_7","sign":"deadbeef"}"#.to_string();
  }
  let mut state2 = state2;
  state2.sign_response = false;
  let base2 = spawn_mock(state2).await;
  let client2 = client_for(&base2);
  let err = client2
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_7"))
    .await
    .unwrap_err();
  assert!(matches!(err, Error::Signature(_)), "got {err:?}");
}

#[tokio::test]
async fn notify_form_and_json_verification() {
  let (state, _captured, _) = mock_state(r#"{"status":"SUCCESS"}"#);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  // Form-urlencoded notification with sign.
  let mut fields = BTreeMap::new();
  fields.insert("outTradeNo".to_string(), "ORDER_NOTIFY".to_string());
  fields.insert("transactionId".to_string(), "MT_NOTIFY_1".to_string());
  fields.insert("totalFee".to_string(), "199".to_string());
  fields.insert("orderStatus".to_string(), "ORDER_SUCCESS".to_string());
  fields.insert("channel".to_string(), "wx_scan_pay".to_string());
  fields.insert("notifyTime".to_string(), "20240101120000".to_string());
  let signature = sign::sign(&fields, APP_SECRET);
  let mut signed = fields.clone();
  signed.insert("sign".to_string(), signature);
  let body = signed
    .iter()
    .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v)))
    .collect::<Vec<_>>()
    .join("&");
  let request = NotifyRequest::new(std::collections::HashMap::default(), body.clone().into_bytes());
  let event = client.verify_notify(&request).unwrap();
  assert_eq!(event.channel, "meituan");
  assert_eq!(event.out_trade_no, "ORDER_NOTIFY");
  assert_eq!(event.trade_no.as_deref(), Some("MT_NOTIFY_1"));
  assert_eq!(event.state, TradeState::Paid);
  assert_eq!(event.total_amount, Some(Amount::from_cents(199)));

  let ack = client.notify_ack();
  assert_eq!(ack.status, 200);
  assert_eq!(ack.body, br#"{"status":"SUCCESS"}"#);
  assert_eq!(client.notify_failure_ack("bad").body, br#"{"status":"FAIL"}"#);

  // JSON notification with sign.
  let mut json_fields = BTreeMap::new();
  json_fields.insert("outTradeNo".to_string(), "ORDER_NOTIFY_2".to_string());
  json_fields.insert("transactionId".to_string(), "MT_NOTIFY_2".to_string());
  json_fields.insert("totalFee".to_string(), "1".to_string());
  json_fields.insert("orderStatus".to_string(), "ORDER_SUCCESS".to_string());
  let signature = sign::sign(&json_fields, APP_SECRET);
  json_fields.insert("sign".to_string(), signature);
  let json_body = serde_json::to_vec(&json_fields).unwrap();
  let request = NotifyRequest::new(std::collections::HashMap::default(), json_body);
  let event = client.verify_notify(&request).unwrap();
  assert_eq!(event.out_trade_no, "ORDER_NOTIFY_2");

  // Tampered notification fails.
  let tampered = body.replace("totalFee=199", "totalFee=1");
  let request = NotifyRequest::new(std::collections::HashMap::default(), tampered.into_bytes());
  let err = client.verify_notify(&request).unwrap_err();
  assert!(matches!(err, Error::Signature(_)), "got {err:?}");

  // Unsigned notification is rejected.
  let unsigned = fields
    .iter()
    .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v)))
    .collect::<Vec<_>>()
    .join("&");
  let request = NotifyRequest::new(std::collections::HashMap::default(), unsigned.into_bytes());
  let err = client.verify_notify(&request).unwrap_err();
  assert!(matches!(err, Error::Signature(_)), "got {err:?}");
}

#[tokio::test]
async fn request_model_validation() {
  let config = MeituanConfig::new(APP_ID, APP_SECRET, MERCHANT_ID).unwrap();
  let client = MeituanClient::new(config).unwrap();
  let err = client
    .create_payment(&CreatePaymentRequest::new(
      "",
      Amount::from_cents(1),
      "x",
      PaymentScene::Native,
    ))
    .await
    .unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)));
  let err = client
    .create_payment(&CreatePaymentRequest::new(
      "ORDER_1",
      Amount::from_cents(0),
      "x",
      PaymentScene::Native,
    ))
    .await
    .unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)));
  let err = client
    .refund(&RefundRequest::new("ORDER_1", "REFUND_1", Amount::from_cents(0)))
    .await
    .unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)));
}

fn urlencode(input: &str) -> String {
  form_urlencoded::byte_serialize(input.as_bytes()).collect()
}
