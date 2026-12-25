//! End-to-end tests for WeChat Pay API v3 pay-gift activity (支付有礼) APIs.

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

fn activity_json() -> &'static str {
  r##"{"activity_id":"ACT_1","activity_type":"FULL_SEND_ACTIVITY","activity_base_info":{"activity_name":"满额送券","activity_second_title":"支付满100送10元券","merchant_logo_url":"https://example.com/logo.png","background_color":"#FFFFFF","begin_time":"2024-01-01T00:00:00+08:00","end_time":"2024-02-01T00:00:00+08:00","available_periods":{"available_time":[{"begin_time":"2024-01-01T00:00:00+08:00","end_time":"2024-02-01T00:00:00+08:00"}],"available_day_time":[{"begin_day_time":"0000","end_day_time":"2359"}]},"out_request_no":"REQ_1","delivery_purpose":"OFF_LINE_PAYMENT","mini_programs_appid":"wx_mini","mini_programs_path":"pages/index"},"award_send_rule":{"full_send_rule":{"transaction_amount_minimum":10000,"send_content":"满100送10元券","award_type":"COUPON","award_list":[{"stock_id":"STOCK_1","original_image_url":"https://example.com/original.png","thumbnail_url":"https://example.com/thumb.png"}],"merchant_option":"ALL"}},"advanced_setting":{"delivery_user_category":"NEW_USER","merchant_member_appid":"wx_member","payment_mode":{"payment_scene_list":["OFFLINE","MINI_PROGRAM"]},"payment_method_information":{"payment_method":"CASH","bank_abbreviation":"ICBC"},"goods_tags":["tag1"]},"activity_status":"RUNNING","creator_merchant_id":"1900000001","belong_merchant_id":"1900000001","create_time":"2024-01-01T12:00:00+08:00","update_time":"2024-01-02T12:00:00+08:00"}"##
}

#[tokio::test]
async fn pay_gift_activity_create_list_detail_goods_terminate() {
  let detail = activity_json();
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"activity_id":"ACT_1","create_time":"2024-01-01T12:00:00+08:00"}"#,
    ),
    (
      200,
      format!(r#"{{"data":[{detail}],"total_count":1,"offset":0,"limit":10}}"#).as_str(),
    ),
    (200, detail),
    (
      200,
      r#"{"data":[{"goods_id":"GOODS_1","create_time":"2024-01-01T12:00:00+08:00","update_time":"2024-01-02T12:00:00+08:00"}],"total_count":1,"offset":0,"limit":10,"activity_id":"ACT_1"}"#,
    ),
    (
      200,
      r#"{"activity_id":"ACT_1","terminate_time":"2024-01-10T12:00:00+08:00"}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .pay_gift_activity_create(serde_json::json!({
      "activity_base_info": {
        "activity_name": "满额送券",
        "activity_second_title": "支付满100送10元券",
        "merchant_logo_url": "https://example.com/logo.png",
        "background_color": "#FFFFFF",
        "begin_time": "2024-01-01T00:00:00+08:00",
        "end_time": "2024-02-01T00:00:00+08:00",
        "out_request_no": "REQ_1",
        "delivery_purpose": "OFF_LINE_PAYMENT"
      },
      "award_send_rule": {
        "full_send_rule": {
          "transaction_amount_minimum": 10_000,
          "send_content": "满100送10元券",
          "award_type": "COUPON",
          "award_list": [{ "stock_id": "STOCK_1" }],
          "merchant_option": "ALL"
        }
      }
    }))
    .await
    .unwrap();
  assert_eq!(created.activity_id, "ACT_1");

  let list = client
    .pay_gift_activity_list(&[("offset", "0"), ("limit", "10"), ("activity_status", "RUNNING")])
    .await
    .unwrap();
  assert_eq!(list.total_count, 1);
  let item = &list.data[0];
  assert_eq!(item.activity_id, "ACT_1");
  assert_eq!(item.activity_status, "RUNNING");
  assert_eq!(
    item.activity_base_info.as_ref().unwrap().activity_name,
    "满额送券"
  );
  assert_eq!(
    item
      .award_send_rule
      .as_ref()
      .unwrap()
      .full_send_rule
      .as_ref()
      .unwrap()
      .transaction_amount_minimum,
    10_000
  );
  assert_eq!(
    item
      .advanced_setting
      .as_ref()
      .unwrap()
      .payment_mode
      .as_ref()
      .unwrap()
      .payment_scene_list
      .len(),
    2
  );

  let detail = client.pay_gift_activity_detail("ACT_1").await.unwrap();
  assert_eq!(detail.activity_id, "ACT_1");
  assert_eq!(detail.creator_merchant_id, MCH_ID);
  assert_eq!(
    detail
      .award_send_rule
      .as_ref()
      .unwrap()
      .full_send_rule
      .as_ref()
      .unwrap()
      .award_list[0]
      .stock_id,
    "STOCK_1"
  );
  assert_eq!(
    detail
      .advanced_setting
      .as_ref()
      .unwrap()
      .payment_method_information
      .as_ref()
      .unwrap()
      .bank_abbreviation,
    "ICBC"
  );

  let goods = client
    .pay_gift_activity_goods("ACT_1", &[("offset", "0"), ("limit", "10")])
    .await
    .unwrap();
  assert_eq!(goods.activity_id, "ACT_1");
  assert_eq!(goods.data[0].goods_id, "GOODS_1");

  let terminated = client.pay_gift_activity_terminate("ACT_1").await.unwrap();
  assert_eq!(terminated.activity_id, "ACT_1");
  assert_eq!(terminated.terminate_time, "2024-01-10T12:00:00+08:00");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(
    captured[0].path,
    "/v3/marketing/paygiftactivity/unique-threshold-activity"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["activity_base_info"]["activity_name"], "满额送券");
  assert_eq!(
    sent["award_send_rule"]["full_send_rule"]["transaction_amount_minimum"],
    10_000
  );
  assert_eq!(
    captured[1].path,
    "/v3/marketing/paygiftactivity/activities?offset=0&limit=10&activity_status=RUNNING"
  );
  assert_eq!(captured[2].path, "/v3/marketing/paygiftactivity/activities/ACT_1");
  assert_eq!(
    captured[3].path,
    "/v3/marketing/paygiftactivity/activities/ACT_1/goods?offset=0&limit=10"
  );
  assert_eq!(captured[4].method, "POST");
  assert_eq!(
    captured[4].path,
    "/v3/marketing/paygiftactivity/activities/ACT_1/terminate"
  );
}

#[tokio::test]
async fn pay_gift_activity_merchants_list_add_delete() {
  let (state, captured) = setup(vec![
    (
      200,
      r#"{"data":[{"mchid":"1900000001","merchant_name":"测试商户","create_time":"2024-01-01T12:00:00+08:00","update_time":"2024-01-02T12:00:00+08:00"}],"total_count":1,"offset":0,"limit":10,"activity_id":"ACT_1"}"#,
    ),
    (
      200,
      r#"{"activity_id":"ACT_1","invalid_merchant_id_list":[{"mchid":"1900000002","invalid_reason":"INVALID_MERCHANT"}],"add_time":"2024-01-03T12:00:00+08:00"}"#,
    ),
    (
      200,
      r#"{"activity_id":"ACT_1","delete_time":"2024-01-04T12:00:00+08:00"}"#,
    ),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let merchants = client
    .pay_gift_activity_merchants("ACT_1", &[("offset", "0"), ("limit", "10")])
    .await
    .unwrap();
  assert_eq!(merchants.activity_id, "ACT_1");
  assert_eq!(merchants.data[0].mchid, MCH_ID);

  let added = client
    .pay_gift_activity_merchant_add(
      "ACT_1",
      serde_json::json!({
        "merchant_id_list": ["1900000001", "1900000002"],
        "add_request_no": "ADD_1"
      }),
    )
    .await
    .unwrap();
  assert_eq!(added.add_time, "2024-01-03T12:00:00+08:00");
  assert_eq!(added.invalid_merchant_id_list[0].mchid, "1900000002");
  assert_eq!(
    added.invalid_merchant_id_list[0].invalid_reason,
    "INVALID_MERCHANT"
  );

  let deleted = client
    .pay_gift_activity_merchant_delete(
      "ACT_1",
      serde_json::json!({
        "merchant_id_list": ["1900000001"],
        "delete_request_no": "DEL_1"
      }),
    )
    .await
    .unwrap();
  assert_eq!(deleted.delete_time, "2024-01-04T12:00:00+08:00");

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].path,
    "/v3/marketing/paygiftactivity/activities/ACT_1/merchants?offset=0&limit=10"
  );
  assert_eq!(captured[1].method, "POST");
  assert_eq!(
    captured[1].path,
    "/v3/marketing/paygiftactivity/activities/ACT_1/merchants/add"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[1].body).unwrap();
  assert_eq!(sent["add_request_no"], "ADD_1");
  assert_eq!(sent["merchant_id_list"].as_array().unwrap().len(), 2);
  assert_eq!(captured[2].method, "POST");
  assert_eq!(
    captured[2].path,
    "/v3/marketing/paygiftactivity/activities/ACT_1/merchants/delete"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(sent["delete_request_no"], "DEL_1");
}

#[tokio::test]
async fn pay_gift_activity_validation() {
  let (state, _captured) = setup(vec![(200, "{}")]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  assert!(
    client
      .pay_gift_activity_create(serde_json::json!({ "activity_base_info": {} }))
      .await
      .is_err()
  );
  assert!(client.pay_gift_activity_detail("").await.is_err());
  assert!(client.pay_gift_activity_goods("", &[]).await.is_err());
  assert!(client.pay_gift_activity_terminate(" ").await.is_err());
  assert!(client.pay_gift_activity_merchants("", &[]).await.is_err());
  assert!(
    client
      .pay_gift_activity_merchant_add("ACT_1", serde_json::json!({ "merchant_id_list": ["M1"] }))
      .await
      .is_err()
  );
  assert!(
    client
      .pay_gift_activity_merchant_delete("ACT_1", serde_json::json!({ "delete_request_no": "D1" }))
      .await
      .is_err()
  );
}
