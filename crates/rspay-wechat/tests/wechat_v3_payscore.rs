//! End-to-end tests for WeChat Pay API v3 pay score (支付分) APIs.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};
use rspay_wechat::{
  ScoreOrderCompleteRequest, ScoreOrderCreateRequest, ScoreOrderModifyRequest, ScoreOrderSyncRequest,
  ScorePermissionRequest, ScorePostPayment, ScoreRiskFund, ScoreTimeRange, WechatClient, WechatConfig,
};

const MERCHANT_PRIVATE: &str = include_str!("fixtures/merchant_private.pem");
const MERCHANT_PUBLIC: &str = include_str!("fixtures/merchant_public.pem");
const PLATFORM_PRIVATE: &str = include_str!("fixtures/platform_private.pem");
const PLATFORM_PUBLIC: &str = include_str!("fixtures/platform_public.pem");
const API_V3_KEY: &str = "0123456789ABCDEF0123456789ABCDEF";
const MCH_ID: &str = "1900000001";
const APP_ID: &str = "wx1234567890abcdef";
const SERIAL_NO: &str = "MERCHANT_SERIAL_001";
const PLATFORM_SERIAL: &str = "PLATFORM_SERIAL_001";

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
  merchant_verifier: RsaVerifier,
  platform_signer: RsaSigner,
  responses: Arc<Mutex<Vec<(u16, String)>>>,
}

async fn mock_api(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let method = req.method().clone();
  let uri = req.uri().clone();
  let headers = req.hyper().headers().clone();
  let body = req.bytes().await.unwrap();
  let body_text = String::from_utf8_lossy(&body).into_owned();
  let path = uri
    .path_and_query()
    .map_or_else(|| uri.path().to_string(), |pq| pq.as_str().to_string());
  let authorization = headers
    .get("authorization")
    .and_then(|v| v.to_str().ok())
    .unwrap_or_default()
    .to_string();
  verify_authorization(
    &state.merchant_verifier,
    method.as_str(),
    &path,
    &body_text,
    &authorization,
  );
  state.captured.lock().unwrap().push(CapturedRequest {
    method: method.as_str().to_string(),
    path,
    body: body_text,
  });
  let (status, response_body) = {
    let mut responses = state.responses.lock().unwrap();
    if responses.len() > 1 {
      responses.remove(0)
    } else {
      responses.first().cloned().unwrap_or((200, "{}".to_string()))
    }
  };
  let timestamp = "1700000000";
  let nonce = "mocknonce";
  let message = format!("{timestamp}\n{nonce}\n{response_body}\n");
  let signature = state
    .platform_signer
    .sign(HashAlgorithm::Sha256, message.as_bytes())
    .unwrap();
  Response::builder()
    .status(StatusCode::from_u16(status).unwrap())
    .header_str("content-type", "application/json")
    .header_str("Wechatpay-Timestamp", timestamp)
    .header_str("Wechatpay-Nonce", nonce)
    .header_str("Wechatpay-Signature", signature)
    .header_str("Wechatpay-Serial", PLATFORM_SERIAL)
    .header_str("Wechatpay-Signature-Type", "WECHATPAY2-SHA256-RSA2048")
    .body(desirable::Body::from(response_body))
    .unwrap()
}

fn verify_authorization(verifier: &RsaVerifier, method: &str, path: &str, body: &str, header: &str) {
  let rest = header
    .strip_prefix("WECHATPAY2-SHA256-RSA2048 ")
    .unwrap_or_else(|| panic!("unexpected authorization scheme: {header}"));
  let mut fields = HashMap::new();
  for pair in rest.split(',') {
    let (key, value) = pair.split_once('=').unwrap();
    fields.insert(key.to_string(), value.trim_matches('"').to_string());
  }
  assert_eq!(fields.get("mchid").map(String::as_str), Some(MCH_ID));
  assert_eq!(fields.get("serial_no").map(String::as_str), Some(SERIAL_NO));
  let timestamp = fields.get("timestamp").unwrap();
  let nonce = fields.get("nonce_str").unwrap();
  let signature = fields.get("signature").unwrap();
  let message = format!("{method}\n{path}\n{timestamp}\n{nonce}\n{body}\n");
  verifier
    .verify(HashAlgorithm::Sha256, message.as_bytes(), signature)
    .expect("merchant request signature must verify");
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_api);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
}

fn setup(responses: Vec<(u16, &str)>) -> (MockState, Captured) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let state = MockState {
    captured: captured.clone(),
    merchant_verifier: RsaVerifier::from_pem(MERCHANT_PUBLIC).unwrap(),
    platform_signer: RsaSigner::from_pem(PLATFORM_PRIVATE).unwrap(),
    responses: Arc::new(Mutex::new(
      responses
        .into_iter()
        .map(|(status, body)| (status, body.to_string()))
        .collect(),
    )),
  };
  (state, captured)
}

fn client_for(base_url: &str) -> WechatClient {
  let config = WechatConfig::new(MCH_ID, APP_ID, SERIAL_NO, API_V3_KEY, MERCHANT_PRIVATE)
    .unwrap()
    .base_url(base_url)
    .with_platform_key(PLATFORM_SERIAL, PLATFORM_PUBLIC)
    .unwrap();
  WechatClient::new(config).unwrap()
}

#[tokio::test]
async fn score_permission_create_query_terminate() {
  let permission_query = r#"{"appid":"wx1234567890abcdef","mchid":"1900000001","service_id":"SERVICE_1","openid":"o_openid_1","authorization_code":"AUTH_CODE_1","authorization_state":"AVAILABLE","notify_url":"https://merchant.example.com/score/notify","authorization_success_time":"2024-01-01T12:00:00+08:00"}"#;
  let (state, captured) = setup(vec![
    (200, r#"{"apply_permissions_token":"TOKEN_1"}"#),
    (200, permission_query),
    (204, ""),
    (200, permission_query),
    (204, ""),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let permission = client
    .score_permission(&ScorePermissionRequest {
      service_id: "SERVICE_1".into(),
      appid: None,
      notify_url: Some("https://merchant.example.com/score/notify".into()),
      openid: Some("o_openid_1".into()),
      ..ScorePermissionRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(permission.apply_permissions_token, "TOKEN_1");

  let queried = client
    .score_permission_query("AUTH_CODE_1", "SERVICE_1")
    .await
    .unwrap();
  assert_eq!(queried.authorization_state, "AVAILABLE");
  assert_eq!(queried.authorization_code, "AUTH_CODE_1");
  assert_eq!(queried.authorization_success_time, "2024-01-01T12:00:00+08:00");

  client
    .score_permission_terminate("AUTH_CODE_1", "SERVICE_1", "用户解约")
    .await
    .unwrap();

  let by_openid = client
    .score_permission_openid_query("o_openid_1", APP_ID, "SERVICE_1")
    .await
    .unwrap();
  assert_eq!(by_openid.openid, "o_openid_1");

  client
    .score_permission_openid_terminate("o_openid_1", APP_ID, "SERVICE_1", "用户解约")
    .await
    .unwrap();

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v3/payscore/permissions");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["service_id"], "SERVICE_1");
  assert_eq!(sent["appid"], APP_ID);
  assert_eq!(sent["openid"], "o_openid_1");
  assert_eq!(sent["notify_url"], "https://merchant.example.com/score/notify");
  assert_eq!(
    captured[1].path,
    "/v3/payscore/permissions/authorization-code/AUTH_CODE_1?service_id=SERVICE_1"
  );
  assert_eq!(captured[2].method, "POST");
  assert_eq!(
    captured[2].path,
    "/v3/payscore/permissions/authorization-code/AUTH_CODE_1/terminate"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(sent["reason"], "用户解约");
  assert_eq!(
    captured[3].path,
    "/v3/payscore/permissions/openid/o_openid_1?appid=wx1234567890abcdef&service_id=SERVICE_1"
  );
  assert_eq!(captured[4].method, "POST");
  assert_eq!(
    captured[4].path,
    "/v3/payscore/permissions/openid/o_openid_1/terminate"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[4].body).unwrap();
  assert_eq!(sent["appid"], APP_ID);
  assert_eq!(sent["service_id"], "SERVICE_1");
  assert_eq!(sent["reason"], "用户解约");
}

fn create_request() -> ScoreOrderCreateRequest {
  ScoreOrderCreateRequest {
    service_id: "SERVICE_1".into(),
    out_order_no: "SCORE_ORDER_1".into(),
    service_introduction: "充电宝租借".into(),
    post_payments: vec![ScorePostPayment {
      name: "充电宝租借费".into(),
      amount: 300,
      description: "按小时计费".into(),
      count: 1,
    }],
    post_discounts: Vec::new(),
    risk_fund: Some(ScoreRiskFund {
      name: "DEPOSIT".into(),
      description: None,
      amount: 100,
    }),
    time_range: Some(ScoreTimeRange {
      start_time: "20240101120000".into(),
      start_time_remark: None,
      end_time: Some("20240101130000".into()),
      end_time_remark: None,
    }),
    location: None,
    attach: Some("attach".into()),
    notify_url: Some("https://merchant.example.com/score/notify".into()),
    openid: Some("o_openid_1".into()),
    total_amount: None,
    extra: std::collections::BTreeMap::new(),
  }
}

fn score_order_response() -> &'static str {
  r#"{"appid":"wx1234567890abcdef","mchid":"1900000001","service_id":"SERVICE_1","out_order_no":"SCORE_ORDER_1","service_introduction":"充电宝租借","state":"CREATED","total_amount":300,"post_payments":[{"name":"充电宝租借费","amount":300,"description":"按小时计费","count":1}],"risk_fund":{"name":"DEPOSIT","amount":100},"time_range":{"start_time":"20240101120000","end_time":"20240101130000"},"order_id":"WX_SCORE_ORDER_1","package":"package=abc","openid":"o_openid_1"}"#
}

#[tokio::test]
async fn score_order_create_query_modify_complete_pay_sync_cancel() {
  let order = score_order_response();
  let (state, captured) = setup(vec![
    (200, order),
    (200, order),
    (200, order),
    (200, order),
    (200, order),
    (200, order),
    (200, order),
    (200, order),
    (
      200,
      r#"{"appid":"wx1234567890abcdef","mchid":"1900000001","service_id":"SERVICE_1","out_order_no":"SCORE_DIRECT_1","order_id":"WX_SCORE_ORDER_2","state":"DONE","total_amount":300}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client.score_order_create(&create_request()).await.unwrap();
  assert_eq!(created.order_id, "WX_SCORE_ORDER_1");
  assert_eq!(created.state, "CREATED");
  assert_eq!(created.package, "package=abc");
  assert_eq!(created.post_payments.len(), 1);
  assert_eq!(created.post_payments[0].amount, 300);
  assert_eq!(created.risk_fund.as_ref().unwrap().name, "DEPOSIT");

  let queried = client
    .score_order_query("SERVICE_1", "SCORE_ORDER_1", Some(APP_ID))
    .await
    .unwrap();
  assert_eq!(queried.out_order_no, "SCORE_ORDER_1");

  let by_query_id = client
    .score_order_query_by_query_id("SERVICE_1", "QUERY_ID_1", None)
    .await
    .unwrap();
  assert_eq!(by_query_id.order_id, "WX_SCORE_ORDER_1");

  let modified = client
    .score_order_modify(
      "SCORE_ORDER_1",
      &ScoreOrderModifyRequest {
        service_id: "SERVICE_1".into(),
        service_introduction: None,
        total_amount: 500,
        post_payments: vec![ScorePostPayment {
          name: "充电宝租借费".into(),
          amount: 500,
          description: "按小时计费".into(),
          count: 1,
        }],
        post_discounts: Vec::new(),
        risk_fund: None,
        time_range: None,
        location: None,
        extra: std::collections::BTreeMap::new(),
      },
    )
    .await
    .unwrap();
  assert_eq!(modified.total_amount, 300);

  let completed = client
    .score_order_complete(
      "SCORE_ORDER_1",
      &ScoreOrderCompleteRequest {
        service_id: "SERVICE_1".into(),
        service_introduction: None,
        time_range: None,
        total_amount: 300,
        post_payments: vec![ScorePostPayment {
          name: "充电宝租借费".into(),
          amount: 300,
          description: "按小时计费".into(),
          count: 1,
        }],
        post_discounts: Vec::new(),
        risk_fund: None,
        location: None,
        extra: std::collections::BTreeMap::new(),
      },
    )
    .await
    .unwrap();
  assert_eq!(completed.state, "CREATED");

  let paid = client
    .score_order_pay("SCORE_ORDER_1", "SERVICE_1")
    .await
    .unwrap();
  assert_eq!(paid.order_id, "WX_SCORE_ORDER_1");

  let synced = client
    .score_order_sync(
      "SCORE_ORDER_1",
      &ScoreOrderSyncRequest {
        service_id: "SERVICE_1".into(),
        service_introduction: None,
        total_amount: 300,
        post_payments: Vec::new(),
        post_discounts: Vec::new(),
        risk_fund: None,
        time_range: None,
        location: None,
        extra: std::collections::BTreeMap::new(),
      },
    )
    .await
    .unwrap();
  assert_eq!(synced.out_order_no, "SCORE_ORDER_1");

  let cancelled = client
    .score_order_cancel("SCORE_ORDER_1", "SERVICE_1", "用户取消")
    .await
    .unwrap();
  assert_eq!(cancelled.out_order_no, "SCORE_ORDER_1");

  let mut direct = create_request();
  direct.out_order_no = "SCORE_DIRECT_1".into();
  direct.total_amount = Some(300);
  let completed_direct = client.score_direct_complete(&direct).await.unwrap();
  assert_eq!(completed_direct.state, "DONE");
  assert_eq!(completed_direct.total_amount, 300);

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v3/payscore/serviceorder");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["service_id"], "SERVICE_1");
  assert_eq!(sent["out_order_no"], "SCORE_ORDER_1");
  assert_eq!(sent["service_introduction"], "充电宝租借");
  assert_eq!(sent["post_payments"][0]["amount"], 300);
  assert_eq!(sent["post_payments"][0]["description"], "按小时计费");
  assert_eq!(sent["risk_fund"]["name"], "DEPOSIT");
  assert_eq!(sent["risk_fund"]["amount"], 100);
  assert_eq!(sent["time_range"]["start_time"], "20240101120000");
  assert_eq!(sent["openid"], "o_openid_1");
  assert_eq!(
    captured[1].path,
    "/v3/payscore/serviceorder?service_id=SERVICE_1&out_order_no=SCORE_ORDER_1&appid=wx1234567890abcdef"
  );
  assert_eq!(
    captured[2].path,
    "/v3/payscore/serviceorder?service_id=SERVICE_1&query_id=QUERY_ID_1"
  );
  assert_eq!(captured[3].method, "POST");
  assert_eq!(captured[3].path, "/v3/payscore/serviceorder/SCORE_ORDER_1/modify");
  let sent: serde_json::Value = serde_json::from_str(&captured[3].body).unwrap();
  assert_eq!(sent["total_amount"], 500);
  assert_eq!(
    captured[4].path,
    "/v3/payscore/serviceorder/SCORE_ORDER_1/complete"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[4].body).unwrap();
  assert_eq!(sent["total_amount"], 300);
  assert_eq!(captured[5].path, "/v3/payscore/serviceorder/SCORE_ORDER_1/pay");
  let sent: serde_json::Value = serde_json::from_str(&captured[5].body).unwrap();
  assert_eq!(sent["service_id"], "SERVICE_1");
  assert_eq!(captured[6].path, "/v3/payscore/serviceorder/SCORE_ORDER_1/sync");
  assert_eq!(captured[7].path, "/v3/payscore/serviceorder/SCORE_ORDER_1/cancel");
  let sent: serde_json::Value = serde_json::from_str(&captured[7].body).unwrap();
  assert_eq!(sent["reason"], "用户取消");
  assert_eq!(captured[8].method, "POST");
  assert_eq!(captured[8].path, "/v3/payscore/serviceorder/direct-complete");
  let sent: serde_json::Value = serde_json::from_str(&captured[8].body).unwrap();
  assert_eq!(sent["out_order_no"], "SCORE_DIRECT_1");
  assert_eq!(sent["total_amount"], 300);
}

#[tokio::test]
async fn score_validation() {
  let (state, _captured) = setup(vec![(200, "{}"), (204, "")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  assert!(
    client
      .score_permission(&ScorePermissionRequest::default())
      .await
      .is_err()
  );
  assert!(client.score_permission_query("", "SERVICE_1").await.is_err());
  assert!(
    client
      .score_permission_terminate("CODE", "SERVICE_1", " ")
      .await
      .is_err()
  );
  assert!(
    client
      .score_permission_openid_query("", APP_ID, "SERVICE_1")
      .await
      .is_err()
  );
  assert!(
    client
      .score_order_create(&ScoreOrderCreateRequest::default())
      .await
      .is_err()
  );

  let mut invalid = create_request();
  invalid.post_payments.clear();
  assert!(client.score_order_create(&invalid).await.is_err());

  let mut direct = create_request();
  direct.total_amount = None;
  assert!(client.score_direct_complete(&direct).await.is_err());

  assert!(client.score_order_query("", "ORDER", None).await.is_err());
  assert!(
    client
      .score_order_query_by_query_id("SERVICE_1", "", None)
      .await
      .is_err()
  );
  assert!(client.score_order_cancel("ORDER", "SERVICE_1", "").await.is_err());
  assert!(
    client
      .score_order_modify(
        "",
        &ScoreOrderModifyRequest {
          service_id: "SERVICE_1".into(),
          total_amount: 1,
          ..ScoreOrderModifyRequest::default()
        }
      )
      .await
      .is_err()
  );
  assert!(
    client
      .score_order_complete(
        "ORDER",
        &ScoreOrderCompleteRequest {
          service_id: String::new(),
          total_amount: 1,
          ..ScoreOrderCompleteRequest::default()
        }
      )
      .await
      .is_err()
  );
  assert!(client.score_order_pay("ORDER", "").await.is_err());
  assert!(
    client
      .score_order_sync(
        "ORDER",
        &ScoreOrderSyncRequest {
          service_id: "SERVICE_1".into(),
          total_amount: 1,
          ..ScoreOrderSyncRequest::default()
        }
      )
      .await
      .is_ok()
  );
}
