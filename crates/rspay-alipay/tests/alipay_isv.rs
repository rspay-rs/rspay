//! End-to-end tests for the Alipay ISV app authorization, royalty relation,
//! settlement and risk openapi v2 endpoints.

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
async fn open_auth_token_app_and_query() {
  let node = r#"{"code":"10000","msg":"Success","user_id":"2088100000000001","auth_app_id":"2021000000000002","app_auth_token":"appauthtoken1","expires_in":31536000,"app_refresh_token":"apprefreshtoken1","re_expires_in":31536000}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let token = client
    .open_auth_token_app(serde_json::json!({
      "grant_type": "authorization_code",
      "code": "authcode123",
      "app_auth_code": "authcode123"
    }))
    .await
    .unwrap();
  assert_eq!(token.app_auth_token.as_deref(), Some("appauthtoken1"));
  assert_eq!(token.app_refresh_token.as_deref(), Some("apprefreshtoken1"));
  assert_eq!(token.auth_app_id.as_deref(), Some("2021000000000002"));
  assert_eq!(token.expires_in, Some(31_536_000));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","user_id":"2088100000000001","auth_app_id":"2021000000000002","expires_in":31536000,"auth_methods":["alipay.trade.query","alipay.trade.refund"],"auth_start":"2024-01-01 00:00:00","auth_end":"2025-01-01 00:00:00","status":"valid"}"#.to_string();
  let queried = client
    .open_auth_token_app_query(serde_json::json!({
      "app_auth_token": "appauthtoken1"
    }))
    .await
    .unwrap();
  assert_eq!(queried.status.as_deref(), Some("valid"));
  assert_eq!(queried.auth_methods.len(), 2);
  assert_eq!(queried.user_id.as_deref(), Some("2088100000000001"));

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","task_page_url":"https://example.com/invite"}"#.to_string();
  let invite = client
    .open_auth_token_app_invite_create(serde_json::json!({
      "auth_app_id": "2021000000000002",
      "app_auth_code": "invitecode123"
    }))
    .await
    .unwrap();
  assert_eq!(
    invite.task_page_url.as_deref(),
    Some("https://example.com/invite")
  );

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","alipay_cert_content":"-----BEGIN CERTIFICATE-----\nMII...\n-----END CERTIFICATE-----"}"#.to_string();
  let cert = client.public_cert_download("ALIPAY_CERT_SN_1").await.unwrap();
  assert!(
    cert
      .alipay_cert_content
      .as_deref()
      .unwrap()
      .contains("BEGIN CERTIFICATE")
  );

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.open.auth.token.app")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["grant_type"], "authorization_code");
  assert_eq!(biz["code"], "authcode123");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.open.auth.token.app.query")
  );
  assert_eq!(
    captured[1].get("app_auth_token").map(String::as_str),
    Some("appauthtoken1")
  );
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("alipay.open.auth.appauth.invite.create")
  );
  assert_eq!(
    captured[3].get("method").map(String::as_str),
    Some("alipay.open.app.alipaycert.download")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[3].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["alipay_cert_sn"], "ALIPAY_CERT_SN_1");
}

#[tokio::test]
async fn isv_auth_validation() {
  let node = r#"{"code":"10000","msg":"Success"}"#;
  let (state, _captured) = state_for(node);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  assert!(
    client
      .open_auth_token_app(serde_json::json!({ "grant_type": "authorization_code" }))
      .await
      .is_err()
  );
  assert!(
    client
      .open_auth_token_app(serde_json::json!({ "code": "abc" }))
      .await
      .is_err()
  );
  assert!(
    client
      .open_auth_token_app_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .open_auth_token_app_invite_create(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(client.public_cert_download("").await.is_err());
}

#[tokio::test]
async fn royalty_relation_and_settlement_flow() {
  let node = r#"{"code":"10000","msg":"Success","result_code":"SUCCESS"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let bind = client
    .trade_relation_bind(serde_json::json!({
      "out_request_no": "BIND_1",
      "receiver_list": [{ "type": "userId", "account": "2088100000000002", "memo": "分账方" }]
    }))
    .await
    .unwrap();
  assert_eq!(bind.result_code.as_deref(), Some("SUCCESS"));

  let unbind = client
    .trade_relation_unbind(serde_json::json!({
      "out_request_no": "UNBIND_1",
      "receiver_list": [{ "type": "userId", "account": "2088100000000002" }]
    }))
    .await
    .unwrap();
  assert_eq!(unbind.result_code.as_deref(), Some("SUCCESS"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","result_code":"SUCCESS","receiver_list":[{"type":"userId","account":"2088100000000002","memo":"分账方"}],"total_page_num":1,"total_record_num":1,"current_page_num":1,"current_page_size":10}"#.to_string();
  let list = client
    .trade_relation_batch_query(serde_json::json!({
      "out_request_no": "QUERY_1",
      "page_num": 1,
      "page_size": 10
    }))
    .await
    .unwrap();
  assert_eq!(list.total_record_num, 1);
  assert_eq!(list.receiver_list[0].account.as_deref(), Some("2088100000000002"));

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","trade_no":"2024010122001","settle_no":"SETTLE_1"}"#.to_string();
  let confirmed = client
    .trade_settle_confirm(serde_json::json!({
      "out_request_no": "CONFIRM_1",
      "trade_no": "2024010122001",
      "settle_info": { "settle_detail_infos": [{ "trans_in": "2088100000000002", "amount": "1.00" }] }
    }))
    .await
    .unwrap();
  assert_eq!(confirmed.settle_no.as_deref(), Some("SETTLE_1"));

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","unsettled_amount":"8.00"}"#.to_string();
  let unsettled = client
    .trade_order_onsettle_query(serde_json::json!({ "trade_no": "2024010122001" }))
    .await
    .unwrap();
  assert_eq!(unsettled.unsettled_amount.as_deref(), Some("8.00"));

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","user_id":"2088100000000001","max_ratio":"30"}"#.to_string();
  let ratio = client
    .trade_royalty_rate_query(serde_json::json!({
      "out_request_no": "RATE_1",
      "user_id": "2088100000000001"
    }))
    .await
    .unwrap();
  assert_eq!(ratio.max_ratio.as_deref(), Some("30"));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.trade.royalty.relation.bind")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["out_request_no"], "BIND_1");
  assert_eq!(biz["receiver_list"][0]["type"], "userId");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.trade.royalty.relation.unbind")
  );
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("alipay.trade.royalty.relation.batchquery")
  );
  assert_eq!(
    captured[3].get("method").map(String::as_str),
    Some("alipay.trade.settle.confirm")
  );
  assert_eq!(
    captured[4].get("method").map(String::as_str),
    Some("alipay.trade.order.onsettle.query")
  );
  assert_eq!(
    captured[5].get("method").map(String::as_str),
    Some("alipay.trade.royalty.rate.query")
  );
}

#[tokio::test]
async fn risk_marketing_consult_and_validation() {
  let node = r#"{"code":"10000","msg":"Success"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let risk = client
    .security_customer_risk_send(serde_json::json!({
      "process_code": "RISK_1",
      "trade_no": "2024010122001",
      "risk_type": "FRAUD"
    }))
    .await
    .unwrap();
  assert_eq!(risk.code, "10000");

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","pre_consult_id":"PRE_1","channel_info_list":[{"channel_index":"1","channel_name":"花呗","channel_enable":true}],"confused_cipher_list":["cipher1"],"blind_signature":"sig1"}"#.to_string();
  let consult = client
    .pay_app_marketing_consult(serde_json::json!({
      "biz_scene": "ONLINE_PAY",
      "total_amount": "100.00",
      "product_code": "FAST_INSTANT_TRADE_PAY"
    }))
    .await
    .unwrap();
  assert_eq!(consult.pre_consult_id.as_deref(), Some("PRE_1"));
  assert_eq!(consult.channel_info_list.len(), 1);
  assert_eq!(consult.confused_cipher_list, vec!["cipher1".to_string()]);
  assert_eq!(consult.blind_signature.as_deref(), Some("sig1"));

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","material_id":"MAT_1","material_key":"KEY_1"}"#.to_string();
  let upload = client
    .merchant_item_file_upload(serde_json::json!({
      "file_type": "IMAGE",
      "file_content": "base64data"
    }))
    .await
    .unwrap();
  assert_eq!(upload.material_id.as_deref(), Some("MAT_1"));
  assert_eq!(upload.material_key.as_deref(), Some("KEY_1"));

  {
    let captured = captured.lock().unwrap();
    assert_eq!(
      captured[0].get("method").map(String::as_str),
      Some("alipay.security.risk.customerrisk.send")
    );
    let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
    assert_eq!(biz["process_code"], "RISK_1");
    assert_eq!(
      captured[1].get("method").map(String::as_str),
      Some("alipay.pay.app.marketing.consult")
    );
    assert_eq!(
      captured[2].get("method").map(String::as_str),
      Some("alipay.merchant.item.file.upload")
    );
  }

  assert!(
    client
      .trade_relation_bind(serde_json::json!({ "out_request_no": "R1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .trade_relation_batch_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .trade_settle_confirm(serde_json::json!({ "out_request_no": "R1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .trade_order_onsettle_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .trade_royalty_rate_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .security_customer_risk_send(serde_json::json!({ "process_code": "R1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .pay_app_marketing_consult(serde_json::json!({ "biz_scene": "ONLINE_PAY" }))
      .await
      .is_err()
  );
}
