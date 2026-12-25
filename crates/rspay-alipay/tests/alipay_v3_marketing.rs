//! End-to-end tests for the Alipay OpenAPI v3 marketing endpoints: order
//! voucher activities, activity delivery, material upload, cash campaigns,
//! member cards and the v3 offline/item uploads.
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
use rspay_alipay::v3::{AUTH_SCHEMA, AlipayV3Client};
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
async fn order_voucher_activity_lifecycle() {
  let (state, captured) = state_for(&[
    r#"{"activity_id":"ACT_1","voucher_available_scope_result_info":{"voucher_available_geography_scope_result_info":{"available_geography_shop_result_info":{"success_available_shop_ids":["SHOP_1"],"fail_available_shop_infos":[{"shop_id":"SHOP_2","fail_reasons":["NOT_EXIST"],"fail_message":"门店不存在"}]}}},"voucher_use_rule_result":{"voucher_max_use_times":1}}"#,
    r#"{"success_count":2,"fail_count":1,"success_voucher_code_list":["CODE_1","CODE_2"],"fail_voucher_code_detail_list":[{"voucher_code":"CODE_3","error_code":"INVALID","error_msg":"无效券码"}]}"#,
    r#"{"voucher_available_scope_result_info":{"voucher_available_geography_scope_result_info":{"available_geography_shop_result_info":{"success_available_shop_ids":["SHOP_3"]}}}}"#,
    r"{}",
    r"{}",
    r#"{"activity_id":"ACT_1","voucher_use_detail_result_info":{"voucher_max_un_use_times":2}}"#,
    r#"{"activity_id":"ACT_1","voucher_use_detail_result_info":{"voucher_max_un_use_times":3}}"#,
    r#"{"activity_id":"ACT_1","activity_name":"商家券","activity_status":"ACTIVE","activity_operation_status":"MODIFYING","publish_start_time":"2024-01-01 00:00:00","publish_end_time":"2024-02-01 00:00:00","activity_base_info":{"activity_id":"ACT_1","activity_status":"ACTIVE"},"voucher_send_mode_info":{"voucher_send_mode":"PUBLIC"},"voucher_deduct_info":{"voucher_type":"FIX_VOUCHER","fix_voucher_info":{"amount":"5.00","floor_amount":"100.00"}},"voucher_available_scope_info":{"voucher_available_geography_scope_info":{"available_geography_scope_type":"SHOP","available_geography_shop_info":{"available_shop_ids":["SHOP_1"]}}},"voucher_use_rule_info":{"voucher_max_use_times":1},"voucher_display_pattern_info":{"brand_name":"rspay"},"voucher_customer_guide_info":{"voucher_use_guide_info":{"use_guide_mode":["MINI_APP"]}},"voucher_inventory_info":{"send_count":3,"use_count":1}}"#,
    r#"{"success_count":2}"#,
    r#"{"user_id":"2088100000000001","consult_result_info_list":[{"activity_id":"ACT_1","consult_result_code":"CONSULT_SUCCESS"}]}"#,
    r#"{"activity_lite_infos":[{"activity_base_info":{"activity_id":"ACT_1","activity_status":"ACTIVE"},"voucher_deduct_info":{"voucher_type":"FIX_VOUCHER"}}],"page_num":1,"page_size":10,"total_size":"1"}"#,
    r#"{"user_voucher_infos":[{"user_voucher_base_info":{"voucher_id":"V_1","voucher_code":"CODE_1","voucher_name":"满100减10","voucher_status":"SENDED"},"activity_base_info":{"activity_id":"ACT_1"}}],"page_num":1,"page_size":10,"total_size":1}"#,
    r#"{"user_voucher_base_info":{"voucher_id":"V_1","voucher_code":"CODE_1","voucher_status":"SENDED","voucher_max_use_times":1,"voucher_used_times":0},"activity_base_info":{"activity_id":"ACT_1"},"voucher_deduct_info":{"voucher_type":"FIX_VOUCHER"}}"#,
    r#"{"activity_id":"ACT_1","app_infos":[{"mini_app_id":"2021000000000002"}],"page_num":1,"page_size":10,"total_size":1}"#,
    r#"{"activity_id":"ACT_1","shop_infos":[{"shop_id":"SHOP_1","shop_type":"ALIPAY","shop_name":"门店","longitude":"120.1","latitude":"30.2"}],"page_num":1,"page_size":10,"total_size":1}"#,
    r#"{"activity_id":"ACT_1","app_item_infos":[{"item_id":"ITEM_1","item_use_type":"APP","mini_app_id":"2021000000000002"}],"goods_infos":[{"goods_id":"GOODS_1","goods_use_type":"ALL"}],"page_num":1,"page_size":10,"total_size":1}"#,
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .marketing_activity_order_voucher_create(serde_json::json!({
      "out_biz_no": "OUT_1",
      "merchant_access_mode": "SELF_MODE",
      "activity_base_info": { "activity_name": "商家券" },
      "voucher_send_mode_info": {},
      "voucher_deduct_info": {},
      "voucher_available_scope_info": {},
      "voucher_use_rule_info": {},
      "voucher_customer_guide_info": {},
      "voucher_display_pattern_info": {}
    }))
    .await
    .unwrap();
  assert_eq!(created.activity_id.as_deref(), Some("ACT_1"));
  let scope = created.voucher_available_scope_result_info.as_ref().unwrap();
  let shop_result = scope
    .voucher_available_geography_scope_result_info
    .as_ref()
    .unwrap()
    .available_geography_shop_result_info
    .as_ref()
    .unwrap();
  assert_eq!(shop_result.success_available_shop_ids, vec!["SHOP_1".to_string()]);
  assert_eq!(
    shop_result.fail_available_shop_infos[0].fail_reasons,
    vec!["NOT_EXIST".to_string()]
  );
  assert_eq!(
    created.voucher_use_rule_result.as_ref().unwrap()["voucher_max_use_times"],
    1
  );

  let deposited = client
    .marketing_activity_order_voucher_code_deposit(
      "ACT_1",
      serde_json::json!({
        "voucher_codes": ["CODE_1", "CODE_2", "CODE_3"],
        "out_biz_no": "OUT_2",
        "merchant_access_mode": "SELF_MODE"
      }),
    )
    .await
    .unwrap();
  assert_eq!(deposited.success_count, 2);
  assert_eq!(deposited.fail_count, 1);
  assert_eq!(
    deposited.success_voucher_code_list,
    vec!["CODE_1".to_string(), "CODE_2".to_string()]
  );
  assert_eq!(deposited.fail_voucher_code_detail_list[0].error_code, "INVALID");

  let modified = client
    .marketing_activity_order_voucher_modify(
      "ACT_1",
      serde_json::json!({
        "out_biz_no": "OUT_3",
        "merchant_access_mode": "SELF_MODE",
        "activity_base_info": { "activity_name": "商家券2" }
      }),
    )
    .await
    .unwrap();
  assert_eq!(
    modified
      .voucher_available_scope_result_info
      .as_ref()
      .unwrap()
      .voucher_available_geography_scope_result_info
      .as_ref()
      .unwrap()
      .available_geography_shop_result_info
      .as_ref()
      .unwrap()
      .success_available_shop_ids,
    vec!["SHOP_3".to_string()]
  );

  client
    .marketing_activity_order_voucher_stop(
      "ACT_1",
      serde_json::json!({
        "out_biz_no": "OUT_4",
        "merchant_access_mode": "SELF_MODE"
      }),
    )
    .await
    .unwrap();

  client
    .marketing_activity_order_voucher_append(
      "ACT_1",
      serde_json::json!({
        "out_biz_no": "OUT_5",
        "merchant_access_mode": "SELF_MODE",
        "voucher_quantity": 10
      }),
    )
    .await
    .unwrap();

  let used = client
    .marketing_activity_order_voucher_use(
      "ACT_1",
      "CODE_1",
      serde_json::json!({
        "biz_dt": "2024-01-01 12:00:00",
        "trade_channel": "ALIPAY",
        "total_fee": "100.00",
        "out_biz_no": "OUT_6"
      }),
    )
    .await
    .unwrap();
  assert_eq!(used.activity_id.as_deref(), Some("ACT_1"));
  assert_eq!(
    used
      .voucher_use_detail_result_info
      .as_ref()
      .unwrap()
      .voucher_max_un_use_times,
    2
  );

  let refunded = client
    .marketing_activity_order_voucher_refund(
      "ACT_1",
      "CODE_1",
      serde_json::json!({
        "biz_dt": "2024-01-01 12:30:00",
        "total_fee": "100.00",
        "out_biz_no": "OUT_7"
      }),
    )
    .await
    .unwrap();
  assert_eq!(
    refunded
      .voucher_use_detail_result_info
      .as_ref()
      .unwrap()
      .voucher_max_un_use_times,
    3
  );

  let queried = client
    .marketing_activity_order_voucher_query(&query(&[
      ("activity_id", "ACT_1"),
      ("merchant_access_mode", "SELF_MODE"),
    ]))
    .await
    .unwrap();
  assert_eq!(queried.activity_id.as_deref(), Some("ACT_1"));
  assert_eq!(queried.activity_status.as_deref(), Some("ACTIVE"));
  assert_eq!(queried.activity_base_info.as_ref().unwrap().activity_id, "ACT_1");
  assert_eq!(queried.voucher_inventory_info.as_ref().unwrap().send_count, 3);
  assert_eq!(
    queried.voucher_deduct_info.as_ref().unwrap().voucher_type,
    "FIX_VOUCHER"
  );

  let counted = client
    .marketing_activity_order_voucher_code_count("ACT_1", &query(&[("merchant_access_mode", "SELF_MODE")]))
    .await
    .unwrap();
  assert_eq!(counted.success_count, 2);

  let consult = client
    .marketing_activity_consult(serde_json::json!({
      "consult_activity_info_list": [{ "activity_id": "ACT_1" }],
      "merchant_access_mode": "SELF_MODE"
    }))
    .await
    .unwrap();
  assert_eq!(consult.user_id.as_deref(), Some("2088100000000001"));
  assert_eq!(
    consult.consult_result_info_list[0].consult_result_code,
    "CONSULT_SUCCESS"
  );

  let batch = client
    .marketing_activity_batch_query(serde_json::json!({
      "page_num": 1,
      "page_size": 10,
      "merchant_access_mode": "SELF_MODE"
    }))
    .await
    .unwrap();
  assert_eq!(batch.activity_lite_infos.len(), 1);
  assert_eq!(batch.total_size, "1");

  let user_vouchers = client
    .marketing_activity_query_user_batch_query_voucher(&query(&[
      ("auth_token", "AUTH_TOKEN_1"),
      ("belong_merchant_id", "2088100000000001"),
      ("merchant_access_mode", "SELF_MODE"),
      ("page_num", "1"),
      ("page_size", "10"),
      ("user_id", "2088100000000002"),
    ]))
    .await
    .unwrap();
  assert_eq!(user_vouchers.total_size, 1);
  assert_eq!(
    user_vouchers.user_voucher_infos[0]
      .user_voucher_base_info
      .as_ref()
      .unwrap()
      .voucher_code,
    "CODE_1"
  );

  let user_voucher = client
    .marketing_activity_query_user_query_voucher(&query(&[
      ("merchant_access_mode", "SELF_MODE"),
      ("user_id", "2088100000000002"),
      ("voucher_id", "V_1"),
    ]))
    .await
    .unwrap();
  assert_eq!(
    user_voucher.user_voucher_base_info.as_ref().unwrap().voucher_id,
    "V_1"
  );

  let apps = client
    .marketing_activity_query_app_batch_query(
      "ACT_1",
      &query(&[
        ("merchant_access_mode", "SELF_MODE"),
        ("page_num", "1"),
        ("page_size", "10"),
      ]),
    )
    .await
    .unwrap();
  assert_eq!(apps.app_infos[0].mini_app_id, "2021000000000002");

  let shops = client
    .marketing_activity_query_shop_batch_query("ACT_1", &query(&[("page_num", "1"), ("page_size", "10")]))
    .await
    .unwrap();
  assert_eq!(shops.shop_infos[0].shop_name, "门店");

  let goods = client
    .marketing_activity_query_goods_batch_query("ACT_1", &query(&[("page_num", "1"), ("page_size", "10")]))
    .await
    .unwrap();
  assert_eq!(goods.app_item_infos[0].item_id, "ITEM_1");
  assert_eq!(goods.goods_infos[0].goods_id, "GOODS_1");

  let captured = captured.lock().unwrap();
  let seen: Vec<(&str, &str)> = captured
    .iter()
    .map(|c| (c.method.as_str(), c.path_and_query.as_str()))
    .collect();
  assert_eq!(
    seen,
    vec![
      ("POST", "/v3/alipay/marketing/ordervoucher/activity"),
      (
        "POST",
        "/v3/alipay/marketing/ordervoucher/activity/ACT_1/voucher/codedeposit"
      ),
      ("PATCH", "/v3/alipay/marketing/ordervoucher/activity/ACT_1"),
      ("PATCH", "/v3/alipay/marketing/ordervoucher/activity/ACT_1/stop"),
      ("PATCH", "/v3/alipay/marketing/ordervoucher/activity/ACT_1/append"),
      (
        "POST",
        "/v3/alipay/marketing/ordervoucher/activity/ACT_1/voucher/CODE_1/use"
      ),
      (
        "POST",
        "/v3/alipay/marketing/ordervoucher/activity/ACT_1/voucher/CODE_1/refund"
      ),
      (
        "GET",
        "/v3/alipay/marketing/activity/ordervoucher/query?activity_id=ACT_1&merchant_access_mode=SELF_MODE"
      ),
      (
        "GET",
        "/v3/alipay/marketing/ordervoucher/activity/ACT_1/voucher/codecount?merchant_access_mode=SELF_MODE"
      ),
      ("POST", "/v3/alipay/marketing/activity/consult"),
      ("POST", "/v3/alipay/marketing/activity/batchquery"),
      (
        "GET",
        "/v3/alipay/marketing/activity/ordervoucher/user/batchqueryvoucher?auth_token=AUTH_TOKEN_1&belong_merchant_id=2088100000000001&merchant_access_mode=SELF_MODE&page_num=1&page_size=10&user_id=2088100000000002"
      ),
      (
        "GET",
        "/v3/alipay/marketing/activity/ordervoucher/user/voucher?merchant_access_mode=SELF_MODE&user_id=2088100000000002&voucher_id=V_1"
      ),
      (
        "GET",
        "/v3/alipay/marketing/activity/ACT_1/app/batchquery?merchant_access_mode=SELF_MODE&page_num=1&page_size=10"
      ),
      (
        "GET",
        "/v3/alipay/marketing/activity/ACT_1/shop/batchquery?page_num=1&page_size=10"
      ),
      (
        "GET",
        "/v3/alipay/marketing/activity/ACT_1/goods/batchquery?page_num=1&page_size=10"
      ),
    ]
  );
  let create_body: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(create_body["out_biz_no"], "OUT_1");
  assert_eq!(create_body["merchant_access_mode"], "SELF_MODE");
  let use_body: serde_json::Value = serde_json::from_str(&captured[5].body).unwrap();
  assert_eq!(use_body["trade_channel"], "ALIPAY");
  assert_eq!(use_body["total_fee"], "100.00");
}

#[tokio::test]
async fn delivery_and_material_upload() {
  let (state, captured) = state_for(&[
    r#"{"delivery_id":"DELIVERY_1","delivery_guide_preview_url":"alipays://preview"}"#,
    r#"{"delivery_id":"DELIVERY_1","delivery_status":"ACTIVE","delivery_booth_code":"PUBLIC_UNION","delivery_error_msg":"","delivery_base_info":{"delivery_name":"推广","delivery_begin_time":"2024-01-01 00:00:00","delivery_end_time":"2024-02-01 00:00:00","delivery_material":{"delivery_single_material":{"delivery_image":"RES_1"}}},"delivery_play_config":{"delivery_single_send_config":{"delivery_content_info":{"delivery_content_type":"ACTIVITY","delivery_activity_content":{"activity_id":"ACT_1"}},"delivery_content_config":{"delivery_send_guide":{"delivery_guide_url":"https://guide.example.com"}}}},"delivery_target_rule":{"delivery_city_code_rule":{"city_codes":["310100"],"all_city":false},"delivery_recall_mode":"CITY_RECALL"}}"#,
    r#"{"delivery_id":"DELIVERY_1"}"#,
    r#"{"resource_id":"RES_1","resource_enhance":false,"resource_url":"https://img.alipay.com/RES_1.png"}"#,
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .marketing_activity_delivery_create(serde_json::json!({
      "delivery_booth_code": "PUBLIC_UNION",
      "out_biz_no": "OUT_1",
      "delivery_base_info": { "delivery_name": "推广" },
      "delivery_play_config": {},
      "delivery_target_rule": {},
      "merchant_access_mode": "SELF_MODE"
    }))
    .await
    .unwrap();
  assert_eq!(created.delivery_id.as_deref(), Some("DELIVERY_1"));
  assert_eq!(
    created.delivery_guide_preview_url.as_deref(),
    Some("alipays://preview")
  );

  let queried = client
    .marketing_activity_delivery_query(
      "DELIVERY_1",
      serde_json::json!({ "merchant_access_mode": "SELF_MODE" }),
    )
    .await
    .unwrap();
  assert_eq!(queried.delivery_status.as_deref(), Some("ACTIVE"));
  let base_info = queried.delivery_base_info.as_ref().unwrap();
  assert_eq!(base_info.delivery_name, "推广");
  assert_eq!(
    base_info
      .delivery_material
      .as_ref()
      .unwrap()
      .delivery_single_material
      .as_ref()
      .unwrap()
      .delivery_image,
    "RES_1"
  );
  let single = queried
    .delivery_play_config
    .as_ref()
    .unwrap()
    .delivery_single_send_config
    .as_ref()
    .unwrap();
  assert_eq!(
    single
      .delivery_content_info
      .as_ref()
      .unwrap()
      .delivery_activity_content
      .as_ref()
      .unwrap()
      .activity_id,
    "ACT_1"
  );
  assert_eq!(
    single
      .delivery_content_config
      .as_ref()
      .unwrap()
      .delivery_send_guide
      .as_ref()
      .unwrap()
      .delivery_guide_url,
    "https://guide.example.com"
  );
  let rule = queried.delivery_target_rule.as_ref().unwrap();
  assert_eq!(rule.delivery_recall_mode, "CITY_RECALL");
  assert_eq!(
    rule.delivery_city_code_rule.as_ref().unwrap().city_codes,
    vec!["310100".to_string()]
  );

  let stopped = client
    .marketing_activity_delivery_stop("DELIVERY_1", serde_json::json!({ "out_biz_no": "OUT_2" }))
    .await
    .unwrap();
  assert_eq!(stopped.delivery_id.as_deref(), Some("DELIVERY_1"));

  let uploaded = client
    .marketing_material_image_upload(
      serde_json::json!({ "file_key": "PROMO_VOUCHER_IMAGE", "merchant_access_mode": "SELF_MODE" }),
      "logo.png",
      "image/png",
      b"PNGDATA",
    )
    .await
    .unwrap();
  assert_eq!(uploaded.resource_id.as_deref(), Some("RES_1"));
  assert!(!uploaded.resource_enhance);
  assert_eq!(
    uploaded.resource_url.as_deref(),
    Some("https://img.alipay.com/RES_1.png")
  );

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path_and_query, "/v3/alipay/marketing/delivery");
  assert_eq!(captured[1].method, "POST");
  assert_eq!(
    captured[1].path_and_query,
    "/v3/alipay/marketing/delivery/DELIVERY_1/query"
  );
  assert_eq!(captured[2].method, "PATCH");
  assert_eq!(
    captured[2].path_and_query,
    "/v3/alipay/marketing/delivery/DELIVERY_1/stop"
  );
  let stop_body: serde_json::Value = serde_json::from_str(&captured[2].body).unwrap();
  assert_eq!(stop_body["out_biz_no"], "OUT_2");

  let upload = &captured[3];
  assert_eq!(upload.method, "POST");
  assert_eq!(upload.path_and_query, "/v3/alipay/marketing/material/image");
  assert!(upload.content_type.starts_with("multipart/form-data; boundary="));
  assert!(upload.body.contains("name=\"data\""));
  assert!(upload.body.contains("\"file_key\":\"PROMO_VOUCHER_IMAGE\""));
  assert!(
    upload
      .body
      .contains("name=\"file_content\"; filename=\"logo.png\"")
  );
  assert!(upload.body.contains("PNGDATA"));
}

#[tokio::test]
async fn cash_campaign_and_order_voucher_consult() {
  let (state, captured) = state_for(&[
    r#"{"crowd_no":"CROWD_1","pay_url":"https://example.com/pay","origin_crowd_no":"CROWD_1"}"#,
    r#"{"trigger_result":"SUCCESS","prize_amount":"1.00","repeat_trigger_flag":"false","coupon_name":"现金红包","prize_msg":"恭喜获得现金红包","biz_no":"BIZ_1","out_biz_no":"OUT_1"}"#,
    r"{}",
    r#"{"page_size":"10","camp_list":[{"crowd_no":"CROWD_1","origin_crowd_no":"CROWD_1","camp_status":"STOPPED","coupon_name":"现金红包"}],"page_index":"1","total_size":"1"}"#,
    r#"{"crowd_no":"CROWD_1","coupon_name":"现金红包","prize_msg":"恭喜获得现金红包","prize_type":"FIXED","start_time":"2024-01-01 00:00:00","end_time":"2024-02-01 00:00:00","total_amount":100.0,"send_amount":10.0,"total_num":100,"total_count":10,"origin_crowd_no":"CROWD_1","camp_status":"STOPPED"}"#,
    r#"{"optimal_total_promo_amount":"10.00","voucher_consult_list":[{"voucher_id":"V1","voucher_name":"满100减10","voucher_type":"ALIPAY_FIX_VOUCHER","promo_type":"FULL_REDUCTION","promo_amount":"10.00","optimal":true,"threshold_amount":"100.00","reduction_amount":"10.00","promo_text":"满100减10","item_promo_info":{"item_name":"商品","item_consult_list":[{"item_id":"ITEM_1","promo_amount":"10.00","promo_count":"1"}]}}]}"#,
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .marketing_campaign_cash_create(serde_json::json!({
      "coupon_name": "现金红包",
      "prize_type": "FIXED",
      "total_money": "100.00",
      "total_num": 100,
      "prize_msg": "恭喜获得现金红包",
      "start_time": "2024-01-01 00:00:00",
      "end_time": "2024-02-01 00:00:00"
    }))
    .await
    .unwrap();
  assert_eq!(created.crowd_no.as_deref(), Some("CROWD_1"));
  assert_eq!(created.pay_url.as_deref(), Some("https://example.com/pay"));

  let triggered = client
    .marketing_campaign_cash_trigger(serde_json::json!({
      "crowd_no": "CROWD_1",
      "user_id": "2088100000000001",
      "out_biz_no": "OUT_1"
    }))
    .await
    .unwrap();
  assert_eq!(triggered.trigger_result.as_deref(), Some("SUCCESS"));
  assert_eq!(triggered.prize_amount.as_deref(), Some("1.00"));
  assert_eq!(triggered.biz_no.as_deref(), Some("BIZ_1"));

  client
    .marketing_campaign_cash_status_modify(serde_json::json!({
      "crowd_no": "CROWD_1",
      "camp_status": "STOPPED"
    }))
    .await
    .unwrap();

  let listed = client
    .marketing_campaign_cash_list_query(&query(&[("page_size", "10"), ("page_index", "1")]))
    .await
    .unwrap();
  assert_eq!(listed.page_size, "10");
  assert_eq!(listed.camp_list.len(), 1);
  assert_eq!(listed.camp_list[0].crowd_no, "CROWD_1");
  assert_eq!(listed.camp_list[0].camp_status, "STOPPED");

  let detail = client
    .marketing_campaign_cash_detail_query(&query(&[("crowd_no", "CROWD_1")]))
    .await
    .unwrap();
  assert_eq!(detail.total_amount, 100.0);
  assert_eq!(detail.send_amount, 10.0);
  assert_eq!(detail.total_count, 10);

  let consult = client
    .marketing_campaign_order_voucher_consult(serde_json::json!({
      "auth_token": "AUTH_TOKEN_1",
      "scene_code": "ONLINE_PAY",
      "order_amount": "120.00"
    }))
    .await
    .unwrap();
  assert_eq!(consult.optimal_total_promo_amount.as_deref(), Some("10.00"));
  let voucher = &consult.voucher_consult_list[0];
  assert_eq!(voucher.voucher_id, "V1");
  assert!(voucher.optimal);
  assert_eq!(voucher.reduction_amount, "10.00");
  let item = voucher.item_promo_info.as_ref().unwrap();
  assert_eq!(item.item_name, "商品");
  assert_eq!(item.item_consult_list[0].item_id, "ITEM_1");

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].path_and_query,
    "/v3/alipay/marketing/campaign/cash/create"
  );
  assert_eq!(
    captured[1].path_and_query,
    "/v3/alipay/marketing/campaign/cash/trigger"
  );
  assert_eq!(
    captured[2].path_and_query,
    "/v3/alipay/marketing/campaign/cash/status/modify"
  );
  assert_eq!(
    captured[3].path_and_query,
    "/v3/alipay/marketing/campaign/cash/list/query?page_index=1&page_size=10"
  );
  assert_eq!(
    captured[4].path_and_query,
    "/v3/alipay/marketing/campaign/cash/detail/query?crowd_no=CROWD_1"
  );
  assert_eq!(
    captured[5].path_and_query,
    "/v3/alipay/marketing/campaign/order/voucher/consult?auth_token=AUTH_TOKEN_1"
  );
  let consult_body: serde_json::Value = serde_json::from_str(&captured[5].body).unwrap();
  assert_eq!(consult_body["scene_code"], "ONLINE_PAY");
  assert_eq!(consult_body["order_amount"], "120.00");
  assert_eq!(consult_body["auth_token"], "AUTH_TOKEN_1");
}

#[tokio::test]
async fn member_card_lifecycle() {
  let (state, captured) = state_for(&[
    r#"{"template_id":"TPL_1"}"#,
    r#"{"access_version":"v2","template_style_info":{"card_show_name":"会员卡","logo_id":"LOGO_1","background_id":"BG_1","brand_name":"rspay"},"card_level_confs":[{"level":"1","level_show_name":"普通会员","level_icon":"ICON_1","level_desc":"普通"}],"template_form_config":{"fields":{"required":["name"],"optional":["phone"]},"open_card_mini_app_id":"2021000000000002"},"spi_app_id":"2021000000000003"}"#,
    r#"{"template_id":"TPL_1"}"#,
    r"{}",
    r#"{"card_info":{"biz_card_no":"BIZ_CARD_1","external_card_no":"EXT_1","open_date":"2024-01-01","valid_date":"2025-01-01","level":"1","point":"100","balance":"10.00","template_id":"TPL_1","mdcode_info":{"code_status":"ACTIVE","code_value":"CODE_1","expire_time":"2024-01-01 00:00:00","time_stamp":1700000000},"front_text_list":[{"label":"等级","value":"普通会员"}],"front_image_id":"IMG_1"},"schema_url":"alipays://schema","pass_id":"PASS_1","paid_outer_card_info":{"action":"OPEN","purchase_info":{"source":"MERCHANT","price":"10.00","action_date":"2024-01-01","out_trade_no":"OUT_1","alipay_trade_no":"2024010122001"},"cycle_info":{"open_status":"OPEN","close_reason":"","cycle_type":"MONTH","alipay_deduct_scene":"PAYMENT","alipay_deduct_product_code":"GENERAL_WITHHOLDING","alipay_deduct_agreement":"2024010100001"}}}"#,
    r#"{"result_code":"SUCCESS"}"#,
    r#"{"biz_serial_no":"SERIAL_1"}"#,
    r#"{"result_code":"SUCCESS"}"#,
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let template = client
    .marketing_card_template_create(serde_json::json!({
      "request_id": "REQ_1",
      "template_style_info": { "card_show_name": "会员卡", "brand_name": "rspay" }
    }))
    .await
    .unwrap();
  assert_eq!(template.template_id.as_deref(), Some("TPL_1"));

  let template_query = client
    .marketing_card_template_query(&query(&[("template_id", "TPL_1")]))
    .await
    .unwrap();
  assert_eq!(template_query.access_version, "v2");
  assert_eq!(
    template_query
      .template_style_info
      .as_ref()
      .unwrap()
      .card_show_name,
    "会员卡"
  );
  assert_eq!(template_query.card_level_confs[0].level_show_name, "普通会员");
  let form = template_query.template_form_config.as_ref().unwrap();
  assert_eq!(form.fields.as_ref().unwrap().required, vec!["name".to_string()]);
  assert_eq!(form.open_card_mini_app_id, "2021000000000002");

  let modified = client
    .marketing_card_template_modify(serde_json::json!({
      "request_id": "REQ_2",
      "template_id": "TPL_1",
      "template_style_info": { "card_show_name": "会员卡2" }
    }))
    .await
    .unwrap();
  assert_eq!(modified.template_id.as_deref(), Some("TPL_1"));

  client
    .marketing_card_form_template_set(serde_json::json!({
      "template_id": "TPL_1",
      "fields": { "required": ["name"] }
    }))
    .await
    .unwrap();

  let card = client
    .marketing_card_query(serde_json::json!({
      "target_card_no_type": "BIZ_CARD",
      "target_card_no": "BIZ_CARD_1"
    }))
    .await
    .unwrap();
  let card_info = card.card_info.as_ref().unwrap();
  assert_eq!(card_info.biz_card_no, "BIZ_CARD_1");
  assert_eq!(card_info.point, "100");
  assert_eq!(card_info.mdcode_info.as_ref().unwrap().code_value, "CODE_1");
  assert_eq!(card_info.front_text_list[0].value, "普通会员");
  assert_eq!(card.schema_url, "alipays://schema");
  assert_eq!(card.pass_id, "PASS_1");
  let paid = card.paid_outer_card_info.as_ref().unwrap();
  assert_eq!(paid.action, "OPEN");
  assert_eq!(
    paid.purchase_info.as_ref().unwrap().alipay_trade_no,
    "2024010122001"
  );
  assert_eq!(
    paid.cycle_info.as_ref().unwrap().alipay_deduct_agreement,
    "2024010100001"
  );

  let updated = client
    .marketing_card_update(serde_json::json!({
      "target_card_no_type": "BIZ_CARD",
      "target_card_no": "BIZ_CARD_1",
      "occur_time": "2024-01-01 00:00:00",
      "card_info": { "balance": "20.00" }
    }))
    .await
    .unwrap();
  assert_eq!(updated.result_code.as_deref(), Some("SUCCESS"));

  let deleted = client
    .marketing_card_delete(&query(&[
      ("out_serial_no", "OUT_1"),
      ("target_card_no", "BIZ_CARD_1"),
      ("target_card_no_type", "BIZ_CARD"),
      ("reason_code", "USER_UNBUND"),
    ]))
    .await
    .unwrap();
  assert_eq!(deleted.biz_serial_no.as_deref(), Some("SERIAL_1"));

  let notified = client
    .marketing_card_message_notify(serde_json::json!({
      "target_card_no_type": "BIZ_CARD",
      "target_card_no": "BIZ_CARD_1",
      "occur_time": "2024-01-01 00:00:00",
      "notify_type": "CONSUME",
      "notify_no": "NOTIFY_1"
    }))
    .await
    .unwrap();
  assert_eq!(notified.result_code.as_deref(), Some("SUCCESS"));

  let captured = captured.lock().unwrap();
  let seen: Vec<(&str, &str)> = captured
    .iter()
    .map(|c| (c.method.as_str(), c.path_and_query.as_str()))
    .collect();
  assert_eq!(
    seen,
    vec![
      ("POST", "/v3/alipay/marketing/card/template/create"),
      (
        "GET",
        "/v3/alipay/marketing/card/template/query?template_id=TPL_1"
      ),
      ("POST", "/v3/alipay/marketing/card/template/modify"),
      ("POST", "/v3/alipay/marketing/card/formtemplate/set"),
      ("POST", "/v3/alipay/marketing/card/query"),
      ("POST", "/v3/alipay/marketing/card/update"),
      (
        "DELETE",
        "/v3/alipay/marketing/card/delete?out_serial_no=OUT_1&reason_code=USER_UNBUND&target_card_no=BIZ_CARD_1&target_card_no_type=BIZ_CARD"
      ),
      ("POST", "/v3/alipay/marketing/card/message/notify"),
    ]
  );
  assert_eq!(captured[6].body, "");
}

#[tokio::test]
async fn offline_material_and_item_upload() {
  let (state, captured) = state_for(&[
    r#"{"image_id":"IMG_1","image_url":"https://img.alipay.com/IMG_1.jpg"}"#,
    r#"{"material_id":"MAT_1","material_key":"KEY_1"}"#,
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let offline = client
    .offline_material_image_upload(
      serde_json::json!({ "image_type": "jpg", "image_name": "门店照片" }),
      "store.jpg",
      "image/jpeg",
      b"JPGDATA",
    )
    .await
    .unwrap();
  assert_eq!(offline.image_id.as_deref(), Some("IMG_1"));
  assert_eq!(
    offline.image_url.as_deref(),
    Some("https://img.alipay.com/IMG_1.jpg")
  );

  let item = client
    .merchant_item_file_upload(
      serde_json::json!({ "scene": "SYNC_ORDER" }),
      "item.png",
      "image/png",
      b"PNGDATA",
    )
    .await
    .unwrap();
  assert_eq!(item.material_id.as_deref(), Some("MAT_1"));
  assert_eq!(item.material_key.as_deref(), Some("KEY_1"));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].path_and_query,
    "/v3/alipay/offline/material/image/upload"
  );
  assert!(
    captured[0]
      .body
      .contains("name=\"image_content\"; filename=\"store.jpg\"")
  );
  assert!(captured[0].body.contains("JPGDATA"));
  assert_eq!(captured[1].path_and_query, "/v3/alipay/merchant/item/file/upload");
  assert!(
    captured[1]
      .body
      .contains("name=\"file_content\"; filename=\"item.png\"")
  );
  assert!(captured[1].body.contains("PNGDATA"));
}

#[tokio::test]
async fn v3_marketing_validation() {
  let (state, captured) = state_for(&["{}"]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  assert!(
    client
      .marketing_activity_order_voucher_create(serde_json::json!({ "out_biz_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_code_deposit("", serde_json::json!({ "voucher_codes": ["A"] }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_code_deposit(
        "ACT_1",
        serde_json::json!({
          "voucher_codes": [],
          "out_biz_no": "OUT_1",
          "merchant_access_mode": "SELF_MODE"
        })
      )
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_modify("ACT_1", serde_json::json!({ "out_biz_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_stop("", serde_json::json!({ "out_biz_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_append(
        "ACT_1",
        serde_json::json!({ "out_biz_no": "OUT_1", "merchant_access_mode": "SELF_MODE" })
      )
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_use(
        "ACT_1",
        "CODE_1",
        serde_json::json!({ "biz_dt": "2024-01-01 00:00:00" })
      )
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_refund(
        "ACT_1",
        "",
        serde_json::json!({ "biz_dt": "2024-01-01 00:00:00" })
      )
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_consult(serde_json::json!({ "merchant_access_mode": "SELF_MODE" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_query(&query(&[("activity_id", "ACT_1")]))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_query("ACT_1", &query(&[]))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_code_count("ACT_1", &query(&[]))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_batch_query(serde_json::json!({ "page_num": 1 }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_query_user_batch_query_voucher(&query(&[
        ("page_num", "1"),
        ("page_size", "10"),
        ("merchant_access_mode", "SELF_MODE")
      ]))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_query_app_batch_query("ACT_1", &query(&[("page_num", "1")]))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_query_shop_batch_query("", &query(&[("page_num", "1"), ("page_size", "10")]))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_query_goods_batch_query("ACT_1", &query(&[("page_num", "1")]))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_delivery_create(serde_json::json!({ "out_biz_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_delivery_query("", serde_json::json!({ "merchant_access_mode": "SELF_MODE" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_delivery_stop("D_1", serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_material_image_upload(serde_json::json!({}), "logo.png", "image/png", b"PNG")
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_material_image_upload(serde_json::json!({ "file_key": "KEY" }), "", "image/png", b"PNG")
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_material_image_upload(
        serde_json::json!({ "file_key": "KEY" }),
        "logo.png",
        "image/png",
        b""
      )
      .await
      .is_err()
  );
  assert!(
    client
      .offline_material_image_upload(
        serde_json::json!({ "image_type": "jpg" }),
        "a.jpg",
        "image/jpeg",
        b"J"
      )
      .await
      .is_err()
  );
  assert!(
    client
      .merchant_item_file_upload(serde_json::json!({}), "a.png", "image/png", b"P")
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_campaign_cash_create(serde_json::json!({ "coupon_name": "红包" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_campaign_cash_trigger(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_campaign_cash_status_modify(serde_json::json!({ "crowd_no": "CROWD_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_campaign_cash_list_query(&query(&[("page_size", "10")]))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_campaign_cash_detail_query(&query(&[]))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_campaign_order_voucher_consult(serde_json::json!({
        "scene_code": "ONLINE_PAY",
        "order_amount": "10.00"
      }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_card_template_create(serde_json::json!({ "request_id": "REQ_1" }))
      .await
      .is_err()
  );
  assert!(client.marketing_card_template_query(&query(&[])).await.is_err());
  assert!(
    client
      .marketing_card_template_modify(serde_json::json!({ "request_id": "REQ_1", "template_id": "TPL_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_card_form_template_set(serde_json::json!({ "template_id": "TPL_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_card_query(serde_json::json!({ "target_card_no": "CARD_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_card_update(serde_json::json!({
        "target_card_no_type": "BIZ_CARD",
        "target_card_no": "CARD_1",
        "occur_time": "2024-01-01 00:00:00"
      }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_card_delete(&query(&[
        ("out_serial_no", "OUT_1"),
        ("target_card_no", "CARD_1"),
        ("target_card_no_type", "BIZ_CARD")
      ]))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_card_message_notify(serde_json::json!({
        "target_card_no_type": "BIZ_CARD",
        "target_card_no": "CARD_1"
      }))
      .await
      .is_err()
  );

  // Validation errors must not reach the gateway.
  assert!(captured.lock().unwrap().is_empty());
}
