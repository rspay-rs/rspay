//! End-to-end tests for WeChat Pay API v3 merchant applyment (特约商户进件) and
//! transfer user confirmation authorization (免确认收款授权) APIs.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};
use rspay_wechat::{WechatClient, WechatConfig};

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
async fn apply4_sub_submit_query_and_settlement() {
  let query = r#"{"business_code":"BIZ_1","applyment_id":20000000001,"sub_mchid":"1900000109","sign_url":"https://pay.weixin.qq.com/sign","applyment_state":"NEED_SIGN","applyment_state_msg":"待签约","audit_detail":[{"field":"id_card_name","field_name":"身份证姓名","reject_reason":"姓名不匹配"}]}"#;
  let (state, captured) = setup(vec![
    (200, r#"{"applyment_id":20000000001}"#),
    (200, query),
    (200, query),
    (204, ""),
    (200, r#"{"application_no":"APP_NO_1"}"#),
    (
      200,
      r#"{"account_type":"BANK","account_bank":"工商银行","bank_name":"工商银行深圳分行","bank_branch_id":"102584000001","account_number":"6222000000000000","verify_result":"VERIFIED","verify_fail_reason":""}"#,
    ),
    (
      200,
      r#"{"account_name":"测试商户","account_type":"BANK","account_bank":"工商银行","bank_name":"工商银行深圳分行","bank_branch_id":"102584000001","account_number":"6222000000000000","verify_result":"VERIFIED","verify_fail_reason":"","verify_finish_time":"2024-01-01T12:00:00+08:00"}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let submitted = client
    .apply4_sub_submit(serde_json::json!({
      "business_code": "BIZ_1",
      "contact_info": { "contact_type": "LEGAL", "contact_name": "张三", "mobile_phone": "13800138000" },
      "subject_info": { "subject_type": "ENTERPRISE" },
      "business_info": { "merchant_shortname": "测试商户" },
      "settlement_info": { "settlement_id": "1900000109" },
      "bank_account_info": { "bank_account_type": "BANK", "account_bank": "工商银行", "account_number": "6222000000000000" }
    }))
    .await
    .unwrap();
  assert_eq!(submitted.applyment_id, 20_000_000_001);

  let by_code = client.apply4_sub_query_by_business_code("BIZ_1").await.unwrap();
  assert_eq!(by_code.applyment_state, "NEED_SIGN");
  assert_eq!(by_code.sub_mchid, "1900000109");
  assert_eq!(by_code.sign_url, "https://pay.weixin.qq.com/sign");
  assert_eq!(by_code.audit_detail[0].field, "id_card_name");

  let by_id = client.apply4_sub_query_by_apply_id("20000000001").await.unwrap();
  assert_eq!(by_id.business_code, "BIZ_1");

  // Sync modification returns 204 and no body.
  let modified = client
    .apply4_sub_modify_settlement(
      "1900000109",
      serde_json::json!({
        "account_type": "BANK",
        "account_bank": "工商银行",
        "account_number": "6222000000000000"
      }),
    )
    .await
    .unwrap();
  assert_eq!(modified.application_no, "");

  // Async modification returns 200 with application_no.
  let async_modified = client
    .apply4_sub_modify_settlement(
      "1900000109",
      serde_json::json!({
        "modify_mode": "ASYNC",
        "account_type": "BANK",
        "account_bank": "工商银行",
        "account_number": "6222000000000000"
      }),
    )
    .await
    .unwrap();
  assert_eq!(async_modified.application_no, "APP_NO_1");

  let settlement = client.apply4_sub_query_settlement("1900000109").await.unwrap();
  assert_eq!(settlement.verify_result, "VERIFIED");
  assert_eq!(settlement.bank_branch_id, "102584000001");

  let application = client
    .apply4_sub_query_settlement_application("1900000109", "APP_NO_1")
    .await
    .unwrap();
  assert_eq!(application.account_name, "测试商户");
  assert_eq!(application.verify_finish_time, "2024-01-01T12:00:00+08:00");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v3/applyment4sub/applyment/");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["business_code"], "BIZ_1");
  assert_eq!(sent["subject_info"]["subject_type"], "ENTERPRISE");
  assert_eq!(
    captured[1].path,
    "/v3/applyment4sub/applyment/business_code/BIZ_1"
  );
  assert_eq!(
    captured[2].path,
    "/v3/applyment4sub/applyment/applyment_id/20000000001"
  );
  assert_eq!(captured[3].method, "POST");
  assert_eq!(
    captured[3].path,
    "/v3/apply4sub/sub_merchants/1900000109/modify-settlement"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[3].body).unwrap();
  assert_eq!(sent["account_number"], "6222000000000000");
  assert!(sent.get("modify_mode").is_none());
  let sent: serde_json::Value = serde_json::from_str(&captured[4].body).unwrap();
  assert_eq!(sent["modify_mode"], "ASYNC");
  assert_eq!(
    captured[5].path,
    "/v3/apply4sub/sub_merchants/1900000109/settlement"
  );
  assert_eq!(
    captured[6].path,
    "/v3/apply4sub/sub_merchants/1900000109/application/APP_NO_1"
  );
}

#[tokio::test]
async fn transfer_authorization_flow() {
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"out_bill_no":"BILL_1","transfer_bill_no":"WX_BILL_1","create_time":"2024-01-01T12:00:00+08:00","state":"ACCEPTED","package_info":"package=pre_auth","user_display_name":"张三","out_authorization_no":"AUTH_NO_1"}"#,
    ),
    (
      200,
      r#"{"out_authorization_no":"AUTH_NO_1","state":"WAIT_USER_CONFIRM","create_time":"2024-01-01T12:00:00+08:00","package_info":"package=auth"}"#,
    ),
    (
      200,
      r#"{"out_authorization_no":"AUTH_NO_1","appid":"wx1234567890abcdef","openid":"o_openid_1","user_display_name":"张三","authorization_id":"WX_AUTH_1","state":"AUTHORIZED","authorize_time":"2024-01-01T12:05:00+08:00","transfer_scene_id":"1000","user_recv_perception":"现金","create_time":"2024-01-01T12:00:00+08:00","package_info":"package=display"}"#,
    ),
    (
      200,
      r#"{"out_authorization_no":"AUTH_NO_1","appid":"wx1234567890abcdef","openid":"o_openid_1","authorization_id":"WX_AUTH_1","state":"CLOSED","close_info":{"close_time":"2024-01-02T12:00:00+08:00","close_reason":"USER_CLOSE"}}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let pre = client
    .transfer_pre_transfer_with_auth(serde_json::json!({
      "appid": APP_ID,
      "out_bill_no": "BILL_1",
      "transfer_scene_id": "1000",
      "openid": "o_openid_1",
      "transfer_amount": 100,
      "transfer_remark": "佣金",
      "notify_url": "https://merchant.example.com/transfer/notify",
      "out_authorization_no": "AUTH_NO_1",
      "user_display_name": "张三"
    }))
    .await
    .unwrap();
  assert_eq!(pre.out_bill_no, "BILL_1");
  assert_eq!(pre.package_info, "package=pre_auth");
  assert_eq!(pre.out_authorization_no, "AUTH_NO_1");

  let auth = client
    .transfer_user_confirm_auth(serde_json::json!({
      "appid": APP_ID,
      "out_authorization_no": "AUTH_NO_1",
      "openid": "o_openid_1",
      "transfer_scene_id": "1000",
      "user_display_name": "张三"
    }))
    .await
    .unwrap();
  assert_eq!(auth.state, "WAIT_USER_CONFIRM");
  assert_eq!(auth.package_info, "package=auth");

  let queried = client
    .transfer_user_confirm_auth_query("AUTH_NO_1", true)
    .await
    .unwrap();
  assert_eq!(queried.state, "AUTHORIZED");
  assert_eq!(queried.authorization_id, "WX_AUTH_1");
  assert_eq!(queried.package_info, "package=display");

  let closed = client
    .transfer_user_confirm_auth_close("AUTH_NO_1")
    .await
    .unwrap();
  assert_eq!(closed.state, "CLOSED");
  assert_eq!(closed.close_info.as_ref().unwrap().close_reason, "USER_CLOSE");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(
    captured[0].path,
    "/v3/fund-app/mch-transfer/transfer-bills/pre-transfer-with-authorization"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["out_bill_no"], "BILL_1");
  assert_eq!(sent["transfer_amount"], 100);
  assert_eq!(sent["out_authorization_no"], "AUTH_NO_1");
  assert_eq!(captured[1].method, "POST");
  assert_eq!(
    captured[1].path,
    "/v3/fund-app/mch-transfer/user-confirm-authorization"
  );
  assert_eq!(
    captured[2].path,
    "/v3/fund-app/mch-transfer/user-confirm-authorization/out-authorization-no/AUTH_NO_1?is_display_authorization=true"
  );
  assert_eq!(captured[3].method, "POST");
  assert_eq!(
    captured[3].path,
    "/v3/fund-app/mch-transfer/user-confirm-authorization/out-authorization-no/AUTH_NO_1/close"
  );
}

#[tokio::test]
async fn merchant_and_transfer_auth_validation() {
  let (state, _captured) = setup(vec![(200, "{}")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  assert!(
    client
      .apply4_sub_submit(serde_json::json!({ "business_code": "BIZ_1" }))
      .await
      .is_err()
  );
  assert!(client.apply4_sub_query_by_business_code("").await.is_err());
  assert!(client.apply4_sub_query_by_apply_id("").await.is_err());
  assert!(
    client
      .apply4_sub_modify_settlement("1900000109", serde_json::json!({ "account_type": "BANK" }))
      .await
      .is_err()
  );
  assert!(client.apply4_sub_query_settlement("").await.is_err());
  assert!(
    client
      .apply4_sub_query_settlement_application("1900000109", "")
      .await
      .is_err()
  );
  assert!(
    client
      .transfer_pre_transfer_with_auth(serde_json::json!({ "appid": APP_ID }))
      .await
      .is_err()
  );
  assert!(
    client
      .transfer_user_confirm_auth(serde_json::json!({ "appid": APP_ID }))
      .await
      .is_err()
  );
  assert!(client.transfer_user_confirm_auth_query("", false).await.is_err());
  assert!(client.transfer_user_confirm_auth_close("").await.is_err());
}
