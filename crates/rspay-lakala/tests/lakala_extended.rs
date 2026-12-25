//! Integration tests for extended Lakala APIs: jump pages, native JSAPI,
//! retail / web gateway / SDK orders and customs reports.

use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::{BillChannel, BillRequest, BillType, Error};
use rspay_lakala::sign;
use rspay_lakala::{LakalaClient, LakalaConfig};

const PARTNER: &str = "PARTNER123";
const CREDENTIAL: &str = "cred123";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  method: String,
  path: String,
  query: std::collections::BTreeMap<String, String>,
  body: String,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  response_body: Arc<Mutex<String>>,
}

async fn mock_api(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let method = req.method().clone();
  let uri = req.uri().clone();
  let body = req.bytes().await.unwrap();
  let query: std::collections::BTreeMap<String, String> = uri
    .query()
    .unwrap_or_default()
    .split('&')
    .filter_map(|pair| pair.split_once('='))
    .map(|(k, v)| (decode(k), decode(v)))
    .collect();
  let expected = sign::sign(
    PARTNER,
    query.get("time").map(String::as_str).unwrap_or_default(),
    query.get("nonce_str").map(String::as_str).unwrap_or_default(),
    CREDENTIAL,
  );
  assert_eq!(query.get("sign").map(String::as_str), Some(expected.as_str()));
  state.captured.lock().unwrap().push(CapturedRequest {
    method: method.as_str().to_string(),
    path: uri.path().to_string(),
    query,
    body: String::from_utf8_lossy(&body).into_owned(),
  });
  let response = state.response_body.lock().unwrap().clone();
  Response::builder()
    .status(StatusCode::OK)
    .header_str("content-type", "application/json")
    .body(desirable::Body::from(response))
    .unwrap()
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
  let mut app = Router::new().with_state(state);
  app.fallback(mock_api);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
}

fn setup(response_body: &str) -> (MockState, Captured, Arc<Mutex<String>>) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let response = Arc::new(Mutex::new(response_body.to_string()));
  let state = MockState {
    captured: captured.clone(),
    response_body: response.clone(),
  };
  (state, captured, response)
}

fn client_for(base_url: &str) -> LakalaClient {
  let config = LakalaConfig::new(PARTNER, CREDENTIAL).unwrap().base_url(base_url);
  LakalaClient::new(config).unwrap()
}

#[tokio::test]
async fn jump_pages_build_expected_paths_and_queries() {
  let (state, captured, _response) = setup(r#"{"return_code":"SUCCESS","result_code":"SUCCESS"}"#);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  client
    .qrcode_pay("ORDER_1", "https://merchant.example.com/ok")
    .await
    .unwrap();
  client
    .h5_pay("ORDER_2", "https://merchant.example.com/ok")
    .await
    .unwrap();
  client
    .h5_alipay_plus_pay("ORDER_3", "https://merchant.example.com/ok")
    .await
    .unwrap();
  client
    .jsapi_wechat_pay("ORDER_4", "https://merchant.example.com/ok", true)
    .await
    .unwrap();
  client
    .jsapi_alipay_pay("ORDER_5", "https://merchant.example.com/ok", false)
    .await
    .unwrap();
  client
    .jsapi_alipay_plus_pay("ORDER_6", "https://merchant.example.com/ok")
    .await
    .unwrap();

  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured.len(), 6);
    assert_eq!(captured[0].method, "GET");
    assert_eq!(
      captured[0].path,
      "/api/v1.0/gateway/partners/PARTNER123/orders/ORDER_1/pay"
    );
    assert_eq!(
      captured[0].query.get("redirect").map(String::as_str),
      Some("https://merchant.example.com/ok")
    );
    assert_eq!(
      captured[1].path,
      "/api/v1.0/h5_payment/partners/PARTNER123/orders/ORDER_2/pay"
    );
    assert_eq!(
      captured[2].path,
      "/api/v1.0/alipay_connect/partners/PARTNER123/orders/ORDER_3/web_pay"
    );
    assert_eq!(
      captured[3].path,
      "/api/v1.0/wechat_jsapi_gateway/partners/PARTNER123_order_ORDER_4"
    );
    assert_eq!(
      captured[3].query.get("directpay").map(String::as_str),
      Some("true")
    );
    assert_eq!(
      captured[4].path,
      "/api/v1.0/gateway/alipay/partners/PARTNER123/orders/ORDER_5/app_pay"
    );
    assert_eq!(
      captured[4].query.get("directpay").map(String::as_str),
      Some("false")
    );
    assert_eq!(
      captured[5].path,
      "/api/v1.0/alipay_connect/partners/PARTNER123/orders/ORDER_6/web_pay"
    );
  }

  // Validation errors.
  let err = client.qrcode_pay("", "https://example.com").await.unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)));
  let err = client.h5_pay("ORDER", "").await.unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)));
  let err = client
    .jsapi_wechat_pay("", "https://example.com", true)
    .await
    .unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)));
}

#[tokio::test]
async fn native_jsapi_retail_web_gateway_and_sdk_orders() {
  let (state, captured, response) = setup(r#"{"return_code":"SUCCESS","result_code":"SUCCESS"}"#);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  *response.lock().unwrap() = serde_json::json!({
    "return_code": "SUCCESS",
    "result_code": "SUCCESS",
    "order_id": "LK_NJ",
    "partner_order_id": "ORDER_NJ",
    "sdk_params": "{\"appId\":\"wx1\"}"
  })
  .to_string();
  let resp = client
    .create_native_jsapi_order(
      "ORDER_NJ",
      serde_json::json!({"description": "offline", "price": 100, "channel": "Wechat", "appid": "wx1"}),
    )
    .await
    .unwrap();
  assert_eq!(resp.order_id, "LK_NJ");
  let err = client
    .create_native_jsapi_order(
      "ORDER_NJ",
      serde_json::json!({"description": "offline", "price": 100, "channel": "Wechat"}),
    )
    .await
    .unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)));
  let err = client
    .create_native_jsapi_order(
      "ORDER_NJ",
      serde_json::json!({"description": "offline", "price": 100, "channel": "Alipay"}),
    )
    .await
    .unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)));

  *response.lock().unwrap() = serde_json::json!({
    "return_code": "SUCCESS",
    "result_code": "SUCCESS",
    "order_id": "LK_RT",
    "partner_order_id": "ORDER_RT",
    "total_fee": 200,
    "real_fee": 200,
    "pay_time": "2026-07-10 12:00:00",
    "currency": "JPY",
    "channel": "Wechat"
  })
  .to_string();
  let resp = client
    .create_retail_order(
      "ORDER_RT",
      serde_json::json!({"description": "retail", "price": 200}),
    )
    .await
    .unwrap();
  assert_eq!(resp.order_id, "LK_RT");
  assert_eq!(resp.total_fee, 200);

  *response.lock().unwrap() = serde_json::json!({
    "return_code": "SUCCESS",
    "result_code": "SUCCESS",
    "order_id": "LK_RQ",
    "code_url": "https://qr.lakala.com/retail"
  })
  .to_string();
  let resp = client
    .create_retail_qrcode_order(
      "ORDER_RQ",
      serde_json::json!({"description": "retail qr", "price": 300}),
    )
    .await
    .unwrap();
  assert_eq!(resp.code_url, "https://qr.lakala.com/retail");

  *response.lock().unwrap() = serde_json::json!({
    "return_code": "SUCCESS",
    "result_code": "SUCCESS",
    "order_id": "LK_WG",
    "pay_url": "https://pay.lakala.com/web"
  })
  .to_string();
  let resp = client
    .create_web_gateway_order(
      "ORDER_WG",
      serde_json::json!({"description": "web", "price": 400, "channel": "Alipay"}),
    )
    .await
    .unwrap();
  assert_eq!(resp.pay_url, "https://pay.lakala.com/web");

  *response.lock().unwrap() = serde_json::json!({
    "return_code": "SUCCESS",
    "result_code": "SUCCESS",
    "order_id": "LK_SDK",
    "sdk_params": "{\"appId\":\"wx1\"}"
  })
  .to_string();
  let resp = client
    .create_sdk_payment_order(
      "ORDER_SDK",
      serde_json::json!({"description": "sdk", "price": 500, "channel": "Wechat", "appid": "wx1"}),
    )
    .await
    .unwrap();
  assert_eq!(resp.order_id, "LK_SDK");
  let err = client
    .create_sdk_payment_order(
      "ORDER_SDK",
      serde_json::json!({"description": "sdk", "price": 500, "channel": "Wechat"}),
    )
    .await
    .unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)));

  let captured = captured.lock().unwrap();
  let paths: Vec<(&str, &str)> = captured
    .iter()
    .map(|r| (r.method.as_str(), r.path.as_str()))
    .collect();
  assert_eq!(
    paths,
    vec![
      (
        "PUT",
        "/api/v1.0/gateway/partners/PARTNER123/native_jsapi/ORDER_NJ"
      ),
      ("PUT", "/api/v1.0/micropay/partners/PARTNER123/orders/ORDER_RT"),
      (
        "PUT",
        "/api/v1.0/retail_qrcode/partners/PARTNER123/orders/ORDER_RQ"
      ),
      ("PUT", "/api/v1.0/web_gateway/partners/PARTNER123/orders/ORDER_WG"),
      (
        "PUT",
        "/api/v1.0/gateway/partners/PARTNER123/app_orders/ORDER_SDK"
      ),
    ]
  );
}

#[tokio::test]
async fn customs_report_series() {
  let (state, captured, response) = setup(r#"{"return_code":"SUCCESS","result_code":"SUCCESS"}"#);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  *response.lock().unwrap() = serde_json::json!({
    "return_code": "SUCCESS",
    "result_code": "SUCCESS",
    "reports": [{
      "report_id": "RPT_1",
      "partner_report_id": "PRPT_1",
      "status": "PROCESSING",
      "customs": "JP",
      "mch_customs_no": "CUSTOMS_1",
      "mch_customs_name": "Merchant",
      "order_amount": 1000
    }]
  })
  .to_string();
  let body = serde_json::json!({
    "partner_order_id": "ORDER_C",
    "customs": "JP",
    "mch_customs_id": "CUSTOMS_1",
    "mch_customs_name": "Merchant"
  });
  let resp = client.create_report_single("PRPT_1", body.clone()).await.unwrap();
  assert_eq!(resp.reports[0].report_id, "RPT_1");
  assert_eq!(resp.reports[0].order_amount, 1000);

  let separate_body = serde_json::json!({
    "partner_order_id": "ORDER_C",
    "customs": "JP",
    "mch_customs_id": "CUSTOMS_1",
    "mch_customs_name": "Merchant",
    "order_fee": 100,
    "product_fee": 80,
    "transport_fee": 20
  });
  client
    .create_report_separate("PRPT_1", "PSUB_1", separate_body)
    .await
    .unwrap();
  client.report_status("PRPT_1").await.unwrap();
  client.report_sub_status("PRPT_1", "PSUB_1").await.unwrap();
  client.modify_report_single("PRPT_1", body.clone()).await.unwrap();
  client
    .modify_report_separate("PRPT_1", "PSUB_1", body.clone())
    .await
    .unwrap();
  client.resend_report_single("PRPT_1").await.unwrap();
  client.resend_report_separate("PRPT_1", "PSUB_1").await.unwrap();

  // Validation.
  let err = client.create_report_single("", body.clone()).await.unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)));
  let err = client
    .create_report_separate("PRPT_1", "", body.clone())
    .await
    .unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)));
  let err = client.report_status("").await.unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)));
  let err = client.report_sub_status("PRPT_1", "").await.unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)));

  let captured = captured.lock().unwrap();
  let paths: Vec<(&str, &str)> = captured
    .iter()
    .map(|r| (r.method.as_str(), r.path.as_str()))
    .collect();
  assert_eq!(
    paths,
    vec![
      (
        "PUT",
        "/api/v1.0/customs/partners/PARTNER123/customs_declare/reports/PRPT_1"
      ),
      (
        "PUT",
        "/api/v1.0/customs/partners/PARTNER123/customs_declare/reports/PRPT_1/sub_reports/PSUB_1"
      ),
      (
        "GET",
        "/api/v1.0/customs/partners/PARTNER123/customs_declare/reports/PRPT_1"
      ),
      (
        "GET",
        "/api/v1.0/customs/partners/PARTNER123/customs_declare/reports/PRPT_1/sub_reports/PSUB_1"
      ),
      (
        "PUT",
        "/api/v1.0/customs/partners/PARTNER123/customs_declare_modify/reports/PRPT_1"
      ),
      (
        "PUT",
        "/api/v1.0/customs/partners/PARTNER123/customs_declare_modify/reports/PRPT_1/sub_reports/PSUB_1"
      ),
      (
        "PUT",
        "/api/v1.0/customs/partners/PARTNER123/customs_redeclare/reports/PRPT_1"
      ),
      (
        "PUT",
        "/api/v1.0/customs/partners/PARTNER123/customs_redeclare/reports/PRPT_1/sub_reports/PSUB_1"
      ),
    ]
  );
  // Resend requests carry no body.
  assert_eq!(captured[6].body, "");
  assert_eq!(captured[7].body, "");
}

#[tokio::test]
async fn error_response_maps_to_channel_error() {
  let (state, _captured, _response) =
    setup(r#"{"return_code":"FAIL","result_code":"FAIL","return_msg":"invalid channel"}"#);
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let err = client
    .create_retail_order(
      "ORDER_ERR",
      serde_json::json!({"description": "retail", "price": 100}),
    )
    .await
    .unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "FAIL");
  assert_eq!(channel.message, "invalid channel");
}

#[tokio::test]
async fn bill_channel_apply_and_download() {
  let (state, captured, response) = setup(
    r#"{"return_code":"SUCCESS","result_code":"SUCCESS","data":[{"order_id":"LK_1","partner_order_id":"ORDER_1","total_fee":100}],"pagination":{"page":1,"limit":100,"totalCount":1,"totalPages":1},"analysis":{"order_count":1,"total_fee":100,"real_fee":100}}"#,
  );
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
  assert!(bill.download_url.starts_with("data:application/json;base64,"));
  let decoded = client.download_bill(&bill.download_url).await.unwrap();
  let value: serde_json::Value = serde_json::from_slice(&decoded).unwrap();
  assert_eq!(value["data"][0]["order_id"], "LK_1");
  assert_eq!(bill.raw.as_ref().unwrap()["analysis"]["order_count"], 1);

  *response.lock().unwrap() = r#"{"return_code":"SUCCESS","result_code":"SUCCESS","transaction_count":1,"order_count":1,"refund_count":0,"transactions":[{"order_id":"LK_1","partner_order_id":"ORDER_1","total_amount":100,"type":"PAY"}]}"#.to_string();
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
  let value: serde_json::Value = serde_json::from_slice(&decoded).unwrap();
  assert_eq!(value["transactions"][0]["type"], "PAY");

  *response.lock().unwrap() = r#"{"return_code":"SUCCESS","result_code":"SUCCESS","settle_from":"2024-01-01","settle_to":"2024-01-02","transaction_count":1,"total_credit":100,"total_debit":0,"transactions":[]}"#.to_string();
  let settle_bill = client
    .apply_bill(&BillRequest {
      bill_date: "2024-01-01".into(),
      bill_type: BillType::ProfitShare,
      account_type: None,
      extra: None,
    })
    .await
    .unwrap();
  let decoded = client.download_bill(&settle_bill.download_url).await.unwrap();
  let value: serde_json::Value = serde_json::from_slice(&decoded).unwrap();
  assert_eq!(value["settle_from"], "2024-01-01");

  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured.len(), 3);
    assert_eq!(captured[0].path, "/api/v1.0/gateway/partners/PARTNER123/orders");
    assert_eq!(
      captured[0].query.get("date").map(String::as_str),
      Some("2024-01-01")
    );
    assert_eq!(
      captured[0].query.get("status").map(String::as_str),
      Some("SUCCESS")
    );
    assert_eq!(captured[0].query.get("page").map(String::as_str), Some("1"));
    assert_eq!(captured[0].query.get("limit").map(String::as_str), Some("100"));
    assert_eq!(
      captured[1].path,
      "/api/v1.0/gateway/partners/PARTNER123/transactions"
    );
    assert_eq!(
      captured[1].query.get("date").map(String::as_str),
      Some("2024-01-01")
    );
    assert_eq!(
      captured[2].path,
      "/api/v1.0/gateway/partners/PARTNER123/settlements"
    );
    assert_eq!(
      captured[2].query.get("date").map(String::as_str),
      Some("2024-01-01")
    );
  }

  // Validation and unsupported types.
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
      .apply_bill(&BillRequest {
        bill_date: "2024-01-01".into(),
        bill_type: BillType::Other("custom".into()),
        account_type: None,
        extra: None,
      })
      .await
      .is_err()
  );
  assert!(
    client
      .download_bill("https://example.com/not-a-data-url")
      .await
      .is_err()
  );
}
