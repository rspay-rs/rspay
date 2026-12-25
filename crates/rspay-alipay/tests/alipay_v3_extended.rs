//! End-to-end tests for the Alipay OpenAPI v3 member, fund, face/OCR, ZmGo,
//! ad, ant merchant, mini-app and qipan endpoints.
//!
//! The mock server verifies the `Authorization: ALIPAY-SHA256withRSA ...`
//! signature for every request (including multipart requests, where the
//! signed body is the JSON `data` part) and signs responses with the test
//! Alipay private key.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_alipay::AlipayConfig;
use rspay_alipay::v3::{AUTH_SCHEMA, AlipayV3Client, MiniAppUploadFile};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};

const APP_PRIVATE: &str = include_str!("fixtures/app_private.pem");
const APP_PUBLIC: &str = include_str!("fixtures/app_public.pem");
const ALIPAY_PRIVATE: &str = include_str!("fixtures/alipay_private.pem");
const ALIPAY_PUBLIC: &str = include_str!("fixtures/alipay_public.pem");

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  method: String,
  path_and_query: String,
  body: String,
  content_type: String,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  verifier: RsaVerifier,
  signer: RsaSigner,
  responses: Arc<Mutex<Vec<String>>>,
}

async fn mock_server(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let method = req.method().clone();
  let uri = req.uri().clone();
  let headers = req.hyper().headers().clone();
  let body = req.bytes().await.unwrap();
  let path_and_query = uri
    .path_and_query()
    .map_or_else(|| uri.path().to_string(), |pq| pq.as_str().to_string());
  let body_text = String::from_utf8_lossy(&body).into_owned();
  let content_type = headers
    .get("content-type")
    .and_then(|v| v.to_str().ok())
    .unwrap_or_default()
    .to_string();
  let authorization = headers
    .get("authorization")
    .and_then(|v| v.to_str().ok())
    .unwrap_or_default()
    .to_string();
  let app_auth_token = headers
    .get("alipay-app-auth-token")
    .and_then(|v| v.to_str().ok())
    .map(str::to_string);

  state.captured.lock().unwrap().push(CapturedRequest {
    method: method.as_str().to_string(),
    path_and_query: path_and_query.clone(),
    body: body_text.clone(),
    content_type: content_type.clone(),
  });

  // The signed body is the JSON body, or the `data` part for multipart.
  let signed_body = if content_type.starts_with("multipart/form-data") {
    extract_multipart_part(&body_text, &content_type, "data").expect("multipart data part")
  } else {
    body_text.clone()
  };

  let (schema, rest) = authorization
    .split_once(' ')
    .expect("authorization header must contain a scheme");
  assert_eq!(schema, AUTH_SCHEMA);
  let (auth_string, signature) = rest
    .rsplit_once(",sign=")
    .expect("authorization must contain sign");
  let mut sign_content = format!(
    "{auth_string}\n{}\n{path_and_query}\n{signed_body}\n",
    method.as_str()
  );
  if let Some(token) = &app_auth_token {
    sign_content.push_str(token);
    sign_content.push('\n');
  }
  state
    .verifier
    .verify(HashAlgorithm::Sha256, sign_content.as_bytes(), signature)
    .expect("merchant v3 request signature must verify");

  let response_body = {
    let mut responses = state.responses.lock().unwrap();
    if responses.len() > 1 {
      responses.remove(0)
    } else {
      responses.first().cloned().unwrap_or_else(|| "{}".to_string())
    }
  };
  let timestamp = "1700000000000";
  let nonce = "mock-nonce";
  let sign_content = format!("{timestamp}\n{nonce}\n{response_body}\n");
  let response_signature = state
    .signer
    .sign(HashAlgorithm::Sha256, sign_content.as_bytes())
    .expect("mock server must sign response");

  Response::builder()
    .status(StatusCode::OK)
    .header_str("content-type", "application/json")
    .header_str("alipay-timestamp", timestamp)
    .header_str("alipay-nonce", nonce)
    .header_str("alipay-signature", response_signature)
    .body(desirable::Body::from(response_body))
    .unwrap()
}

/// Extract the body of a named multipart form-data part.
fn extract_multipart_part(body: &str, content_type: &str, name: &str) -> Option<String> {
  let boundary = content_type.split("boundary=").nth(1)?.trim();
  let marker = format!("name=\"{name}\"");
  for part in body.split(&format!("--{boundary}")) {
    if part.contains(&marker)
      && let Some((_, value)) = part.split_once("\r\n\r\n")
    {
      return Some(value.trim_end_matches("\r\n").to_string());
    }
  }
  None
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_server);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
}

fn state_for(responses: &[&str]) -> (MockState, Captured) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let state = MockState {
    captured: captured.clone(),
    verifier: RsaVerifier::from_pem(APP_PUBLIC).unwrap(),
    signer: RsaSigner::from_pem(ALIPAY_PRIVATE).unwrap(),
    responses: Arc::new(Mutex::new(responses.iter().map(|s| (*s).to_string()).collect())),
  };
  (state, captured)
}

fn client_for(base_url: &str) -> AlipayV3Client {
  let config = AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC)
    .unwrap()
    .v3_base_url(base_url);
  AlipayV3Client::new(config).unwrap()
}

fn query(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
  pairs
    .iter()
    .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
    .collect()
}

#[tokio::test]
async fn member_oauth_user_info_and_agreement() {
  let (state, captured) = state_for(&[
    r#"{"access_token":"ACCESS_1","refresh_token":"REFRESH_1","union_id":"UNION_1","open_id":"OPEN_1","user_id":"2088100000000001","re_expires_in":2592000,"auth_start":"2024-01-01 00:00:00","expires_in":1296000}"#,
    r#"{"certify_id":"CERT_1"}"#,
    r#"{"passed":"T","identity_info":"{\"cert_name\":\"张三\"}","material_info":"{}","fail_reason":""}"#,
    r#"{"user_id":"2088100000000001","open_id":"OPEN_1","avatar":"https://img.example.com/a.png","city":"上海","nick_name":"张三","province":"上海","gender":"m","is_certified":"T","member_grade":"1"}"#,
    r#"{"query_detail":"{\"alipay.user.info.share\":true}"}"#,
    r#"{"details":[{"del_auth_time":"2024-01-01 00:00:00","user_id":"2088100000000001","open_id":"OPEN_1"}]}"#,
    r#"{"principal_id":"2088100000000001","valid_time":"2024-01-01 00:00:00","invalid_time":"2025-01-01 00:00:00","agreement_no":"AGREE_1","status":"NORMAL","sign_scene":"INDUSTRY|DIGITAL_MEDIA","personal_product_code":"GENERAL_WITHHOLDING","external_agreement_no":"EXT_1","execution_plans":[{"single_amount":"10.00","period_id":"P1","execute_time":"2024-01-01 00:00:00","latest_execute_time":"2024-01-01 12:00:00"}]}"#,
    r"{}",
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let token = client
    .system_oauth_token(serde_json::json!({
      "grant_type": "authorization_code",
      "code": "AUTH_CODE_1"
    }))
    .await
    .unwrap();
  assert_eq!(token.access_token.as_deref(), Some("ACCESS_1"));
  assert_eq!(token.refresh_token.as_deref(), Some("REFRESH_1"));
  assert_eq!(token.user_id.as_deref(), Some("2088100000000001"));
  assert_eq!(token.expires_in, Some(1_296_000));

  let init = client
    .user_certify_open_initialize(serde_json::json!({
      "outer_order_no": "OUT_1",
      "biz_code": "FACE",
      "identity_param": { "identity_type": "CERT_INFO" }
    }))
    .await
    .unwrap();
  assert_eq!(init.certify_id.as_deref(), Some("CERT_1"));

  let certify = client
    .user_certify_open_query(&query(&[("certify_id", "CERT_1")]))
    .await
    .unwrap();
  assert_eq!(certify.passed.as_deref(), Some("T"));
  assert!(certify.identity_info.as_deref().unwrap().contains("张三"));

  let share = client
    .user_info_share(serde_json::json!({ "auth_token": "AUTH_TOKEN_1" }))
    .await
    .unwrap();
  assert_eq!(share.nick_name.as_deref(), Some("张三"));
  assert_eq!(share.city.as_deref(), Some("上海"));
  assert_eq!(share.member_grade.as_deref(), Some("1"));

  let relation = client
    .user_auth_relationship_query(&query(&[
      ("scopes", "alipay.user.info.share"),
      ("user_id", "2088100000000001"),
    ]))
    .await
    .unwrap();
  assert!(
    relation
      .query_detail
      .as_deref()
      .unwrap()
      .contains("alipay.user.info.share")
  );

  let del = client
    .user_del_oauth_detail_query(serde_json::json!({
      "date": "2024-01-01",
      "limit": 10,
      "offset": 0
    }))
    .await
    .unwrap();
  assert_eq!(del.details[0].user_id, "2088100000000001");

  let agreement = client
    .user_agreement_query(&query(&[
      ("agreement_no", "AGREE_1"),
      ("alipay_user_id", "2088100000000001"),
    ]))
    .await
    .unwrap();
  assert_eq!(agreement.agreement_no.as_deref(), Some("AGREE_1"));
  assert_eq!(agreement.status.as_deref(), Some("NORMAL"));
  assert_eq!(agreement.execution_plans[0].single_amount, "10.00");

  client
    .user_agreement_unsign(serde_json::json!({
      "alipay_user_id": "2088100000000001",
      "agreement_no": "AGREE_1"
    }))
    .await
    .unwrap();

  let captured = captured.lock().unwrap();
  let seen: Vec<(&str, &str)> = captured
    .iter()
    .map(|c| (c.method.as_str(), c.path_and_query.as_str()))
    .collect();
  assert_eq!(
    seen,
    vec![
      ("POST", "/v3/alipay/system/oauth/token"),
      ("POST", "/v3/alipay/user/certify/open/initialize"),
      ("GET", "/v3/alipay/user/certify/open/query?certify_id=CERT_1"),
      ("POST", "/v3/alipay/user/info/share?auth_token=AUTH_TOKEN_1"),
      (
        "GET",
        "/v3/alipay/open/auth/userauth/relationship/query?scopes=alipay.user.info.share&user_id=2088100000000001"
      ),
      ("POST", "/v3/alipay/user/deloauth/detail/query"),
      (
        "GET",
        "/v3/alipay/user/agreement/query?agreement_no=AGREE_1&alipay_user_id=2088100000000001"
      ),
      ("POST", "/v3/alipay/user/agreement/unsign"),
    ]
  );
  let biz: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(biz["grant_type"], "authorization_code");
}

#[tokio::test]
async fn royalty_relation_rate_and_order_info_sync() {
  let (state, captured) = state_for(&[
    r#"{"result_code":"SUCCESS"}"#,
    r#"{"result_code":"SUCCESS"}"#,
    r#"{"result_code":"SUCCESS","receiver_list":[{"type":"userId","account":"2088100000000002","memo":"分账方"}],"total_page_num":1,"total_record_num":1,"current_page_num":1,"current_page_size":10}"#,
    r#"{"user_id":"2088100000000002","max_ratio":30}"#,
    r#"{"unsettled_amount":"8.00"}"#,
    r#"{"trade_no":"2024010122001","out_trade_no":"ORDER_1","buyer_user_id":"2088100000000003","buyer_open_id":"OPEN_1"}"#,
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let bind = client
    .trade_relation_bind(serde_json::json!({
      "receiver_list": [{ "type": "userId", "account": "2088100000000002" }],
      "out_request_no": "BIND_1"
    }))
    .await
    .unwrap();
  assert_eq!(bind.result_code.as_deref(), Some("SUCCESS"));

  client
    .trade_relation_unbind(serde_json::json!({
      "receiver_list": [{ "type": "userId", "account": "2088100000000002" }],
      "out_request_no": "UNBIND_1"
    }))
    .await
    .unwrap();

  let batch = client
    .trade_relation_batch_query(serde_json::json!({ "out_request_no": "QUERY_1" }))
    .await
    .unwrap();
  assert_eq!(batch.total_record_num, 1);
  assert_eq!(batch.receiver_list[0].account, "2088100000000002");

  let rate = client
    .trade_royalty_rate_query(&query(&[
      ("out_request_no", "RATE_1"),
      ("user_id", "2088100000000002"),
    ]))
    .await
    .unwrap();
  assert_eq!(rate.max_ratio, Some(30));

  let unsettled = client
    .trade_order_onsettle_query(&query(&[("trade_no", "2024010122001")]))
    .await
    .unwrap();
  assert_eq!(unsettled.unsettled_amount.as_deref(), Some("8.00"));

  let sync = client
    .trade_order_info_sync(serde_json::json!({
      "trade_no": "2024010122001",
      "out_request_no": "SYNC_1",
      "biz_type": "ORDER"
    }))
    .await
    .unwrap();
  assert_eq!(sync.buyer_open_id.as_deref(), Some("OPEN_1"));

  let captured = captured.lock().unwrap();
  let seen: Vec<(&str, &str)> = captured
    .iter()
    .map(|c| (c.method.as_str(), c.path_and_query.as_str()))
    .collect();
  assert_eq!(
    seen,
    vec![
      ("POST", "/v3/alipay/trade/royalty/relation/bind"),
      ("POST", "/v3/alipay/trade/royalty/relation/unbind"),
      ("POST", "/v3/alipay/trade/royalty/relation/batchquery"),
      (
        "GET",
        "/v3/alipay/trade/royalty/rate/query?out_request_no=RATE_1&user_id=2088100000000002"
      ),
      (
        "GET",
        "/v3/alipay/trade/order/onsettle/query?trade_no=2024010122001"
      ),
      ("POST", "/v3/alipay/trade/orderinfo/sync"),
    ]
  );
}

#[tokio::test]
async fn fund_auth_account_quota_and_multistep() {
  let (state, captured) = state_for(&[
    r#"{"auth_no":"AUTH_1","out_order_no":"ORDER_1","order_status":"AUTHORIZED","total_freeze_amount":"100.00","rest_amount":"80.00","total_pay_amount":"20.00","order_title":"预授权","payer_user_id":"2088100000000002","operation_id":"OP_1","out_request_no":"REQ_1","amount":"100.00","operation_type":"FREEZE","status":"SUCCESS"}"#,
    r#"{"auth_no":"AUTH_1","out_order_no":"ORDER_1","operation_id":"OP_1","out_request_no":"REQ_1","amount":"100.00","payer_user_id":"2088100000000002","status":"SUCCESS","gmt_trans":"2024-01-01 00:00:00","credit_amount":"0.00","fund_amount":"100.00"}"#,
    r#"{"auth_no":"AUTH_1","out_order_no":"ORDER_1","operation_id":"OP_2","out_request_no":"REQ_2","amount":"20.00","status":"SUCCESS","gmt_trans":"2024-01-01 00:01:00","credit_amount":"0.00","fund_amount":"20.00"}"#,
    r#"{"out_order_no":"ORDER_1","out_request_no":"REQ_1","code_type":"BARCODE","code_value":"CODE_1","code_url":"https://qr.alipay.com/auth"}"#,
    r#"{"available_amount":"900.00","freeze_amount":"50.00","total_amount":"950.00","amount_detail":{"acs":"900.00","bank":"50.00"}}"#,
    r#"{"to_corporate_daily_available_amount":"10000.00","to_private_daily_available_amount":"5000.00","to_corporate_monthly_available_amount":"50000.00","to_private_monthly_available_amount":"20000.00"}"#,
    r#"{"order_id":"ORDER_M1","order_status":"PROCESSING"}"#,
    r#"{"order_id":"ORDER_M1","out_biz_no":"OUT_M1","request_user_id":"2088100000000001","total_amount":"100.00","total_count":"2","remark":"多步转账","order_details":[{"out_biz_no":"OUT_M1_1","request_user_id":"2088100000000001","order_id":"SUB_1","amount":"50.00","status":"SUCCESS","order_title":"第一笔","order_seq":1,"remark":""}]}"#,
    r#"{"refund_order_id":"REFUND_1","order_id":"ORDER_1","out_request_no":"REFUND_REQ_1","status":"SUCCESS","refund_amount":"50.00","refund_date":"2024-01-01 00:00:00"}"#,
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let detail = client
    .fund_auth_operation_detail_query(serde_json::json!({
      "auth_no": "AUTH_1",
      "out_request_no": "REQ_1"
    }))
    .await
    .unwrap();
  assert_eq!(detail.auth_no.as_deref(), Some("AUTH_1"));
  assert_eq!(detail.order_status.as_deref(), Some("AUTHORIZED"));
  assert_eq!(detail.rest_amount.as_deref(), Some("80.00"));

  let freeze = client
    .fund_auth_order_freeze(serde_json::json!({
      "auth_code": "CODE_1",
      "auth_code_type": "BARCODE",
      "out_order_no": "ORDER_1",
      "out_request_no": "REQ_1",
      "order_title": "预授权",
      "product_code": "PRE_AUTH_ONLINE",
      "amount": "100.00"
    }))
    .await
    .unwrap();
  assert_eq!(freeze.auth_no.as_deref(), Some("AUTH_1"));
  assert_eq!(freeze.status.as_deref(), Some("SUCCESS"));

  let unfreeze = client
    .fund_auth_order_unfreeze(serde_json::json!({
      "auth_no": "AUTH_1",
      "out_request_no": "REQ_2",
      "amount": "20.00",
      "remark": "解冻"
    }))
    .await
    .unwrap();
  assert_eq!(unfreeze.operation_id.as_deref(), Some("OP_2"));
  assert_eq!(unfreeze.amount.as_deref(), Some("20.00"));

  let voucher = client
    .fund_auth_order_voucher_create(serde_json::json!({
      "out_order_no": "ORDER_1",
      "out_request_no": "REQ_1",
      "order_title": "预授权",
      "amount": "100.00",
      "product_code": "PRE_AUTH_ONLINE"
    }))
    .await
    .unwrap();
  assert_eq!(voucher.code_url.as_deref(), Some("https://qr.alipay.com/auth"));

  let account = client
    .fund_account_query(&query(&[
      ("account_type", "ALIPAY_BALANCE"),
      ("alipay_user_id", "2088100000000002"),
    ]))
    .await
    .unwrap();
  assert_eq!(account.available_amount.as_deref(), Some("900.00"));
  assert_eq!(account.amount_detail.as_ref().unwrap().acs, "900.00");

  let quota = client
    .fund_quota_query(&query(&[
      ("biz_scene", "DIRECT_TRANSFER"),
      ("product_code", "TRANS_ACCOUNT_NO_PWD"),
    ]))
    .await
    .unwrap();
  assert_eq!(
    quota.to_private_daily_available_amount.as_deref(),
    Some("5000.00")
  );

  let multistep = client
    .fund_trans_multistep_transfer(serde_json::json!({
      "out_biz_no": "OUT_M1",
      "product_code": "TRANS_ACCOUNT_NO_PWD",
      "biz_scene": "DIRECT_TRANSFER",
      "total_amount": "100.00",
      "total_count": 2,
      "order_details": [{ "out_biz_no": "OUT_M1_1", "amount": "50.00" }]
    }))
    .await
    .unwrap();
  assert_eq!(multistep.order_id.as_deref(), Some("ORDER_M1"));

  let multistep_query = client
    .fund_trans_multistep_query(serde_json::json!({
      "product_code": "TRANS_ACCOUNT_NO_PWD",
      "biz_scene": "DIRECT_TRANSFER",
      "out_biz_no": "OUT_M1"
    }))
    .await
    .unwrap();
  assert_eq!(multistep_query.total_count.as_deref(), Some("2"));
  assert_eq!(multistep_query.order_details[0].order_seq, 1);

  let refund = client
    .fund_trans_refund(serde_json::json!({
      "order_id": "ORDER_1",
      "biz_scene": "DIRECT_TRANSFER",
      "out_request_no": "REFUND_REQ_1",
      "refund_amount": "50.00"
    }))
    .await
    .unwrap();
  assert_eq!(refund.refund_order_id.as_deref(), Some("REFUND_1"));

  let captured = captured.lock().unwrap();
  let seen: Vec<(&str, &str)> = captured
    .iter()
    .map(|c| (c.method.as_str(), c.path_and_query.as_str()))
    .collect();
  assert_eq!(
    seen,
    vec![
      ("POST", "/v3/alipay/fund/auth/operation/detail/query"),
      ("POST", "/v3/alipay/fund/auth/order/freeze"),
      ("POST", "/v3/alipay/fund/auth/order/unfreeze"),
      ("POST", "/v3/alipay/fund/auth/order/voucher/create"),
      (
        "GET",
        "/v3/alipay/fund/account/query?account_type=ALIPAY_BALANCE&alipay_user_id=2088100000000002"
      ),
      (
        "GET",
        "/v3/alipay/fund/quota/query?biz_scene=DIRECT_TRANSFER&product_code=TRANS_ACCOUNT_NO_PWD"
      ),
      ("POST", "/v3/alipay/fund/trans/multistep/transfer"),
      ("POST", "/v3/alipay/fund/trans/multistep/query"),
      ("POST", "/v3/alipay/fund/trans/refund"),
    ]
  );
}

#[tokio::test]
async fn face_checks_ocr_and_zmgo() {
  let (state, captured) = state_for(&[
    r#"{"certify_id":"CERT_1","web_url":"https://face.example.com/1"}"#,
    r#"{"certify_state":"PASS","score":"98.5","quality":"0.9","alive_photo":"BASE64PHOTO","attack_flag":"N","meta_info":{"device_type":"MOBILE"}}"#,
    r#"{"certify_id":"CERT_2"}"#,
    r#"{"certify_url":"https://face.example.com/h5"}"#,
    r#"{"passed":"T"}"#,
    r#"{"certify_no":"CERT_NO_1","passed":"T","score":"99.0","quality":"0.95","mismatch_reason":""}"#,
    r#"{"certify_id":"CERT_3","web_url":"https://liveness.example.com/1"}"#,
    r#"{"certify_state":"PASS","quality":"0.88","alive_photo":"BASE64LIVE","meta_info":{"device_type":"MOBILE"}}"#,
    r#"{"certify_id":"TWO_1","match":"T"}"#,
    r#"{"certify_id":"BANK_1","match":"T","detail":"ok"}"#,
    r#"{"certify_id":"MOB_1","match":"T","isp":"CMCC","detail":"ok"}"#,
    r#"{"certify_id":"MOB_2","match":"T","isp":"CUCC","detail":"ok"}"#,
    r#"{"ocr_data":"{\"name\":\"张三\"}","certify_id":"OCR_1"}"#,
    r#"{"certify_id":"OCR_2"}"#,
    r#"{"order_str":"alipays://zmgo/preorder"}"#,
    r#"{"agreement_id":"ZMGO_AGREE_1","out_biz_no":"OUT_1","fail_reason":""}"#,
    r#"{"agreement_id":"ZMGO_AGREE_1","aggr_amount":10000,"aggr_times":5,"aggr_discount_amount":500,"page_no":1,"page_size":10}"#,
    r#"{"out_request_no":"SETTLE_1","agreement_id":"ZMGO_AGREE_1","withhold_plan_no":"PLAN_1","settle_status":"SUCCESS","fail_reason":""}"#,
    r#"{"out_request_no":"REFUND_1","withhold_plan_no":"PLAN_1","refund_amount":"10.00","refund_opt_no":"OPT_1","fail_reason":"","retry":false}"#,
    r#"{"agreement_id":"ZMGO_AGREE_1","agreement_name":"芝麻GO协议","agreement_status":"NORMAL","biz_type":"ZMGO","sign_time":"2024-01-01 00:00:00","start_time":"2024-01-01 00:00:00"}"#,
    r#"{"agreement_id":"ZMGO_AGREE_1","withhold_plan_no":"PLAN_1"}"#,
    r#"{"template_no":"TPL_1"}"#,
    r#"{"basic_config":{"template_name":"模板A","partner_id":"2088100000000001","isv_pid":"2088100000000009","biz_type":"ZMGO","out_biz_no":"OUT_T1","merchant_custom_logo":"LOGO","contact":"13800000000","template_no":"TPL_1"},"obligation_config":{"obligation_template":"TPL","obligation_times":"3","obligation_amount":100.0,"promise_type_desc":"承诺","benefit_url":"https://benefit.example.com","task_progress_redirect_schema":"alipays://progress"},"right_config":{"custom_benefit_desc":"权益","custom_sub_benefit_desc":"子权益","cumulative_preferential_redirect_schema":"alipays://pref"},"open_config":{"freeze_amount":"100.00","period_mode":"DAY","period_time":"30","support_expire_deferral":true,"show_sign_success_page":true},"settlement_config":{"settlement_type":"CYCLE","custom_fee_name":"服务费","cycle_flex_withhold_config":{"cycle_flex_withhold_total_period_count":12,"cycle_flex_withhold_max_price":100.0,"cycle_flex_withhold_fee_name":"月费"},"exp_stop_delay_days":7,"cycle_withhold_config":{"withhold_mode":"CYCLE","period_type":"MONTH","period":"1","support_cycle_withhold_high_mode":true,"deduct_plan":["1","2"],"support_exemption_period":true,"exemption_period":"3"}},"quit_config":{"quit_type":"USER","quit_jump_url":"https://quit.example.com","quit_desc":"退出"},"ext_config":{"text_content_fill_rule_id":"RULE_1","text_content_fill_variable":"VAR_1"}}"#,
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let init = client
    .face_verification_initialize(serde_json::json!({
      "outer_order_no": "OUT_1",
      "biz_code": "FACE_VERIFY",
      "identity_type": "CERT_INFO",
      "cert_type": "IDENTITY_CARD",
      "cert_name": "张三",
      "cert_no": "110101199001011234"
    }))
    .await
    .unwrap();
  assert_eq!(init.certify_id.as_deref(), Some("CERT_1"));

  let verify_query = client
    .face_verification_query(&query(&[("certify_id", "CERT_1")]))
    .await
    .unwrap();
  assert_eq!(verify_query.certify_state.as_deref(), Some("PASS"));
  assert_eq!(verify_query.meta_info.as_ref().unwrap().device_type, "MOBILE");

  let certify_init = client
    .face_certify_initialize(serde_json::json!({
      "outer_order_no": "OUT_2",
      "identity_param": { "identity_type": "CERT_INFO" },
      "merchant_config": { "return_url": "https://merchant.example.com/return" }
    }))
    .await
    .unwrap();
  assert_eq!(certify_init.certify_id.as_deref(), Some("CERT_2"));

  let verify = client
    .face_certify_verify(serde_json::json!({ "certify_id": "CERT_2" }))
    .await
    .unwrap();
  assert_eq!(verify.certify_url.as_deref(), Some("https://face.example.com/h5"));

  let certify_query = client
    .face_certify_query(&query(&[("certify_id", "CERT_2")]))
    .await
    .unwrap();
  assert_eq!(certify_query.passed.as_deref(), Some("T"));

  let source = client
    .face_source_certify(serde_json::json!({
      "outer_biz_no": "OUT_3",
      "cert_type": "IDENTITY_CARD",
      "cert_no": "110101199001011234",
      "cert_name": "张三"
    }))
    .await
    .unwrap();
  assert_eq!(source.certify_no.as_deref(), Some("CERT_NO_1"));
  assert_eq!(source.passed.as_deref(), Some("T"));

  let check_init = client
    .face_check_initialize(serde_json::json!({
      "outer_order_no": "OUT_4",
      "biz_code": "LIVENESS"
    }))
    .await
    .unwrap();
  assert_eq!(
    check_init.web_url.as_deref(),
    Some("https://liveness.example.com/1")
  );

  let check_query = client
    .face_check_query(&query(&[("certify_id", "CERT_3")]))
    .await
    .unwrap();
  assert_eq!(check_query.certify_state.as_deref(), Some("PASS"));
  assert_eq!(check_query.meta_info.as_ref().unwrap().device_type, "MOBILE");

  let two_meta = client
    .id_card_two_meta_check(serde_json::json!({
      "outer_biz_no": "OUT_5",
      "cert_name": "张三",
      "cert_no": "110101199001011234",
      "cert_type": "IDENTITY_CARD"
    }))
    .await
    .unwrap();
  assert_eq!(two_meta.r#match.as_deref(), Some("T"));

  let bank = client
    .bank_card_check(serde_json::json!({
      "outer_biz_no": "OUT_6",
      "product_type": "BANK_CARD_CHECK",
      "cert_name": "张三",
      "bankcard_no": "6222020000000000000"
    }))
    .await
    .unwrap();
  assert_eq!(bank.r#match.as_deref(), Some("T"));

  let mobile_simple = client
    .mobile_three_meta_simple_check(serde_json::json!({
      "outer_biz_no": "OUT_7",
      "cert_name": "张三",
      "cert_no": "110101199001011234",
      "phone": "13800000000"
    }))
    .await
    .unwrap();
  assert_eq!(mobile_simple.isp.as_deref(), Some("CMCC"));

  let mobile_detail = client
    .mobile_three_meta_detail_check(serde_json::json!({
      "outer_biz_no": "OUT_8",
      "cert_name": "张三",
      "cert_no": "110101199001011234",
      "phone": "13800000000"
    }))
    .await
    .unwrap();
  assert_eq!(mobile_detail.certify_id.as_deref(), Some("MOB_2"));

  let ocr = client
    .ocr_server_detect(serde_json::json!({
      "ocr_type": "ID_CARD",
      "outer_order_no": "OUT_9",
      "image_content": "BASE64IMG"
    }))
    .await
    .unwrap();
  assert_eq!(ocr.certify_id.as_deref(), Some("OCR_1"));
  assert!(ocr.ocr_data.as_deref().unwrap().contains("张三"));

  let ocr_mobile = client
    .ocr_mobile_initialize(serde_json::json!({
      "biz_code": "ID_CARD",
      "outer_order_no": "OUT_10"
    }))
    .await
    .unwrap();
  assert_eq!(ocr_mobile.certify_id.as_deref(), Some("OCR_2"));

  let preorder = client
    .zmgo_preorder_create(serde_json::json!({
      "partner_id": "2088100000000001",
      "template_id": "TPL_1",
      "out_request_no": "PRE_1",
      "biz_time": "2024-01-01 00:00:00"
    }))
    .await
    .unwrap();
  assert_eq!(preorder.order_str.as_deref(), Some("alipays://zmgo/preorder"));

  let cumulate = client
    .zmgo_cumulate_sync(serde_json::json!({
      "agreement_id": "ZMGO_AGREE_1",
      "provider_pid": "2088100000000001",
      "out_biz_no": "OUT_1",
      "biz_time": "2024-01-01 00:00:00",
      "biz_action": "TRADE",
      "sub_biz_action": "PAY",
      "data_type": "AMOUNT"
    }))
    .await
    .unwrap();
  assert_eq!(cumulate.agreement_id.as_deref(), Some("ZMGO_AGREE_1"));

  let cumulate_query = client
    .zmgo_cumulate_query(&query(&[
      ("agreement_id", "ZMGO_AGREE_1"),
      ("provider_pid", "2088100000000001"),
    ]))
    .await
    .unwrap();
  assert_eq!(cumulate_query.aggr_amount, 10_000);
  assert_eq!(cumulate_query.aggr_times, 5);

  let settle = client
    .zmgo_settle_apply(serde_json::json!({
      "agreement_id": "ZMGO_AGREE_1",
      "partner_id": "2088100000000001",
      "out_request_no": "SETTLE_1",
      "withhold_plan_no": "PLAN_1",
      "pay_amount": "100.00"
    }))
    .await
    .unwrap();
  assert_eq!(settle.settle_status.as_deref(), Some("SUCCESS"));

  let refund = client
    .zmgo_settle_refund(serde_json::json!({
      "agreement_id": "ZMGO_AGREE_1",
      "partner_id": "2088100000000001",
      "refund_amount": "10.00",
      "out_request_no": "REFUND_1"
    }))
    .await
    .unwrap();
  assert_eq!(refund.refund_opt_no.as_deref(), Some("OPT_1"));
  assert!(!refund.retry);

  let agreement = client
    .zmgo_agreement_query(&query(&[("agreement_id", "ZMGO_AGREE_1")]))
    .await
    .unwrap();
  assert_eq!(agreement.agreement_status.as_deref(), Some("NORMAL"));

  let unsign = client
    .zmgo_agreement_unsign(serde_json::json!({
      "agreement_id": "ZMGO_AGREE_1",
      "partner_id": "2088100000000001"
    }))
    .await
    .unwrap();
  assert_eq!(unsign.withhold_plan_no.as_deref(), Some("PLAN_1"));

  let template = client
    .zmgo_template_create(serde_json::json!({
      "basic_config": { "template_name": "模板A" },
      "right_config": { "custom_benefit_desc": "权益" },
      "open_config": { "freeze_amount": "100.00" },
      "settlement_config": { "settlement_type": "CYCLE" }
    }))
    .await
    .unwrap();
  assert_eq!(template.template_no.as_deref(), Some("TPL_1"));

  let template_query = client
    .zmgo_template_query(&query(&[
      ("partner_id", "2088100000000001"),
      ("template_no", "TPL_1"),
    ]))
    .await
    .unwrap();
  let basic = template_query.basic_config.as_ref().unwrap();
  assert_eq!(basic.template_name, "模板A");
  assert_eq!(
    template_query
      .obligation_config
      .as_ref()
      .unwrap()
      .obligation_amount,
    100.0
  );
  assert_eq!(
    template_query
      .settlement_config
      .as_ref()
      .unwrap()
      .cycle_flex_withhold_config
      .as_ref()
      .unwrap()
      .cycle_flex_withhold_total_period_count,
    12
  );
  assert_eq!(template_query.quit_config.as_ref().unwrap().quit_desc, "退出");

  let captured = captured.lock().unwrap();
  let seen: Vec<(&str, &str)> = captured
    .iter()
    .map(|c| (c.method.as_str(), c.path_and_query.as_str()))
    .collect();
  assert_eq!(
    seen,
    vec![
      (
        "POST",
        "/v3/datadigital/fincloud/generalsaas/face/verification/initialize"
      ),
      (
        "GET",
        "/v3/datadigital/fincloud/generalsaas/face/verification/query?certify_id=CERT_1"
      ),
      (
        "POST",
        "/v3/datadigital/fincloud/generalsaas/face/certify/initialize"
      ),
      ("POST", "/v3/datadigital/fincloud/generalsaas/face/certify/verify"),
      (
        "GET",
        "/v3/datadigital/fincloud/generalsaas/face/certify/query?certify_id=CERT_2"
      ),
      ("POST", "/v3/datadigital/fincloud/generalsaas/face/source/certify"),
      (
        "POST",
        "/v3/datadigital/fincloud/generalsaas/face/check/initialize"
      ),
      (
        "GET",
        "/v3/datadigital/fincloud/generalsaas/face/check/query?certify_id=CERT_3"
      ),
      ("POST", "/v3/datadigital/fincloud/generalsaas/twometa/check"),
      ("POST", "/v3/datadigital/fincloud/generalsaas/bankcard/check"),
      (
        "POST",
        "/v3/datadigital/fincloud/generalsaas/mobilethreemeta/simple/check"
      ),
      (
        "POST",
        "/v3/datadigital/fincloud/generalsaas/mobilethreemeta/detail/check"
      ),
      ("POST", "/v3/datadigital/fincloud/generalsaas/ocr/server/detect"),
      (
        "POST",
        "/v3/datadigital/fincloud/generalsaas/ocr/mobile/initialize"
      ),
      ("PUT", "/v3/zhima/credit/pe/zmgo/preorder/create"),
      ("POST", "/v3/zhima/merchant/zmgo/cumulate/sync"),
      (
        "GET",
        "/v3/zhima/merchant/zmgo/cumulate/query?agreement_id=ZMGO_AGREE_1&provider_pid=2088100000000001"
      ),
      ("POST", "/v3/zhima/credit/pe/zmgo/settle/apply"),
      ("POST", "/v3/zhima/credit/pe/zmgo/settle/refund"),
      (
        "GET",
        "/v3/zhima/credit/pe/zmgo/agreement/query?agreement_id=ZMGO_AGREE_1"
      ),
      ("POST", "/v3/zhima/credit/pe/zmgo/agreement/unsign"),
      ("POST", "/v3/zhima/merchant/zmgo/template/create"),
      (
        "GET",
        "/v3/zhima/merchant/zmgo/template/query?partner_id=2088100000000001&template_no=TPL_1"
      ),
    ]
  );
}

#[tokio::test]
async fn ad_v3_endpoints() {
  let (state, captured) = state_for(&[
    r"{}",
    r#"{"data_list":[{"data_id":"D1","biz_date":"2024-01-01","impression":1000,"click":50,"cost":1200,"plan_name":"计划A","plan_id":"PLAN_1","group_name":"单元A","group_id":"GROUP_1","order_name":"订单A","order_id":"ORDER_1","creative_name":"创意A","market_target_name":"目标","scene_name":"场景","principal_alipay_account":"a@alipay.com","principal_name":"商家A","conversion_data_list":[{"conversion_type":"PAY","conversion_type_name":"支付","conversion_result":"3"}]}],"total":1}"#,
    r#"{"page_no":1,"page_size":10,"total":1,"list":[{"id":1001,"type":"LANDING","name":"推广页A","gmt_create":"2024-01-01 00:00:00","property_list":[{"key":"k","name":"名称","type":"TEXT"}]}]}"#,
    r#"{"conversion_id":"CONV_1","page_no":1,"page_size":10,"total":1,"list":[{"biz_no":"BIZ_1","property_list":[{"key":"phone","name":"手机","value":"13800000000","type":"TEXT"}],"encrypt_uid":"ENC_UID"}]}"#,
    r#"{"task_status":"FINISHED","task_result":"SUCCESS","task_reward_amount":"100"}"#,
    r#"{"data_list":[{"biz_date":"2024-01-01","principal_name":"商家A","alipay_account":"a@alipay.com","sell_mode_name":"CPC","scene_type_name":"SEARCH","cut_amount_format":"10.00","cash_amount_format":"5.00","credit_amount_format":"3.00","red_packet_amount_format":"1.00","rebate_red_packet_amount_format":"1.00"}],"total":1}"#,
    r#"{"item_id":"ITEM_1","out_item_id":"OUT_ITEM_1"}"#,
    r#"{"item_id":"ITEM_1","out_item_id":"OUT_ITEM_1","landing":{"landing_id":"LANDING_1","landing_name":"落地页","landing_url":"https://landing.example.com","landing_type":"H5","pic_info_list":["https://img.example.com/1.png"],"landing_act":[{"key":"action","value":"buy"}],"product_videos":[{"url":"https://video.example.com/1.mp4","width":1080,"height":1920}]}}"#,
    r#"{"data_list":[{"data_id":"D1","biz_date":"2024-01-01","impression":1000,"click":50,"cost":1200,"plan_name":"计划A","principal_name":"商家A","principal_pid":"2088100000000001","cost_format":"12.00","cpm":"12.00","click_rate":"0.05","cpc":"0.24","conv_result":"3","cvr":"0.06","avg_conv_cost":"4.00","agent_name":"代理A","agent_alipay_account":"agent@alipay.com","conversion_data_list":[{"conversion_type":"PAY","conversion_type_name":"支付","conversion_result":"3"}]}],"total":1}"#,
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  client
    .ad_conversion_upload(serde_json::json!({
      "biz_token": "TOKEN_1",
      "conversion_data_list": [{ "conversion_type": "PAY", "conversion_time": "2024-01-01 00:00:00" }]
    }))
    .await
    .unwrap();

  let report = client
    .ad_reportdata_query(serde_json::json!({
      "biz_token": "TOKEN_1",
      "alipay_pid": "2088100000000001",
      "query_type": "SUMMARY",
      "ad_level": "PLAN",
      "start_date": "2024-01-01",
      "end_date": "2024-01-02",
      "principal_tag": "TAG_1"
    }))
    .await
    .unwrap();
  assert_eq!(report.total, 1);
  assert_eq!(report.data_list[0].impression, 1000);
  assert_eq!(report.data_list[0].conversion_data_list[0].conversion_type, "PAY");

  let pages = client
    .ad_promotepage_batchquery(&query(&[
      ("biz_token", "TOKEN_1"),
      ("page_no", "1"),
      ("page_size", "10"),
      ("principal_tag", "TAG_1"),
    ]))
    .await
    .unwrap();
  assert_eq!(pages.total, 1);
  assert_eq!(pages.list[0].id, 1001);
  assert_eq!(pages.list[0].property_list[0].key, "k");

  let leads = client
    .ad_promotepage_download(&query(&[
      ("biz_token", "TOKEN_1"),
      ("end_date", "2024-01-02"),
      ("page_no", "1"),
      ("page_size", "10"),
      ("principal_tag", "TAG_1"),
      ("promote_page_id", "1001"),
      ("start_date", "2024-01-01"),
    ]))
    .await
    .unwrap();
  assert_eq!(leads.conversion_id.as_deref(), Some("CONV_1"));
  assert_eq!(leads.list[0].property_list[0].value, "13800000000");

  let task = client
    .xlight_task_query(serde_json::json!({ "biz_id": "TASK_1" }))
    .await
    .unwrap();
  assert_eq!(task.task_status.as_deref(), Some("FINISHED"));
  assert_eq!(task.task_reward_amount.as_deref(), Some("100"));

  let consume = client
    .ad_consumehistory_query(serde_json::json!({
      "biz_token": "TOKEN_1",
      "alipay_pid": "2088100000000001",
      "start_date": "2024-01-01",
      "end_date": "2024-01-02",
      "group_condition": "DAY",
      "biz_scene": "AD",
      "current": 1
    }))
    .await
    .unwrap();
  assert_eq!(consume.total, 1);
  assert_eq!(consume.data_list[0].cash_amount_format, "5.00");

  let landing = client
    .product_landinginfo_create_or_modify(serde_json::json!({
      "item_id": "ITEM_1",
      "out_item_id": "OUT_ITEM_1",
      "landing": { "landing_url": "https://landing.example.com" }
    }))
    .await
    .unwrap();
  assert_eq!(landing.item_id.as_deref(), Some("ITEM_1"));

  let landing_query = client
    .product_landinginfo_query(serde_json::json!({
      "item_id": "ITEM_1",
      "out_item_id": "OUT_ITEM_1"
    }))
    .await
    .unwrap();
  let info = landing_query.landing.as_ref().unwrap();
  assert_eq!(info.landing_url, "https://landing.example.com");
  assert_eq!(info.pic_info_list.len(), 1);

  let agent = client
    .ad_agentreportdata_query(serde_json::json!({
      "biz_token": "TOKEN_1",
      "alipay_pid": "2088100000000001",
      "principal_tag": "TAG_1",
      "query_type": "SUMMARY",
      "start_date": "2024-01-01",
      "end_date": "2024-01-02"
    }))
    .await
    .unwrap();
  assert_eq!(agent.total, 1);
  assert_eq!(agent.data_list[0].agent_name, "代理A");
  assert_eq!(agent.data_list[0].cpm, "12.00");

  let captured = captured.lock().unwrap();
  let seen: Vec<(&str, &str)> = captured
    .iter()
    .map(|c| (c.method.as_str(), c.path_and_query.as_str()))
    .collect();
  assert_eq!(
    seen,
    vec![
      ("POST", "/v3/alipay/data/dataservice/ad/conversion/upload"),
      ("POST", "/v3/alipay/data/dataservice/ad/reportdata/query"),
      (
        "GET",
        "/v3/alipay/data/dataservice/ad/promotepage/batchquery?biz_token=TOKEN_1&page_no=1&page_size=10&principal_tag=TAG_1"
      ),
      (
        "GET",
        "/v3/alipay/data/dataservice/ad/promotepage/download?biz_token=TOKEN_1&end_date=2024-01-02&page_no=1&page_size=10&principal_tag=TAG_1&promote_page_id=1001&start_date=2024-01-01"
      ),
      ("POST", "/v3/alipay/data/dataservice/xlight/task/query"),
      ("POST", "/v3/alipay/data/dataservice/ad/consumehistory/query"),
      (
        "POST",
        "/v3/alipay/data/dataservice/product/landinginfo/createormodify"
      ),
      ("POST", "/v3/alipay/data/dataservice/product/landinginfo/query"),
      ("POST", "/v3/alipay/data/dataservice/ad/agentreportdata/query"),
    ]
  );
}

#[tokio::test]
async fn ant_merchant_v3_and_mini_app() {
  let (state, captured) = state_for(&[
    r#"{"order_id":"ORDER_1","exist_shop_id":"SHOP_1"}"#,
    r#"{"shop_id":"SHOP_1","business_address":{"city_code":"310100","district_code":"310101","address":"人民路1号","province_code":"310000"},"shop_category":"FOOD","store_id":"STORE_1","shop_type":"DIRECT","ip_role_id":"2088100000000001","shop_name":"门店A","contact_phone":"021-12345678","contact_mobile":"13800000000","out_door_images":["IMG_1"],"alipay_poiid":"POI_1","new_shop_category":"201","shop_info_status":"AUDITED","shop_recommend_info":{"recommend":"true"}}"#,
    r#"{"order_id":"ORDER_2"}"#,
    r"{}",
    r#"{"ip_role_id":["2088100000000001"],"merchant_name":"商户A","status":"SUCCESS","apply_time":"2024-01-01 00:00:00","ext_info":"{}"}"#,
    r#"{"shop_infos":[{"shop_id":"SHOP_1","business_address":{"city_code":"310100","district_code":"310101","address":"人民路1号","province_code":"310000"},"shop_category":"FOOD","new_shop_category":"201","store_id":"STORE_1","shop_type":"DIRECT","shop_name":"门店A","shop_status":"OPEN","shop_info_status":"AUDITED","business_time":[{"week_day":1,"open_time":"09:00","close_time":"18:00"}]}],"total_pages":1,"alipay_poiid":"POI_1"}"#,
    r#"{"image_id":"IMG_1"}"#,
    r#"{"mcc_info_list":[{"mcc_level_1":"5812","mcc_level_1_name":"餐饮","mcc_level_2":"581201","mcc_level_2_name":"中餐","is_special":false,"special_qual_required":true,"mcc_requirements":"需食品经营许可证"}]}"#,
    // receipt account save + 7 version lifecycle operations
    r"{}",
    r"{}",
    r"{}",
    r"{}",
    r"{}",
    r"{}",
    r"{}",
    r"{}",
    r#"{"speed_up":"true","speed_up_memo":"加急"}"#,
    r#"{"build_status":"SUCCESS","need_rotation":"false","create_status":"SUCCESS","version_created":"1.0.0"}"#,
    r#"{"template_usage_info_list":[{"mini_app_id":"2021000000000002","app_version":"1.0.0"}]}"#,
    r#"{"need_rotation":"false","create_status":"SUCCESS"}"#,
    r#"{"app_version":"1.0.0","app_name":"小程序A","status":"AUDITED","base_audit":"T","promote_audit":"T","can_release":"true","screen_shot_list":["https://img.example.com/1.png"]}"#,
    r#"{"app_version_infos":[{"bundle_id":"com.example.app","app_version":"1.0.0","version_description":"首个版本","version_status":"AUDITED","create_time":"2024-01-01 00:00:00","base_audit":"T","promote_audit":"T","can_release":"true"}],"app_versions":["1.0.0"]}"#,
    r"{}",
    r#"{"status":"SUCCESS","exp_qr_code_url":"https://qr.alipay.com/exp","exp_schema_url":"alipays://exp"}"#,
    r"{}",
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .ant_merchant_shop_create(serde_json::json!({
      "business_address": { "city_code": "310100", "district_code": "310101", "address": "人民路1号", "province_code": "310000" },
      "shop_category": "FOOD",
      "shop_type": "DIRECT",
      "ip_role_id": "2088100000000001",
      "shop_name": "门店A",
      "contact_phone": "021-12345678"
    }))
    .await
    .unwrap();
  assert_eq!(created.order_id.as_deref(), Some("ORDER_1"));
  assert_eq!(created.exist_shop_id.as_deref(), Some("SHOP_1"));

  let shop = client
    .ant_merchant_shop_query(&query(&[("shop_id", "SHOP_1")]))
    .await
    .unwrap();
  assert_eq!(shop.shop_name, "门店A");
  assert_eq!(shop.business_address.as_ref().unwrap().city_code, "310100");
  assert_eq!(shop.shop_recommend_info.as_ref().unwrap()["recommend"], "true");

  let modified = client
    .ant_merchant_shop_modify(serde_json::json!({
      "shop_id": "SHOP_1",
      "shop_name": "门店B",
      "contact_mobile": "13800000000"
    }))
    .await
    .unwrap();
  assert_eq!(modified.order_id.as_deref(), Some("ORDER_2"));

  client
    .ant_merchant_shop_close(serde_json::json!({ "shop_id": "SHOP_1" }))
    .await
    .unwrap();

  let order = client
    .ant_merchant_order_query("ORDER_1", &query(&[]))
    .await
    .unwrap();
  assert_eq!(order.status, "SUCCESS");
  assert_eq!(order.ip_role_id, vec!["2088100000000001".to_string()]);

  let page = client
    .ant_merchant_shop_page_query(&query(&[
      ("ip_role_id", "2088100000000001"),
      ("page_num", "1"),
      ("page_size", "10"),
    ]))
    .await
    .unwrap();
  assert_eq!(page.total_pages, 1);
  assert_eq!(page.shop_infos[0].business_time[0].open_time, "09:00");

  let image = client
    .ant_merchant_expand_indirect_image_upload(
      serde_json::json!({ "image_type": "png" }),
      "logo.png",
      "image/png",
      b"PNGDATA",
    )
    .await
    .unwrap();
  assert_eq!(image.image_id.as_deref(), Some("IMG_1"));

  let mcc = client
    .ant_merchant_expand_mcc_query(&query(&[("mcc_level_1", "5812")]))
    .await
    .unwrap();
  assert_eq!(mcc.mcc_info_list[0].mcc_level_2_name, "中餐");

  client
    .ant_merchant_expand_shop_receipt_account_save(serde_json::json!({
      "shop_id": "SHOP_1",
      "receipt_account_id": "2088100000000003"
    }))
    .await
    .unwrap();

  client
    .open_mini_version_audited_cancel(serde_json::json!({ "app_version": "1.0.0" }))
    .await
    .unwrap();
  client
    .open_mini_version_gray_online(serde_json::json!({
      "app_version": "1.0.0",
      "gray_strategy": "CITY"
    }))
    .await
    .unwrap();
  client
    .open_mini_version_gray_cancel(serde_json::json!({ "app_version": "1.0.0" }))
    .await
    .unwrap();
  client
    .open_mini_version_online(serde_json::json!({ "app_version": "1.0.0" }))
    .await
    .unwrap();
  client
    .open_mini_version_offline(serde_json::json!({ "app_version": "1.0.0" }))
    .await
    .unwrap();
  client
    .open_mini_version_rollback(serde_json::json!({ "app_version": "1.0.0" }))
    .await
    .unwrap();
  client
    .open_mini_version_delete(serde_json::json!({ "app_version": "1.0.0" }))
    .await
    .unwrap();

  let audit = client
    .open_mini_version_audit_apply(
      serde_json::json!({ "app_version": "1.0.0", "version_desc": "首个版本" }),
      &[
        MiniAppUploadFile::new("app_logo", "logo.png", "image/png", b"LOGO"),
        MiniAppUploadFile::new("first_screen_shot", "shot.png", "image/png", b"SHOT"),
      ],
    )
    .await
    .unwrap();
  assert_eq!(audit.speed_up.as_deref(), Some("true"));

  let upload = client
    .open_mini_version_upload(serde_json::json!({
      "template_id": "TPL_1",
      "app_version": "1.0.0"
    }))
    .await
    .unwrap();
  assert_eq!(upload.version_created.as_deref(), Some("1.0.0"));

  let usage = client
    .open_mini_template_usage_query(&query(&[("template_id", "TPL_1")]))
    .await
    .unwrap();
  assert_eq!(usage.template_usage_info_list[0].mini_app_id, "2021000000000002");

  let build = client
    .open_mini_version_build_query(&query(&[("app_version", "1.0.0")]))
    .await
    .unwrap();
  assert_eq!(build.create_status.as_deref(), Some("SUCCESS"));

  let detail = client
    .open_mini_version_detail_query(&query(&[("app_version", "1.0.0")]))
    .await
    .unwrap();
  assert_eq!(detail.app_name.as_deref(), Some("小程序A"));
  assert_eq!(detail.can_release.as_deref(), Some("true"));

  let list = client
    .open_mini_version_list_query(&query(&[("bundle_id", "com.example.app")]))
    .await
    .unwrap();
  assert_eq!(list.app_version_infos[0].app_version, "1.0.0");
  assert_eq!(list.app_versions, vec!["1.0.0".to_string()]);

  client
    .open_mini_experience_create(serde_json::json!({
      "app_version": "1.0.0",
      "experience_qrcode_biz_type": "ALL"
    }))
    .await
    .unwrap();

  let experience = client
    .open_mini_experience_query(&query(&[("app_version", "1.0.0")]))
    .await
    .unwrap();
  assert_eq!(experience.status.as_deref(), Some("SUCCESS"));
  assert_eq!(
    experience.exp_qr_code_url.as_deref(),
    Some("https://qr.alipay.com/exp")
  );

  client
    .open_mini_experience_cancel(serde_json::json!({ "app_version": "1.0.0" }))
    .await
    .unwrap();

  let captured = captured.lock().unwrap();
  let seen: Vec<(&str, &str)> = captured
    .iter()
    .map(|c| (c.method.as_str(), c.path_and_query.as_str()))
    .collect();
  assert_eq!(
    seen,
    vec![
      ("POST", "/v3/ant/merchant/shop"),
      ("GET", "/v3/ant/merchant/shop?shop_id=SHOP_1"),
      ("PATCH", "/v3/ant/merchant/shop"),
      ("PATCH", "/v3/ant/merchant/shop/close"),
      ("GET", "/v3/ant/merchant/order/ORDER_1"),
      (
        "GET",
        "/v3/ant/merchant/shop/pagequery?ip_role_id=2088100000000001&page_num=1&page_size=10"
      ),
      ("POST", "/v3/ant/merchant/indirect/image"),
      ("GET", "/v3/ant/merchant/mcc/query?mcc_level_1=5812"),
      ("POST", "/v3/ant/merchant/expand/shop/receiptaccount/save"),
      ("POST", "/v3/alipay/open/mini/version/audited/cancel"),
      ("POST", "/v3/alipay/open/mini/version/gray/online"),
      ("POST", "/v3/alipay/open/mini/version/gray/cancel"),
      ("POST", "/v3/alipay/open/mini/version/online"),
      ("POST", "/v3/alipay/open/mini/version/offline"),
      ("POST", "/v3/alipay/open/mini/version/rollback"),
      ("POST", "/v3/alipay/open/mini/version/delete"),
      ("POST", "/v3/alipay/open/mini/version/audit/apply"),
      ("POST", "/v3/alipay/open/mini/version/upload"),
      (
        "GET",
        "/v3/alipay/open/mini/template/usage/query?template_id=TPL_1"
      ),
      (
        "GET",
        "/v3/alipay/open/mini/version/build/query?app_version=1.0.0"
      ),
      (
        "GET",
        "/v3/alipay/open/mini/version/detail/query?app_version=1.0.0"
      ),
      (
        "GET",
        "/v3/alipay/open/mini/version/list/query?bundle_id=com.example.app"
      ),
      ("POST", "/v3/alipay/open/mini/experience/create"),
      ("GET", "/v3/alipay/open/mini/experience/query?app_version=1.0.0"),
      ("POST", "/v3/alipay/open/mini/experience/cancel"),
    ]
  );
  let upload_req = &captured[6];
  assert!(
    upload_req
      .content_type
      .starts_with("multipart/form-data; boundary=")
  );
  assert!(upload_req.body.contains("name=\"data\""));
  assert!(
    upload_req
      .body
      .contains("name=\"image_content\"; filename=\"logo.png\"")
  );
  assert!(upload_req.body.contains("PNGDATA"));
  let audit_req = &captured[16];
  assert!(
    audit_req
      .body
      .contains("name=\"app_logo\"; filename=\"logo.png\"")
  );
  assert!(audit_req.body.contains("LOGO"));
  assert!(
    audit_req
      .body
      .contains("name=\"first_screen_shot\"; filename=\"shot.png\"")
  );
  assert!(audit_req.body.contains("SHOT"));
}

#[tokio::test]
async fn qipan_v3_endpoints() {
  let (state, captured) = state_for(&[
    r#"{"crowd_code":"CROWD_1"}"#,
    r"{}",
    r"{}",
    r#"{"operation_tag_list":[{"tag_code":"TAG_1","tag_name":"消费能力","tag_desc":"标签"}]}"#,
    r#"{"operation_tag":{"tag_code":"TAG_1","tag_name":"消费能力","tag_desc":"标签","operation_option_list":[{"option_code":"OPT_1","option_name":"等级","option_data_type":"ENUM","option_list":[{"id":1,"value":"1","text":"高","desc":"高消费","parent_id":"0","parent_value":"0"}]}]}}"#,
    r#"{"total_number":"1","crowd_list":[{"crowd_code":"CROWD_1","crowd_name":"人群A","crowd_desc":"描述","external_crowd_code":"EXT_1","status":"READY","processable":true,"apply_channel_list":["ALIPAY"],"crowd_size":"1000","hidden":false}]}"#,
    r#"{"crowd_info":{"crowd_code":"CROWD_1","crowd_name":"人群A","crowd_desc":"描述","external_crowd_code":"EXT_1","status":"READY","processable":true,"apply_channel_list":["ALIPAY"],"crowd_size":"1000","hidden":false}}"#,
    r"{}",
    r#"{"crowd_code":"CROWD_2"}"#,
    r#"{"crowd_code":"CROWD_3"}"#,
    r"{}",
    r"{}",
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .merchant_qipan_crowd_create(serde_json::json!({
      "crowd_name": "人群A",
      "external_crowd_code": "EXT_1",
      "user_list": [{ "user_id": "2088100000000002" }]
    }))
    .await
    .unwrap();
  assert_eq!(created.crowd_code.as_deref(), Some("CROWD_1"));

  client
    .merchant_qipan_crowd_user_add(serde_json::json!({
      "crowd_code": "CROWD_1",
      "user_list": [{ "user_id": "2088100000000003" }]
    }))
    .await
    .unwrap();

  client
    .merchant_qipan_crowd_user_delete(serde_json::json!({
      "crowd_code": "CROWD_1",
      "user_list": [{ "user_id": "2088100000000003" }]
    }))
    .await
    .unwrap();

  let tag_base = client.marketing_qipan_tag_base_batch_query().await.unwrap();
  assert_eq!(tag_base.operation_tag_list[0].tag_code, "TAG_1");

  let tag = client
    .marketing_qipan_tag_query(&query(&[("tag_code", "TAG_1")]))
    .await
    .unwrap();
  assert_eq!(
    tag.operation_tag.as_ref().unwrap().operation_option_list[0].option_list[0].text,
    "高"
  );

  let batch = client
    .marketing_qipan_crowd_batch_query(serde_json::json!({ "page_num": 1, "page_size": 10 }))
    .await
    .unwrap();
  assert_eq!(batch.total_number.as_deref(), Some("1"));
  assert_eq!(batch.crowd_list[0].crowd_code, "CROWD_1");

  let crowd = client
    .marketing_qipan_crowd_query(&query(&[("crowd_code", "CROWD_1")]))
    .await
    .unwrap();
  assert_eq!(crowd.crowd_info.as_ref().unwrap().crowd_size, "1000");

  client
    .marketing_qipan_crowd_modify(serde_json::json!({
      "crowd_code": "CROWD_1",
      "crowd_name": "人群A2"
    }))
    .await
    .unwrap();

  let spread = client
    .merchant_qipan_crowd_spread(serde_json::json!({
      "apply_channel_list": ["ALIPAY"],
      "spread_count": 1000,
      "crowd_name": "扩展人群",
      "seed_crowd_code": "CROWD_1",
      "is_include_seed": true
    }))
    .await
    .unwrap();
  assert_eq!(spread.crowd_code.as_deref(), Some("CROWD_2"));

  let grey = client
    .merchant_qipan_grey_black_crowd_create(serde_json::json!({
      "crowd_name": "灰黑产人群",
      "user_list": [{ "user_id": "2088100000000009" }]
    }))
    .await
    .unwrap();
  assert_eq!(grey.crowd_code.as_deref(), Some("CROWD_3"));

  client
    .merchant_qipan_grey_black_crowd_user_add(serde_json::json!({
      "crowd_code": "CROWD_3",
      "user_list": [{ "user_id": "2088100000000010" }]
    }))
    .await
    .unwrap();

  client
    .merchant_qipan_grey_black_crowd_user_delete(serde_json::json!({
      "crowd_code": "CROWD_3",
      "user_list": [{ "user_id": "2088100000000010" }]
    }))
    .await
    .unwrap();

  let captured = captured.lock().unwrap();
  let seen: Vec<(&str, &str)> = captured
    .iter()
    .map(|c| (c.method.as_str(), c.path_and_query.as_str()))
    .collect();
  assert_eq!(
    seen,
    vec![
      ("POST", "/v3/alipay/merchant/qipan/crowd/create"),
      ("POST", "/v3/alipay/merchant/qipan/crowduser/add"),
      ("POST", "/v3/alipay/merchant/qipan/crowduser/delete"),
      ("GET", "/v3/alipay/marketing/qipan/tagbase/query"),
      (
        "GET",
        "/v3/alipay/marketing/qipan/operationnode/query?tag_code=TAG_1"
      ),
      ("POST", "/v3/alipay/merchant/qipan/crowd/batchquery"),
      ("GET", "/v3/alipay/merchant/qipan/crowd/query?crowd_code=CROWD_1"),
      ("POST", "/v3/alipay/merchant/qipan/crowd/modify"),
      ("POST", "/v3/alipay/merchant/qipan/crowd/spread"),
      ("POST", "/v3/alipay/merchant/qipan/greyblackcrowd/create"),
      ("POST", "/v3/alipay/merchant/qipan/greyblackcrowduser/add"),
      ("POST", "/v3/alipay/merchant/qipan/greyblackcrowduser/delete"),
    ]
  );
}

#[tokio::test]
async fn v3_member_fund_face_ad_mini_qipan_validation() {
  let (state, captured) = state_for(&["{}"]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  assert!(client.system_oauth_token(serde_json::json!({})).await.is_err());
  assert!(
    client
      .user_certify_open_initialize(serde_json::json!({ "outer_order_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(client.user_certify_open_query(&query(&[])).await.is_err());
  assert!(client.user_info_share(serde_json::json!({})).await.is_err());
  assert!(client.user_auth_relationship_query(&query(&[])).await.is_err());
  assert!(
    client
      .user_del_oauth_detail_query(serde_json::json!({ "date": "2024-01-01" }))
      .await
      .is_err()
  );
  assert!(client.user_agreement_query(&query(&[])).await.is_err());
  assert!(
    client
      .user_agreement_unsign(serde_json::json!({ "alipay_user_id": "2088" }))
      .await
      .is_err()
  );
  assert!(
    client
      .user_agreement_unsign(serde_json::json!({ "agreement_no": "A1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .trade_relation_bind(serde_json::json!({ "out_request_no": "R1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .trade_relation_unbind(serde_json::json!({ "out_request_no": "R1" }))
      .await
      .is_err()
  );
  assert!(client.trade_royalty_rate_query(&query(&[])).await.is_err());
  assert!(client.trade_order_onsettle_query(&query(&[])).await.is_err());
  assert!(
    client
      .trade_order_info_sync(serde_json::json!({ "trade_no": "T1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .fund_auth_order_freeze(serde_json::json!({ "auth_code": "C1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .fund_auth_order_unfreeze(serde_json::json!({ "auth_no": "A1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .fund_auth_order_voucher_create(serde_json::json!({ "out_order_no": "O1" }))
      .await
      .is_err()
  );
  assert!(client.fund_account_query(&query(&[])).await.is_err());
  assert!(
    client
      .fund_account_query(&query(&[("account_type", "ALIPAY_BALANCE")]))
      .await
      .is_err()
  );
  assert!(client.fund_quota_query(&query(&[])).await.is_err());
  assert!(
    client
      .fund_trans_multistep_transfer(serde_json::json!({ "out_biz_no": "O1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .fund_trans_multistep_query(serde_json::json!({ "product_code": "P1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .fund_trans_refund(serde_json::json!({ "order_id": "O1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .face_verification_initialize(serde_json::json!({ "outer_order_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(client.face_verification_query(&query(&[])).await.is_err());
  assert!(
    client
      .face_certify_initialize(serde_json::json!({ "outer_order_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(client.face_certify_verify(serde_json::json!({})).await.is_err());
  assert!(client.face_certify_query(&query(&[])).await.is_err());
  assert!(
    client
      .face_source_certify(serde_json::json!({ "outer_biz_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .face_check_initialize(serde_json::json!({ "outer_order_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(client.face_check_query(&query(&[])).await.is_err());
  assert!(
    client
      .id_card_two_meta_check(serde_json::json!({ "outer_biz_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .bank_card_check(serde_json::json!({ "outer_biz_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .mobile_three_meta_simple_check(serde_json::json!({ "outer_biz_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .mobile_three_meta_detail_check(serde_json::json!({ "outer_biz_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .ocr_server_detect(serde_json::json!({ "ocr_type": "ID_CARD" }))
      .await
      .is_err()
  );
  assert!(
    client
      .ocr_mobile_initialize(serde_json::json!({ "biz_code": "ID_CARD" }))
      .await
      .is_err()
  );
  assert!(
    client
      .zmgo_preorder_create(serde_json::json!({ "partner_id": "P1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .zmgo_cumulate_sync(serde_json::json!({ "agreement_id": "A1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .zmgo_cumulate_query(&query(&[("agreement_id", "A1")]))
      .await
      .is_err()
  );
  assert!(
    client
      .zmgo_settle_apply(serde_json::json!({ "agreement_id": "A1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .zmgo_settle_refund(serde_json::json!({ "agreement_id": "A1" }))
      .await
      .is_err()
  );
  assert!(client.zmgo_agreement_query(&query(&[])).await.is_err());
  assert!(
    client
      .zmgo_agreement_unsign(serde_json::json!({ "agreement_id": "A1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .zmgo_template_create(serde_json::json!({ "basic_config": {} }))
      .await
      .is_err()
  );
  assert!(
    client
      .zmgo_template_query(&query(&[("template_no", "T1")]))
      .await
      .is_err()
  );
  assert!(
    client
      .ad_conversion_upload(serde_json::json!({ "biz_token": "T1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .ad_reportdata_query(serde_json::json!({ "biz_token": "T1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .ad_promotepage_batchquery(&query(&[("biz_token", "T1")]))
      .await
      .is_err()
  );
  assert!(
    client
      .ad_promotepage_download(&query(&[("biz_token", "T1")]))
      .await
      .is_err()
  );
  assert!(client.xlight_task_query(serde_json::json!({})).await.is_err());
  assert!(
    client
      .ad_consumehistory_query(serde_json::json!({ "biz_token": "T1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .product_landinginfo_create_or_modify(serde_json::json!({ "item_id": "I1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .product_landinginfo_query(serde_json::json!({ "item_id": "I1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .ad_agentreportdata_query(serde_json::json!({ "biz_token": "T1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .ant_merchant_shop_create(serde_json::json!({ "shop_name": "门店" }))
      .await
      .is_err()
  );
  assert!(
    client
      .ant_merchant_shop_create(serde_json::json!({
        "business_address": {},
        "shop_category": "FOOD",
        "shop_type": "DIRECT",
        "ip_role_id": "2088",
        "shop_name": "门店"
      }))
      .await
      .is_err()
  );
  assert!(
    client
      .ant_merchant_shop_modify(serde_json::json!({ "shop_id": "S1" }))
      .await
      .is_err()
  );
  assert!(client.ant_merchant_order_query("", &query(&[])).await.is_err());
  assert!(
    client
      .ant_merchant_shop_page_query(&query(&[("ip_role_id", "2088")]))
      .await
      .is_err()
  );
  assert!(
    client
      .ant_merchant_expand_indirect_image_upload(serde_json::json!({}), "a.png", "image/png", b"P")
      .await
      .is_err()
  );
  assert!(
    client
      .ant_merchant_expand_shop_receipt_account_save(serde_json::json!({ "shop_id": "S1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .open_mini_version_audited_cancel(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .open_mini_version_gray_online(serde_json::json!({ "app_version": "1.0.0" }))
      .await
      .is_err()
  );
  assert!(
    client
      .open_mini_version_gray_cancel(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .open_mini_version_offline(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .open_mini_version_rollback(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .open_mini_version_delete(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .open_mini_version_audit_apply(serde_json::json!({ "app_version": "1.0.0" }), &[])
      .await
      .is_err()
  );
  assert!(
    client
      .open_mini_version_upload(serde_json::json!({ "template_id": "TPL_1" }))
      .await
      .is_err()
  );
  assert!(client.open_mini_template_usage_query(&query(&[])).await.is_err());
  assert!(client.open_mini_version_build_query(&query(&[])).await.is_err());
  assert!(client.open_mini_version_detail_query(&query(&[])).await.is_err());
  assert!(client.open_mini_experience_query(&query(&[])).await.is_err());
  assert!(
    client
      .open_mini_experience_cancel(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .merchant_qipan_crowd_create(serde_json::json!({ "crowd_name": "人群A" }))
      .await
      .is_err()
  );
  assert!(
    client
      .merchant_qipan_crowd_user_add(serde_json::json!({ "crowd_code": "CROWD_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .merchant_qipan_crowd_user_delete(serde_json::json!({ "crowd_code": "CROWD_1" }))
      .await
      .is_err()
  );
  assert!(client.marketing_qipan_tag_query(&query(&[])).await.is_err());
  assert!(
    client
      .marketing_qipan_crowd_modify(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .merchant_qipan_crowd_spread(serde_json::json!({ "crowd_name": "扩展人群" }))
      .await
      .is_err()
  );
  assert!(
    client
      .merchant_qipan_grey_black_crowd_create(serde_json::json!({ "crowd_name": "灰黑产" }))
      .await
      .is_err()
  );
  assert!(
    client
      .merchant_qipan_grey_black_crowd_user_add(serde_json::json!({ "crowd_code": "CROWD_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .merchant_qipan_grey_black_crowd_user_delete(serde_json::json!({ "crowd_code": "CROWD_1" }))
      .await
      .is_err()
  );

  assert!(captured.lock().unwrap().is_empty());
}

#[tokio::test]
async fn v3_ereceipt_zoloz_and_zhima_payafteruse() {
  let (state, captured) = state_for(&[
    r#"{"file_id":"FILE_1"}"#,
    r#"{"status":"SUCCESS","download_url":"https://bill.example.com/FILE_1.pdf","error_message":""}"#,
    r#"{"ret_code_sub":"SUCCESS","ret_message_sub":"ok","zim_id":"ZIM_1","zim_init_client_data":"CLIENT_DATA"}"#,
    r#"{"uid":"2088100000000001","open_id":"OPEN_1","uid_tel_pair_list":[{"user_id":"2088100000000001","open_id":"OPEN_1"}],"age_check_result":"ADULT","cert_no":"110101199001011234","cert_name":"张三","face_id":"FACE_1"}"#,
    r#"{"agreement_status":"NORMAL","alipay_user_id":"2088100000000001","biz_time":"2024-01-01 00:00:00","credit_agreement_id":"AGREE_1","ext_info":"{}","open_id":"OPEN_1","out_agreement_no":"OUT_AGREE_1"}"#,
    r#"{"credit_agreement_id":"AGREE_1","deduct_agreement_no":"DEDUCT_1","out_agreement_no":"OUT_AGREE_2"}"#,
    r#"{"credit_biz_order_id":"CBO_1","out_order_no":"OUT_1"}"#,
    r#"{"create_time":"2024-01-01 00:00:00","credit_agreement_id":"AGREE_1","credit_biz_order_id":"CBO_1","order_status":"INIT","product_code":"PAY_AFTER_USE","total_amount":"100.00","total_credit_pay_amount":"100.00","trade_no":"2024010122001","zm_service_id":"SVC_1"}"#,
    r#"{"credit_biz_order_id":"CBO_1","order_status":"FINISHED","out_request_no":"REQ_1"}"#,
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let apply = client
    .data_bill_ereceipt_apply(serde_json::json!({
      "type": "TRADE",
      "key": "2024010122001"
    }))
    .await
    .unwrap();
  assert_eq!(apply.file_id.as_deref(), Some("FILE_1"));

  let ereceipt = client
    .data_bill_ereceipt_query(&query(&[("file_id", "FILE_1")]))
    .await
    .unwrap();
  assert_eq!(ereceipt.status.as_deref(), Some("SUCCESS"));
  assert_eq!(
    ereceipt.download_url.as_deref(),
    Some("https://bill.example.com/FILE_1.pdf")
  );

  let smile = client
    .zoloz_authentication_smilepay_initialize(serde_json::json!({
      "biz_id": "BIZ_1",
      "scene": "pay"
    }))
    .await
    .unwrap();
  assert_eq!(smile.zim_id.as_deref(), Some("ZIM_1"));
  assert_eq!(smile.zim_init_client_data.as_deref(), Some("CLIENT_DATA"));

  let ftoken = client
    .zoloz_authentication_customer_ftoken_query(serde_json::json!({
      "ftoken": "FTOKEN_1",
      "biz_type": "PAY"
    }))
    .await
    .unwrap();
  assert_eq!(ftoken.uid.as_deref(), Some("2088100000000001"));
  assert_eq!(ftoken.uid_tel_pair_list.len(), 1);
  assert_eq!(ftoken.face_id.as_deref(), Some("FACE_1"));

  let agreement = client
    .zhima_credit_pay_after_use_agreement_query(&query(&[("credit_agreement_id", "AGREE_1")]))
    .await
    .unwrap();
  assert_eq!(agreement.agreement_status.as_deref(), Some("NORMAL"));
  assert_eq!(agreement.out_agreement_no.as_deref(), Some("OUT_AGREE_1"));

  let transfer = client
    .zhima_credit_pay_after_use_agreement_transfer(serde_json::json!({
      "credit_agreement_id": "AGREE_1",
      "out_agreement_no": "OUT_AGREE_2",
      "operation_type": "TRANSFER"
    }))
    .await
    .unwrap();
  assert_eq!(transfer.deduct_agreement_no.as_deref(), Some("DEDUCT_1"));

  let order = client
    .zhima_credit_pay_after_use_credit_biz_order(serde_json::json!({
      "out_order_no": "OUT_1",
      "order_amount": "100.00",
      "subject": "先享后付订单",
      "credit_agreement_id": "AGREE_1"
    }))
    .await
    .unwrap();
  assert_eq!(order.credit_biz_order_id.as_deref(), Some("CBO_1"));

  let order_query = client
    .zhima_credit_pay_after_use_credit_biz_order_query(&query(&[("credit_biz_order_id", "CBO_1")]))
    .await
    .unwrap();
  assert_eq!(order_query.order_status.as_deref(), Some("INIT"));
  assert_eq!(order_query.total_credit_pay_amount.as_deref(), Some("100.00"));

  let finish = client
    .zhima_credit_pay_after_use_credit_biz_order_finish(serde_json::json!({
      "credit_biz_order_id": "CBO_1",
      "is_fulfilled": "true",
      "out_request_no": "REQ_1"
    }))
    .await
    .unwrap();
  assert_eq!(finish.order_status.as_deref(), Some("FINISHED"));

  let captured = captured.lock().unwrap();
  let seen: Vec<(&str, &str)> = captured
    .iter()
    .map(|c| (c.method.as_str(), c.path_and_query.as_str()))
    .collect();
  assert_eq!(
    seen,
    vec![
      ("POST", "/v3/alipay/data/bill/ereceipt/apply"),
      ("GET", "/v3/alipay/data/bill/ereceipt/query?file_id=FILE_1"),
      ("POST", "/v3/zoloz/authentication/smilepay/initialize"),
      ("POST", "/v3/zoloz/authentication/customer/ftoken/query"),
      (
        "GET",
        "/v3/zhima/credit/payafteruse/creditagreement/query?credit_agreement_id=AGREE_1"
      ),
      ("POST", "/v3/zhima/credit/payafteruse/creditagreement/transfer"),
      ("POST", "/v3/zhima/credit/payafteruse/creditbizorder/order"),
      (
        "GET",
        "/v3/zhima/credit/payafteruse/creditbizorder/query?credit_biz_order_id=CBO_1"
      ),
      ("POST", "/v3/zhima/credit/payafteruse/creditbizorder/finish"),
    ]
  );
}

#[tokio::test]
async fn v3_app_auth_aes_mini_qrcode_baseinfo_and_tips() {
  let (state, captured) = state_for(&[
    r#"{"app_auth_token":"APP_TOKEN_1","app_refresh_token":"REFRESH_1","auth_app_id":"2021000000000002","expires_in":"31536000","re_expires_in":"31536000","user_id":"2088100000000001","tokens":[{"app_auth_token":"APP_TOKEN_1","app_refresh_token":"REFRESH_1","auth_app_id":"2021000000000002","expires_in":"31536000","re_expires_in":"31536000","user_id":"2088100000000001"}]}"#,
    r#"{"auth_app_id":"2021000000000002","auth_end":"2025-01-01 00:00:00","auth_methods":["alipay.trade.query"],"auth_start":"2024-01-01 00:00:00","expires_in":31536000,"is_by_app_auth":true,"status":"valid","user_id":"2088100000000001"}"#,
    r#"{"aes_key":"AES_KEY_1"}"#,
    r#"{"aes_key":"AES_KEY_2"}"#,
    r#"{"route_group":"GROUP_1"}"#,
    r#"{"qr_code_route_groups":[{"mode":"PAGE","route_group":"GROUP_1","route_url":"https://example.com/qr"}],"total_items":1}"#,
    r"{}",
    r#"{"app_desc":"描述","app_english_name":"Demo","app_logo":"https://img.example.com/logo.png","app_name":"小程序A","app_slogan":"口号","category_names":"工具","package_names":["com.example.app"],"registration_limit_release":true,"safe_domains":["example.com"],"service_email":"a@example.com","service_phone":"13800000000"}"#,
    r"{}",
    r#"{"check_code":"PASS","check_memo":""}"#,
    r#"{"category_list":[{"category_id":"C1","category_name":"工具","has_child":true,"need_license":false,"need_out_door_pic":false,"need_special_license":false,"parent_category_id":"0"}],"mini_category_list":[{"category_id":"C2","category_name":"效率工具","has_child":false,"need_license":true,"need_out_door_pic":true,"need_special_license":true,"parent_category_id":"C1"}]}"#,
    r#"{"delivery_id":"DELIVERY_1"}"#,
    r"{}",
    r#"{"delivery_content":"收藏小程序","delivery_id":"DELIVERY_1","delivery_name":"收藏引导","end_time":"2024-02-01 00:00:00","fail_reason":"","match_type":"ALL","match_url":"","start_time":"2024-01-01 00:00:00","status":"RUNNING"}"#,
    r#"{"tips_delivery_list":[{"delivery_content":"收藏小程序","delivery_id":"DELIVERY_1","delivery_name":"收藏引导","end_time":"2024-02-01 00:00:00","fail_reason":"","match_type":"ALL","match_url":"","start_time":"2024-01-01 00:00:00","status":"RUNNING"}],"total_pages":1,"total_size":1}"#,
    r#"{"app_collect_cnt":10,"app_uv":100,"delivery_content":"收藏小程序","delivery_id":"DELIVERY_1","tips_collect_rate":"0.1","tips_collect_uv":10,"tips_expo_uv":100,"total_app_collect_cnt":20,"total_app_uv":200,"total_tips_collect_rate":"0.1","total_tips_collect_uv":20,"total_tips_expo_uv":200}"#,
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let token = client
    .open_auth_token_app(serde_json::json!({
      "grant_type": "authorization_code",
      "code": "AUTH_CODE_1"
    }))
    .await
    .unwrap();
  assert_eq!(token.app_auth_token.as_deref(), Some("APP_TOKEN_1"));
  assert_eq!(token.tokens[0].auth_app_id, "2021000000000002");

  let token_query = client
    .open_auth_token_app_query(&query(&[("app_auth_token", "APP_TOKEN_1")]))
    .await
    .unwrap();
  assert_eq!(token_query.status.as_deref(), Some("valid"));
  assert_eq!(token_query.auth_methods.len(), 1);
  assert!(token_query.is_by_app_auth);

  let aes_get = client
    .open_auth_app_aes_get(&query(&[("merchant_app_id", "2021000000000002")]))
    .await
    .unwrap();
  assert_eq!(aes_get.aes_key.as_deref(), Some("AES_KEY_1"));

  let aes_set = client
    .open_auth_app_aes_set(serde_json::json!({ "merchant_app_id": "2021000000000002" }))
    .await
    .unwrap();
  assert_eq!(aes_set.aes_key.as_deref(), Some("AES_KEY_2"));

  let bind = client
    .open_mini_qrcode_bind(serde_json::json!({
      "route_url": "https://example.com/qr",
      "route_pattern": "https://example.com/qr/*",
      "mode": "PAGE"
    }))
    .await
    .unwrap();
  assert_eq!(bind.route_group.as_deref(), Some("GROUP_1"));

  let qr = client
    .open_mini_qrcode_query(&query(&[("page_no", "1"), ("page_size", "10")]))
    .await
    .unwrap();
  assert_eq!(qr.total_items, 1);
  assert_eq!(qr.qr_code_route_groups[0].route_group, "GROUP_1");

  client
    .open_mini_qrcode_unbind(serde_json::json!({ "route_url": "https://example.com/qr" }))
    .await
    .unwrap();

  let baseinfo = client.open_mini_baseinfo_query().await.unwrap();
  assert_eq!(baseinfo.app_name.as_deref(), Some("小程序A"));
  assert_eq!(baseinfo.safe_domains, vec!["example.com".to_string()]);

  client
    .open_mini_baseinfo_modify(serde_json::json!({
      "app_name": "小程序A",
      "app_desc": "描述"
    }))
    .await
    .unwrap();

  let name = client
    .open_mini_baseinfo_name_check(&query(&[("app_name", "小程序A")]))
    .await
    .unwrap();
  assert_eq!(name.check_code.as_deref(), Some("PASS"));

  let categories = client
    .open_mini_category_query(&query(&[("is_filter", "true")]))
    .await
    .unwrap();
  assert_eq!(categories.category_list[0].category_id, "C1");
  assert!(categories.category_list[0].has_child);
  assert_eq!(categories.mini_category_list[0].parent_category_id, "C1");

  let delivery = client
    .open_mini_tips_delivery_create(serde_json::json!({
      "delivery_content": "收藏小程序",
      "delivery_name": "收藏引导",
      "end_time": "2024-02-01 00:00:00",
      "match_type": "ALL",
      "match_url": "pages/index",
      "start_time": "2024-01-01 00:00:00"
    }))
    .await
    .unwrap();
  assert_eq!(delivery.delivery_id.as_deref(), Some("DELIVERY_1"));

  client
    .open_mini_tips_delivery_modify(serde_json::json!({
      "delivery_id": "DELIVERY_1",
      "operate_type": "PAUSE"
    }))
    .await
    .unwrap();

  let delivery_query = client
    .open_mini_tips_delivery_query(&query(&[("delivery_id", "DELIVERY_1")]))
    .await
    .unwrap();
  assert_eq!(delivery_query.status.as_deref(), Some("RUNNING"));

  let batch = client
    .open_mini_tips_delivery_batch_query(serde_json::json!({
      "page_number": "1",
      "page_size": "10"
    }))
    .await
    .unwrap();
  assert_eq!(batch.total_size, 1);
  assert_eq!(batch.tips_delivery_list[0].delivery_id, "DELIVERY_1");

  let stats = client
    .open_mini_tips_statistic_query(&query(&[
      ("delivery_id", "DELIVERY_1"),
      ("end_date", "2024-01-31"),
      ("query_type", "app"),
      ("start_date", "2024-01-01"),
    ]))
    .await
    .unwrap();
  assert_eq!(stats.app_collect_cnt, 10);
  assert_eq!(stats.tips_collect_rate.as_deref(), Some("0.1"));
  assert_eq!(stats.total_tips_expo_uv, 200);

  let captured = captured.lock().unwrap();
  let seen: Vec<(&str, &str)> = captured
    .iter()
    .map(|c| (c.method.as_str(), c.path_and_query.as_str()))
    .collect();
  assert_eq!(
    seen,
    vec![
      ("POST", "/v3/alipay/open/auth/token/app"),
      (
        "GET",
        "/v3/alipay/open/auth/token/app/query?app_auth_token=APP_TOKEN_1"
      ),
      (
        "GET",
        "/v3/alipay/open/auth/app/aes/get?merchant_app_id=2021000000000002"
      ),
      ("POST", "/v3/alipay/open/auth/app/aes/set"),
      ("POST", "/v3/alipay/open/mini/qrcode/bind"),
      ("GET", "/v3/alipay/open/mini/qrcode/query?page_no=1&page_size=10"),
      ("POST", "/v3/alipay/open/mini/qrcode/unbind"),
      ("GET", "/v3/alipay/open/mini/baseinfo/query"),
      ("POST", "/v3/alipay/open/mini/baseinfo/modify"),
      (
        "GET",
        "/v3/alipay/open/mini/baseinfo/name/check?app_name=%E5%B0%8F%E7%A8%8B%E5%BA%8FA"
      ),
      ("GET", "/v3/alipay/open/mini/category/query?is_filter=true"),
      ("POST", "/v3/alipay/open/mini/tips/delivery/create"),
      ("POST", "/v3/alipay/open/mini/tips/delivery/modify"),
      (
        "GET",
        "/v3/alipay/open/mini/tips/delivery/query?delivery_id=DELIVERY_1"
      ),
      ("POST", "/v3/alipay/open/mini/tips/delivery/batchquery"),
      (
        "GET",
        "/v3/alipay/open/mini/tips/statistic/query?delivery_id=DELIVERY_1&end_date=2024-01-31&query_type=app&start_date=2024-01-01"
      ),
    ]
  );
}

#[tokio::test]
async fn v3_fund_trans_and_accountbook() {
  let (state, captured) = state_for(&[
    r#"{"order_id":"ORDER_1","out_biz_no":"OUT_1","pay_fund_order_id":"FUND_1","status":"SUCCESS","trans_pay_time":"2024-01-01 00:00:00"}"#,
    r#"{"order_id":"ORDER_2","out_biz_no":"OUT_2","pay_date":"2024-01-01 00:00:00"}"#,
    r#"{"arrival_time_end":"2024-01-01 00:00:00","error_code":"","fail_reason":"","order_fee":"0.00","order_id":"ORDER_1","out_biz_no":"OUT_1","pay_date":"2024-01-01 00:00:00","status":"SUCCESS"}"#,
    r#"{"bind":"true"}"#,
    r#"{"account_book_id":"BOOK_1","ext_card_info":{"bank_acc_name":"张三","card_no":"6222","status":"NORMAL"}}"#,
    r#"{"account_book_id":"BOOK_1","auth_info":{"agreement_no":"AGREE_1","alipay_logon_id":"a@alipay.com"},"available_amount":"900.00","ext_card_info":{"card_no":"6222"}}"#,
    r"{}",
    r"{}",
    r#"{"account_book_id":"BOOK_1","code":"10000","msg":"Success","subscribe_status":"SUBSCRIBED"}"#,
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let pay = client
    .fund_trans_pay(serde_json::json!({
      "out_biz_no": "OUT_1",
      "trans_amount": "100.00",
      "product_code": "TRANS_ACCOUNT_NO_PWD",
      "biz_scene": "DIRECT_TRANSFER",
      "order_title": "转账"
    }))
    .await
    .unwrap();
  assert_eq!(pay.order_id.as_deref(), Some("ORDER_1"));
  assert_eq!(pay.pay_fund_order_id.as_deref(), Some("FUND_1"));
  assert_eq!(pay.status.as_deref(), Some("SUCCESS"));

  let toaccount = client
    .fund_trans_toaccount_transfer(serde_json::json!({
      "out_biz_no": "OUT_2",
      "payee_account": "a@alipay.com",
      "payee_type": "ALIPAY_LOGONID",
      "amount": "100.00"
    }))
    .await
    .unwrap();
  assert_eq!(toaccount.order_id.as_deref(), Some("ORDER_2"));

  let order_query = client
    .fund_trans_order_query(&query(&[("out_biz_no", "OUT_1")]))
    .await
    .unwrap();
  assert_eq!(order_query.status.as_deref(), Some("SUCCESS"));

  let bind = client
    .fund_trans_payee_bind_query(&query(&[
      ("identity", "a@alipay.com"),
      ("identity_type", "ALIPAY_LOGON_ID"),
    ]))
    .await
    .unwrap();
  assert_eq!(bind.bind.as_deref(), Some("true"));

  let created = client
    .fund_accountbook_create(serde_json::json!({
      "scene_code": "BANKCARD",
      "merchant_user_id": "2088100000000002",
      "merchant_user_type": "ALIPAY_USER_ID"
    }))
    .await
    .unwrap();
  assert_eq!(created.account_book_id.as_deref(), Some("BOOK_1"));
  assert_eq!(created.ext_card_info.as_ref().unwrap()["bank_acc_name"], "张三");

  let book = client
    .fund_accountbook_query(&query(&[("account_book_id", "BOOK_1")]))
    .await
    .unwrap();
  assert_eq!(book.available_amount.as_deref(), Some("900.00"));
  assert_eq!(book.auth_info.as_ref().unwrap()["agreement_no"], "AGREE_1");

  client
    .fund_accountbook_notify_subscribe(serde_json::json!({
      "account_book_id": "BOOK_1",
      "product_code": "ACCOUNT_BOOK",
      "biz_scene": "TRANSFER"
    }))
    .await
    .unwrap();

  client
    .fund_accountbook_notify_unsubscribe(serde_json::json!({
      "account_book_id": "BOOK_1",
      "product_code": "ACCOUNT_BOOK",
      "biz_scene": "TRANSFER"
    }))
    .await
    .unwrap();

  let notify = client
    .fund_accountbook_notify_query(&query(&[
      ("biz_scene", "TRANSFER"),
      ("product_code", "ACCOUNT_BOOK"),
    ]))
    .await
    .unwrap();
  assert_eq!(notify.subscribe_status.as_deref(), Some("SUBSCRIBED"));

  let captured = captured.lock().unwrap();
  let seen: Vec<(&str, &str)> = captured
    .iter()
    .map(|c| (c.method.as_str(), c.path_and_query.as_str()))
    .collect();
  assert_eq!(
    seen,
    vec![
      ("POST", "/v3/alipay/fund/trans/pay"),
      ("POST", "/v3/alipay/fund/trans/toaccount/transfer"),
      ("GET", "/v3/alipay/fund/trans/order/query?out_biz_no=OUT_1"),
      (
        "GET",
        "/v3/alipay/fund/trans/payee/bind/query?identity=a%40alipay.com&identity_type=ALIPAY_LOGON_ID"
      ),
      ("POST", "/v3/alipay/fund/accountbook/create"),
      ("GET", "/v3/alipay/fund/accountbook/query?account_book_id=BOOK_1"),
      ("POST", "/v3/alipay/fund/accountbook/notify/subscribe"),
      ("POST", "/v3/alipay/fund/accountbook/notify/unsubscribe"),
      (
        "GET",
        "/v3/alipay/fund/accountbook/notify/query?biz_scene=TRANSFER&product_code=ACCOUNT_BOOK"
      ),
    ]
  );
}

#[tokio::test]
async fn v3_remaining_validation() {
  let (state, captured) = state_for(&["{}"]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  assert!(
    client
      .data_bill_ereceipt_apply(serde_json::json!({ "type": "TRADE" }))
      .await
      .is_err()
  );
  assert!(client.data_bill_ereceipt_query(&query(&[])).await.is_err());
  assert!(
    client
      .zoloz_authentication_customer_ftoken_query(serde_json::json!({ "ftoken": "F" }))
      .await
      .is_err()
  );
  assert!(
    client
      .zhima_credit_pay_after_use_agreement_query(&query(&[]))
      .await
      .is_err()
  );
  assert!(
    client
      .zhima_credit_pay_after_use_credit_biz_order(serde_json::json!({ "out_order_no": "O1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .zhima_credit_pay_after_use_credit_biz_order_query(&query(&[]))
      .await
      .is_err()
  );
  assert!(
    client
      .zhima_credit_pay_after_use_credit_biz_order_finish(serde_json::json!({ "credit_biz_order_id": "C1" }))
      .await
      .is_err()
  );
  assert!(client.open_auth_token_app(serde_json::json!({})).await.is_err());
  assert!(
    client
      .open_auth_token_app(serde_json::json!({ "grant_type": "authorization_code" }))
      .await
      .is_err()
  );
  assert!(client.open_auth_token_app_query(&query(&[])).await.is_err());
  assert!(client.open_auth_app_aes_get(&query(&[])).await.is_err());
  assert!(client.open_auth_app_aes_set(serde_json::json!({})).await.is_err());
  assert!(
    client
      .open_mini_qrcode_bind(serde_json::json!({ "route_url": "https://a.com" }))
      .await
      .is_err()
  );
  assert!(
    client
      .open_mini_qrcode_unbind(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(client.open_mini_baseinfo_name_check(&query(&[])).await.is_err());
  assert!(
    client
      .open_mini_tips_delivery_create(serde_json::json!({ "delivery_name": "收藏引导" }))
      .await
      .is_err()
  );
  assert!(
    client
      .open_mini_tips_delivery_modify(serde_json::json!({ "delivery_id": "D1" }))
      .await
      .is_err()
  );
  assert!(client.open_mini_tips_delivery_query(&query(&[])).await.is_err());
  assert!(
    client
      .open_mini_tips_statistic_query(&query(&[("query_type", "app")]))
      .await
      .is_err()
  );
  assert!(
    client
      .fund_trans_pay(serde_json::json!({ "out_biz_no": "O1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .fund_trans_toaccount_transfer(serde_json::json!({ "out_biz_no": "O1" }))
      .await
      .is_err()
  );
  assert!(client.fund_trans_order_query(&query(&[])).await.is_err());
  assert!(
    client
      .fund_trans_payee_bind_query(&query(&[("identity", "a@alipay.com")]))
      .await
      .is_err()
  );
  assert!(
    client
      .fund_accountbook_create(serde_json::json!({ "scene_code": "BANKCARD" }))
      .await
      .is_err()
  );
  assert!(client.fund_accountbook_query(&query(&[])).await.is_err());
  assert!(
    client
      .fund_accountbook_notify_subscribe(serde_json::json!({ "account_book_id": "B1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .fund_accountbook_notify_unsubscribe(serde_json::json!({ "account_book_id": "B1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .fund_accountbook_notify_query(&query(&[("product_code", "P1")]))
      .await
      .is_err()
  );

  assert!(captured.lock().unwrap().is_empty());
}

#[tokio::test]
async fn v3_aliases_and_mobile_phone_decryption() {
  use base64::Engine;
  use base64::engine::general_purpose::STANDARD as BASE64;

  let (state, captured) = state_for(&[
    r#"{"trade_no":"T1","out_trade_no":"O1","out_request_no":"R1","refund_amount":"0.01","refund_status":"REFUND_SUCCESS"}"#,
    r#"{"bill_download_url":"https://dl.alipay.com/bill.csv","bill_file_code":"CODE_1"}"#,
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let refund = client
    .trade_fast_pay_refund_query(&rspay_alipay::v3::TradeFastPayRefundQueryRequest {
      out_trade_no: Some("O1".into()),
      trade_no: None,
      out_request_no: "R1".into(),
      query_options: None,
      org_pid: None,
      extra: BTreeMap::new(),
    })
    .await
    .unwrap();
  assert_eq!(refund.refund_status.as_deref(), Some("REFUND_SUCCESS"));

  let bill = client
    .data_bill_download_url_query(&rspay_alipay::v3::BillDownloadUrlQueryRequest {
      bill_type: "trade".into(),
      bill_date: "2024-01-01".into(),
      smid: None,
    })
    .await
    .unwrap();
  assert_eq!(bill.bill_file_code.as_deref(), Some("CODE_1"));

  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[0].method, "POST");
    assert_eq!(
      captured[0].path_and_query,
      "/v3/alipay/trade/fastpay/refund/query"
    );
    assert_eq!(captured[1].method, "GET");
    assert!(captured[1].path_and_query.starts_with(
      "/v3/alipay/data/dataservice/bill/downloadurl/query?bill_date=2024-01-01&bill_type=trade"
    ));
  }

  // AES-128-CBC mobile phone decryption (zero IV, PKCS#7 padding).
  let key = [0x11u8; 16];
  let plaintext = br#"{"code":"10000","msg":"Success","mobile":"13800138000"}"#;
  let mut padded = plaintext.to_vec();
  let pad = 16 - (padded.len() % 16);
  padded.extend(std::iter::repeat_n(u8::try_from(pad).unwrap(), pad));
  let cipher = {
    use aes::cipher::{BlockCipherEncrypt, KeyInit};
    let cipher = aes::Aes128::new_from_slice(&key).unwrap();
    let mut previous = [0u8; 16];
    let mut out = Vec::new();
    for chunk in padded.chunks(16) {
      let mut block = [0u8; 16];
      for (index, byte) in chunk.iter().enumerate() {
        block[index] = *byte ^ previous[index];
      }
      let mut arr = aes::Block::default();
      arr.copy_from_slice(&block);
      cipher.encrypt_block(&mut arr);
      out.extend_from_slice(&arr);
      previous.copy_from_slice(&arr);
    }
    BASE64.encode(&out)
  };
  let config = AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC)
    .unwrap()
    .v3_base_url(&base)
    .aes_key(BASE64.encode(key));
  let aes_client = AlipayV3Client::new(config).unwrap();
  let decrypted = aes_client.mobile_phone_number_decryption(&cipher).unwrap();
  assert_eq!(decrypted.code, "10000");
  assert_eq!(decrypted.mobile, "13800138000");

  // Without an AES key configured, decryption fails.
  let plain_client = client_for(&base);
  assert!(plain_client.mobile_phone_number_decryption(&cipher).is_err());
  assert!(aes_client.mobile_phone_number_decryption("not-base64!!").is_err());
  assert!(
    aes_client
      .mobile_phone_number_decryption(&BASE64.encode(b"short"))
      .is_err()
  );

  // Error code inside the decrypted payload maps to a channel error.
  let error_plain = br#"{"code":"40004","msg":"Business Failed","subCode":"INVALID","subMsg":"bad"}"#;
  let mut padded = error_plain.to_vec();
  let pad = 16 - (padded.len() % 16);
  padded.extend(std::iter::repeat_n(u8::try_from(pad).unwrap(), pad));
  let error_cipher = {
    use aes::cipher::{BlockCipherEncrypt, KeyInit};
    let cipher = aes::Aes128::new_from_slice(&key).unwrap();
    let mut previous = [0u8; 16];
    let mut out = Vec::new();
    for chunk in padded.chunks(16) {
      let mut block = [0u8; 16];
      for (index, byte) in chunk.iter().enumerate() {
        block[index] = *byte ^ previous[index];
      }
      let mut arr = aes::Block::default();
      arr.copy_from_slice(&block);
      cipher.encrypt_block(&mut arr);
      out.extend_from_slice(&arr);
      previous.copy_from_slice(&arr);
    }
    BASE64.encode(&out)
  };
  let err = aes_client
    .mobile_phone_number_decryption(&error_cipher)
    .unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "40004");
  assert_eq!(channel.message, "bad");
}
