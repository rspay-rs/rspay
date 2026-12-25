//! End-to-end tests for the Alipay member / user authorization / agreement
//! (会员 / 用户授权 / 协议) openapi v2 endpoints.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_alipay::{AlipayClient, AlipayConfig};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};

const APP_PRIVATE: &str = include_str!("fixtures/app_private.pem");
const APP_PUBLIC: &str = include_str!("fixtures/app_public.pem");
const ALIPAY_PRIVATE: &str = include_str!("fixtures/alipay_private.pem");
const ALIPAY_PUBLIC: &str = include_str!("fixtures/alipay_public.pem");

type Captured = Arc<Mutex<Vec<BTreeMap<String, String>>>>;

#[derive(Clone)]
struct MockState {
  captured: Captured,
  verifier: RsaVerifier,
  signer: RsaSigner,
  response_node: Arc<Mutex<String>>,
}

async fn mock_gateway(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let body = req.bytes().await.unwrap();
  let params: BTreeMap<String, String> = form_urlencoded::parse(&body)
    .map(|(k, v)| (k.into_owned(), v.into_owned()))
    .collect();
  state.captured.lock().unwrap().push(params.clone());

  let sign = params.get("sign").cloned().unwrap_or_default();
  let mut verify_map = params.clone();
  verify_map.remove("sign");
  let canonical = rspay_alipay::canonicalize(&verify_map);
  state
    .verifier
    .verify(HashAlgorithm::Sha256, canonical.as_bytes(), &sign)
    .expect("merchant request signature must verify");

  let node = state.response_node.lock().unwrap().clone();
  let signature = state
    .signer
    .sign(HashAlgorithm::Sha256, node.as_bytes())
    .expect("mock gateway must sign response");
  let method = params.get("method").map(String::as_str).unwrap_or_default();
  let response_key = format!("{}_response", method.replace('.', "_"));
  let body = format!("{{\"{response_key}\":{node},\"sign\":\"{signature}\"}}");

  Response::builder()
    .status(StatusCode::OK)
    .header_str("content-type", "application/json")
    .body(desirable::Body::from(body))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_gateway);
  let server = TestServer::spawn(app).await;
  format!("http://{}/gateway.do", server.addr())
}

fn state_for(node: &str) -> (MockState, Captured) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let state = MockState {
    captured: captured.clone(),
    verifier: RsaVerifier::from_pem(APP_PUBLIC).unwrap(),
    signer: RsaSigner::from_pem(ALIPAY_PRIVATE).unwrap(),
    response_node: Arc::new(Mutex::new(node.to_string())),
  };
  (state, captured)
}

fn client_for(gateway: &str) -> AlipayClient {
  let config = AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC)
    .unwrap()
    .gateway(gateway);
  AlipayClient::new(config).unwrap()
}

#[tokio::test]
async fn oauth_token_and_user_info_share() {
  let node = r#"{"code":"10000","msg":"Success","user_id":"2088100000000001","open_id":"open_id_1","alipay_user_id":"2088100000000001","union_id":"union_1","access_token":"authusertoken","expires_in":3600,"refresh_token":"authrefreshtoken","re_expires_in":7200,"auth_start":"2024-01-01 12:00:00","auth_token_type":"Bearer"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let token = client
    .system_oauth_token(serde_json::json!({
      "grant_type": "authorization_code",
      "code": "authcode123"
    }))
    .await
    .unwrap();
  assert_eq!(token.code, "10000");
  assert_eq!(token.token.access_token, "authusertoken");
  assert_eq!(token.token.refresh_token, "authrefreshtoken");
  assert_eq!(token.token.expires_in, 3600);
  assert_eq!(token.token.user_id, "2088100000000001");

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","user_id":"2088100000000001","open_id":"open_id_1","avatar":"https://example.com/avatar.png","province":"广东省","city":"深圳市","nick_name":"张三","is_student_certified":"F","user_type":"2","user_status":"T","is_certified":"T","gender":"m","cert_type":"IDENTITY_CARD","cert_no":"310123199012301234","mobile":"13800138000","user_name":"张三"}"#.to_string();
  let info = client.user_info_share("authusertoken").await.unwrap();
  assert_eq!(info.nick_name.as_deref(), Some("张三"));
  assert_eq!(info.city.as_deref(), Some("深圳市"));
  assert_eq!(info.mobile.as_deref(), Some("13800138000"));
  assert_eq!(info.is_certified.as_deref(), Some("T"));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.system.oauth.token")
  );
  assert_eq!(
    captured[0].get("grant_type").map(String::as_str),
    Some("authorization_code")
  );
  assert_eq!(captured[0].get("code").map(String::as_str), Some("authcode123"));
  assert!(!captured[0].contains_key("biz_content"));
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.user.info.share")
  );
  assert_eq!(
    captured[1].get("auth_token").map(String::as_str),
    Some("authusertoken")
  );
  assert!(!captured[1].contains_key("biz_content"));
}

#[tokio::test]
async fn oauth_token_refresh_and_validation() {
  let node = r#"{"code":"10000","msg":"Success","user_id":"2088100000000001","access_token":"authusertoken2","expires_in":3600,"refresh_token":"authrefreshtoken2","re_expires_in":7200,"auth_token_type":"Bearer"}"#;
  let (state, captured) = state_for(node);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let token = client
    .system_oauth_token(serde_json::json!({
      "grant_type": "refresh_token",
      "refresh_token": "authrefreshtoken"
    }))
    .await
    .unwrap();
  assert_eq!(token.token.access_token, "authusertoken2");
  assert_eq!(token.token.refresh_token, "authrefreshtoken2");

  {
    let captured = captured.lock().unwrap();
    assert_eq!(
      captured[0].get("grant_type").map(String::as_str),
      Some("refresh_token")
    );
    assert_eq!(
      captured[0].get("refresh_token").map(String::as_str),
      Some("authrefreshtoken")
    );
    assert!(!captured[0].contains_key("code"));
  }

  assert!(
    client
      .system_oauth_token(serde_json::json!({ "grant_type": "authorization_code" }))
      .await
      .is_err()
  );
  assert!(
    client
      .system_oauth_token(serde_json::json!({ "code": "abc" }))
      .await
      .is_err()
  );
  assert!(client.user_info_share("").await.is_err());
}

#[tokio::test]
async fn user_auth_relationship_and_del_oauth_query() {
  let node =
    r#"{"code":"10000","msg":"Success","query_detail":"{\"scopes\":[\"auth_user\"],\"status\":\"valid\"}"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let relationship = client
    .user_auth_relationship_query(serde_json::json!({
      "scopes": ["auth_user"],
      "user_id": "2088100000000001"
    }))
    .await
    .unwrap();
  assert!(
    relationship
      .query_detail
      .as_deref()
      .unwrap()
      .contains("auth_user")
  );

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","details":[{"del_auth_time":"2024-01-01 12:00:00","user_id":"2088100000000001","open_id":"open_id_1"}]}"#.to_string();
  let del = client
    .user_del_oauth_detail_query(serde_json::json!({
      "date": "2024-01-01",
      "limit": 20,
      "offset": 0
    }))
    .await
    .unwrap();
  assert_eq!(del.details.len(), 1);
  assert_eq!(del.details[0].user_id, "2088100000000001");
  assert_eq!(del.details[0].open_id, "open_id_1");

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.open.auth.userauth.relationship.query")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["scopes"][0], "auth_user");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.user.deloauth.detail.query")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[1].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["date"], "2024-01-01");
  assert_eq!(biz["limit"], 20);
}

#[tokio::test]
async fn user_certify_flow_and_agreement_flow() {
  let node = r#"{"code":"10000","msg":"Success","certify_id":"CERTIFY_1"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let init = client
    .user_certify_open_init(serde_json::json!({
      "outer_order_no": "OUTER_1",
      "biz_code": "FACE",
      "identity_param": { "identity_type": "CERT_INFO", "cert_type": "IDENTITY_CARD", "cert_name": "张三", "cert_no": "310123199012301234" },
      "merchant_config": { "return_url": "https://merchant.example.com/return" }
    }))
    .await
    .unwrap();
  assert_eq!(init.certify_id.as_deref(), Some("CERTIFY_1"));

  let certify_url = client
    .user_certify_open_certify(&serde_json::json!({ "certify_id": "CERTIFY_1" }))
    .unwrap();
  assert!(certify_url.contains("method=alipay.user.certify.open.certify"));
  assert!(certify_url.contains("sign="));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","passed":"T","identity_info":"{\"cert_name\":\"张三\"}","material_info":"{}"}"#.to_string();
  let queried = client
    .user_certify_open_query(serde_json::json!({ "certify_id": "CERTIFY_1" }))
    .await
    .unwrap();
  assert_eq!(queried.passed.as_deref(), Some("T"));

  // Agreement page sign (returns signed params) and QR-code link.
  let sign_params = client
    .user_agreement_page_sign(&serde_json::json!({
      "personal_product_code": "CYCLE_PAY_AUTH_P",
      "product_code": "CYCLE_PAY_AUTH",
      "sign_scene": "INDUSTRY|EDU",
      "external_agreement_no": "EXT_1"
    }))
    .unwrap();
  assert!(sign_params.contains("method=alipay.user.agreement.page.sign"));
  let qrcode = client
    .user_agreement_page_sign_qrcode(&serde_json::json!({
      "personal_product_code": "CYCLE_PAY_AUTH_P",
      "product_code": "CYCLE_PAY_AUTH",
      "access_params": { "channel": "ALIPAYAPP" }
    }))
    .unwrap();
  assert!(qrcode.starts_with("alipays://platformapi/startapp?appId=60000157"));
  assert!(qrcode.contains("sign_params="));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","agreement_no":"AGR_1","status":"NORMAL","sign_time":"2024-01-01 12:00:00","valid_time":"2025-01-01 12:00:00","personal_product_code":"CYCLE_PAY_AUTH_P","external_agreement_no":"EXT_1"}"#.to_string();
  let agreement = client
    .user_agreement_query(serde_json::json!({ "agreement_no": "AGR_1" }))
    .await
    .unwrap();
  assert_eq!(agreement.status.as_deref(), Some("NORMAL"));
  assert_eq!(agreement.agreement_no.as_deref(), Some("AGR_1"));
  assert_eq!(agreement.external_agreement_no.as_deref(), Some("EXT_1"));

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","agreement_no":"AGR_1","deduct_time":"2024-06-01"}"#.to_string();
  let modified = client
    .user_agreement_executionplan_modify(serde_json::json!({
      "agreement_no": "AGR_1",
      "deduct_time": "2024-06-01"
    }))
    .await
    .unwrap();
  assert_eq!(modified.deduct_time.as_deref(), Some("2024-06-01"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","execute_time":"2024-06-01","period_type":"MONTH","amount":"10.00","total_amount":"120.00","total_payments":"12","period":"1"}"#.to_string();
  let transferred = client
    .user_agreement_transfer(serde_json::json!({
      "agreement_no": "AGR_1",
      "target_product_code": "CYCLE_PAY_AUTH",
      "period_rule_params": { "period_type": "MONTH", "period": 1, "execute_time": "2024-06-01", "single_amount": "10.00", "total_amount": "120.00", "total_payments": 12 }
    }))
    .await
    .unwrap();
  assert_eq!(transferred.period_type.as_deref(), Some("MONTH"));
  assert_eq!(transferred.total_payments.as_deref(), Some("12"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success"}"#.to_string();
  let unsigned = client
    .user_agreement_page_unsign(serde_json::json!({
      "agreement_no": "AGR_1",
      "sign_scene": "INDUSTRY|EDU"
    }))
    .await
    .unwrap();
  assert_eq!(unsigned.code, "10000");

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.user.certify.open.initialize")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["biz_code"], "FACE");
  assert_eq!(biz["identity_param"]["cert_name"], "张三");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.user.certify.open.query")
  );
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("alipay.user.agreement.query")
  );
  assert_eq!(
    captured[3].get("method").map(String::as_str),
    Some("alipay.user.agreement.executionplan.modify")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[3].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["deduct_time"], "2024-06-01");
  assert_eq!(
    captured[4].get("method").map(String::as_str),
    Some("alipay.user.agreement.transfer")
  );
  assert_eq!(
    captured[5].get("method").map(String::as_str),
    Some("alipay.user.agreement.unsign")
  );
}

#[tokio::test]
async fn user_points_charity_and_family_archive() {
  let node = r#"{"code":"10000","msg":"Success","record_id":"RECORD_1"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let points = client
    .user_alipaypoint_send(serde_json::json!({
      "budget_code": "BUDGET_1",
      "partner_biz_no": "BIZ_1",
      "point_amount": 100,
      "user_id": "2088100000000001"
    }))
    .await
    .unwrap();
  assert_eq!(points.record_id.as_deref(), Some("RECORD_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","budget_code":"BUDGET_1","budget_desc":"测试预算","enabled":true,"cumulative_amount":10000,"remain_amount":5000,"start_time":"2024-01-01","end_time":"2024-12-31"}"#.to_string();
  let budget = client
    .user_alipaypoint_budgetlib_query(serde_json::json!({ "budget_code": "BUDGET_1" }))
    .await
    .unwrap();
  assert!(budget.enabled);
  assert_eq!(budget.remain_amount, Some(5000));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","donation_tag":"DONATED"}"#.to_string();
  let charity = client
    .user_charity_recordexist_query(serde_json::json!({
      "partner_id": "2088100000000001",
      "user_id": "2088100000000002"
    }))
    .await
    .unwrap();
  assert_eq!(charity.donation_tag.as_deref(), Some("DONATED"));

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","archive_plugin_url":"https://example.com/archive"}"#.to_string();
  let archive_init = client
    .user_family_archive_initialize(serde_json::json!({
      "out_biz_no": "BIZ_1",
      "template_id": "TPL_1",
      "redirect_uri": "https://merchant.example.com/return"
    }))
    .await
    .unwrap();
  assert_eq!(
    archive_init.archive_plugin_url.as_deref(),
    Some("https://example.com/archive")
  );

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","archive_list":[{"archive_id":"ARCHIVE_1","real_name":"张三","cert_no":"310123199012301234","cert_type":"IDENTITY_CARD","role":"OWNER"}]}"#.to_string();
  let archive = client
    .user_family_archive_query(serde_json::json!({ "archive_token": "TOKEN_1" }))
    .await
    .unwrap();
  assert_eq!(archive.archive_list.len(), 1);
  assert_eq!(archive.archive_list[0].archive_id, "ARCHIVE_1");
  assert_eq!(archive.archive_list[0].role, "OWNER");

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","verify_id":"VERIFY_1"}"#.to_string();
  let preconsult = client
    .user_certdoc_certverify_preconsult(serde_json::json!({
      "user_name": "张三",
      "cert_type": "IDENTITY_CARD",
      "cert_no": "310123199012301234"
    }))
    .await
    .unwrap();
  assert_eq!(preconsult.verify_id.as_deref(), Some("VERIFY_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","passed":"T"}"#.to_string();
  let consult = client
    .user_certdoc_certverify_consult(serde_json::json!({ "verify_id": "VERIFY_1" }), Some("authtoken"))
    .await
    .unwrap();
  assert_eq!(consult.passed.as_deref(), Some("T"));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.user.alipaypoint.send")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["point_amount"], 100);
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.user.alipaypoint.budgetlib.query")
  );
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("alipay.user.charity.recordexist.query")
  );
  assert_eq!(
    captured[3].get("method").map(String::as_str),
    Some("alipay.user.family.archive.initialize")
  );
  assert_eq!(
    captured[4].get("method").map(String::as_str),
    Some("alipay.user.family.archive.query")
  );
  assert_eq!(
    captured[5].get("method").map(String::as_str),
    Some("alipay.user.certdoc.certverify.preconsult")
  );
  assert_eq!(
    captured[6].get("method").map(String::as_str),
    Some("alipay.user.certdoc.certverify.consult")
  );
  assert_eq!(
    captured[6].get("auth_token").map(String::as_str),
    Some("authtoken")
  );
}

#[tokio::test]
async fn member_validation() {
  let node = r#"{"code":"10000","msg":"Success"}"#;
  let (state, _captured) = state_for(node);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  assert!(
    client
      .user_auth_relationship_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .user_del_oauth_detail_query(serde_json::json!({ "date": "2024-01-01" }))
      .await
      .is_err()
  );
  assert!(
    client
      .user_certify_open_init(serde_json::json!({ "outer_order_no": "O1" }))
      .await
      .is_err()
  );
  assert!(client.user_certify_open_certify(&serde_json::json!({})).is_err());
  assert!(
    client
      .user_certify_open_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(client.user_agreement_page_sign(&serde_json::json!({})).is_err());
  assert!(
    client
      .user_agreement_page_sign_qrcode(&serde_json::json!({ "personal_product_code": "P" }))
      .is_err()
  );
  assert!(
    client
      .user_agreement_executionplan_modify(serde_json::json!({ "agreement_no": "A" }))
      .await
      .is_err()
  );
  assert!(
    client
      .user_agreement_transfer(serde_json::json!({ "agreement_no": "A" }))
      .await
      .is_err()
  );
  assert!(
    client
      .user_twostage_common_use(serde_json::json!({ "dynamic_id": "D" }))
      .await
      .is_err()
  );
  assert!(
    client
      .user_auth_zhimaorg_identity_apply(serde_json::json!({ "cert_type": "ID" }))
      .await
      .is_err()
  );
  assert!(
    client
      .user_charity_recordexist_query(serde_json::json!({ "partner_id": "P" }))
      .await
      .is_err()
  );
  assert!(
    client
      .user_alipaypoint_send(serde_json::json!({ "budget_code": "B" }))
      .await
      .is_err()
  );
  assert!(
    client
      .member_data_isv_create(serde_json::json!({ "member_card_id": "C" }))
      .await
      .is_err()
  );
  assert!(
    client
      .user_family_archive_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .user_family_archive_initialize(serde_json::json!({ "out_biz_no": "B" }))
      .await
      .is_err()
  );
  assert!(
    client
      .user_certdoc_certverify_preconsult(serde_json::json!({ "user_name": "张三" }))
      .await
      .is_err()
  );
  assert!(
    client
      .user_family_share_zmgo_initialize(serde_json::json!({ "user_id": "U" }))
      .await
      .is_err()
  );
  assert!(
    client
      .user_dtbank_qrcodedata_query(serde_json::json!({ "data_date": "2024-01-01" }))
      .await
      .is_err()
  );
  assert!(
    client
      .user_alipaypoint_budgetlib_query(serde_json::json!({}))
      .await
      .is_err()
  );
}

#[tokio::test]
async fn page_execute_and_agreement_in_app_alias() {
  let (state, _captured) = state_for(r#"{"code":"10000","msg":"Success"}"#);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let biz = serde_json::json!({
    "personal_product_code": "CYCLE_PAY_AUTH_P",
    "access_params": { "channel": "QRCODE" },
    "external_agreement_no": "EXT_1"
  });
  let url = client
    .page_execute("alipay.user.agreement.page.sign", &biz)
    .unwrap();
  assert!(url.contains("method=alipay.user.agreement.page.sign"));
  assert!(url.contains("sign="));

  let link = client.user_agreement_page_sign_in_app(&biz).unwrap();
  assert!(link.starts_with("alipays://platformapi/startapp?appId=60000157"));
  assert!(link.contains("sign_params="));

  // Missing required access_params.
  assert!(
    client
      .user_agreement_page_sign_in_app(&serde_json::json!({
        "personal_product_code": "CYCLE_PAY_AUTH_P"
      }))
      .is_err()
  );
}
