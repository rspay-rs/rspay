//! End-to-end tests for the Alipay voucher activities (支付券 / 商家券),
//! activity query/delivery and the legacy MAPI customs (报关) endpoints.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_alipay::{AcquireCustomsBiz, AcquireCustomsQueryBiz, AlipayClient, AlipayConfig};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};

const APP_PRIVATE: &str = include_str!("fixtures/app_private.pem");
const APP_PUBLIC: &str = include_str!("fixtures/app_public.pem");
const ALIPAY_PRIVATE: &str = include_str!("fixtures/alipay_private.pem");
const ALIPAY_PUBLIC: &str = include_str!("fixtures/alipay_public.pem");

#[derive(Debug, Clone)]
enum MockReply {
  Json(String),
  Raw(Vec<u8>),
}

#[derive(Debug, Clone)]
struct CapturedRequest {
  params: BTreeMap<String, String>,
  content_type: String,
  body: String,
}

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;

#[derive(Clone)]
struct MockState {
  captured: Captured,
  verifier: RsaVerifier,
  signer: RsaSigner,
  replies: Arc<Mutex<Vec<MockReply>>>,
}

async fn mock_gateway(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let uri = req.uri().clone();
  let headers = req.hyper().headers().clone();
  let content_type = headers
    .get("content-type")
    .and_then(|v| v.to_str().ok())
    .unwrap_or_default()
    .to_string();
  let body = req.bytes().await.unwrap();
  let body_text = String::from_utf8_lossy(&body).into_owned();

  let (params, is_mapi) = if content_type.starts_with("multipart/form-data") {
    let query = uri.query().unwrap_or_default();
    let params: BTreeMap<String, String> = form_urlencoded::parse(query.as_bytes())
      .map(|(k, v)| (k.into_owned(), v.into_owned()))
      .collect();
    (params, false)
  } else {
    let params: BTreeMap<String, String> = form_urlencoded::parse(&body)
      .map(|(k, v)| (k.into_owned(), v.into_owned()))
      .collect();
    let is_mapi = params.contains_key("service") && !params.contains_key("method");
    (params, is_mapi)
  };

  state.captured.lock().unwrap().push(CapturedRequest {
    params: params.clone(),
    content_type: content_type.clone(),
    body: body_text,
  });

  let sign = params.get("sign").cloned().unwrap_or_default();
  let mut verify_map = params.clone();
  verify_map.remove("sign");
  if is_mapi {
    // Legacy MAPI signs without sign_type.
    verify_map.remove("sign_type");
    let canonical = rspay_alipay::canonicalize(&verify_map);
    state
      .verifier
      .verify(HashAlgorithm::Sha1, canonical.as_bytes(), &sign)
      .expect("legacy MAPI request signature must verify");
  } else {
    let canonical = rspay_alipay::canonicalize(&verify_map);
    state
      .verifier
      .verify(HashAlgorithm::Sha256, canonical.as_bytes(), &sign)
      .expect("merchant request signature must verify");
  }

  let reply = {
    let mut replies = state.replies.lock().unwrap();
    if replies.len() > 1 {
      replies.remove(0)
    } else {
      replies
        .first()
        .cloned()
        .unwrap_or_else(|| MockReply::Json(r#"{"code":"10000","msg":"Success"}"#.to_string()))
    }
  };

  match reply {
    MockReply::Raw(bytes) => Response::builder()
      .status(StatusCode::OK)
      .header_str("content-type", "application/xml")
      .body(desirable::Body::from(bytes))
      .unwrap(),
    MockReply::Json(node) => {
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
  }
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_gateway);
  let server = TestServer::spawn(app).await;
  format!("http://{}/gateway.do", server.addr())
}

fn state_for(replies: Vec<MockReply>) -> (MockState, Captured) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let state = MockState {
    captured: captured.clone(),
    verifier: RsaVerifier::from_pem(APP_PUBLIC).unwrap(),
    signer: RsaSigner::from_pem(ALIPAY_PRIVATE).unwrap(),
    replies: Arc::new(Mutex::new(replies)),
  };
  (state, captured)
}

fn client_for(gateway: &str) -> AlipayClient {
  let config = AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC)
    .unwrap()
    .gateway(gateway)
    .mapi_gateway(gateway);
  AlipayClient::new(config).unwrap()
}

fn json_reply(node: &str) -> MockReply {
  MockReply::Json(node.to_string())
}

fn biz_of(captured: &Captured, index: usize) -> serde_json::Value {
  let captured = captured.lock().unwrap();
  serde_json::from_str(captured[index].params.get("biz_content").unwrap()).unwrap()
}

#[tokio::test]
async fn voucher_activity_lifecycle() {
  let (state, captured) = state_for(vec![
    json_reply(r#"{"code":"10000","msg":"Success","activity_id":"ACT_1"}"#),
    json_reply(r#"{"code":"10000","msg":"Success","recharge_url":"https://recharge.example.com/1"}"#),
    json_reply(
      r#"{"code":"10000","msg":"Success","activity_base_info":{"activity_id":"ACT_1","activity_name":"满100减10","belong_merchant_info":{"merchant_id_type":"PID","merchant_id":"2088100000000001"},"activity_status":"STARTED","activity_product_type":"VOUCHER"},"voucher_send_mode_info":{"voucher_send_mode":"PUBLIC","voucher_send_rule_info":{"quantity":100,"quantity_limit_per_user":1,"natural_person_limit":true}},"voucher_deduct_info":{"voucher_type":"FIX_VOUCHER","fix_voucher_info":{"amount":"10.00","floor_amount":"100.00"}},"voucher_available_scope_info":{"voucher_available_geography_scope_info":{"available_geography_scope_type":"SHOP","available_geography_shop_info":{"available_shop_ids":["SHOP_1"]}}},"voucher_use_rule_info":{"voucher_max_use_times":1,"quantity_limit_per_user":1},"voucher_display_pattern_info":{"brand_name":"rspay","voucher_name":"满100减10"},"voucher_customer_guide_info":{"voucher_use_guide_info":{"use_guide_mode":["MINI_APP"]}},"voucher_budget_supply_info":{"budget_type":"BUDGET_SUPPLY"},"voucher_inventory_info":{"send_count":10,"use_count":2}}"#,
    ),
    json_reply(r#"{"code":"10000","msg":"Success"}"#),
    json_reply(r#"{"code":"10000","msg":"Success","recharge_url":"https://recharge.example.com/2"}"#),
    json_reply(r#"{"code":"10000","msg":"Success"}"#),
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let created = client
    .marketing_activity_voucher_create(serde_json::json!({
      "out_biz_no": "OUT_1",
      "activity_base_info": { "activity_name": "满100减10" },
      "voucher_send_mode_info": { "voucher_send_mode": "PUBLIC" },
      "voucher_deduct_info": { "voucher_type": "FIX_VOUCHER" },
      "merchant_access_mode": "STANDARD",
      "voucher_available_scope_info": {},
      "voucher_use_rule_info": {},
      "voucher_customer_guide_info": {},
      "voucher_display_pattern_info": {},
      "voucher_budget_supply_info": {}
    }))
    .await
    .unwrap();
  assert_eq!(created.activity_id.as_deref(), Some("ACT_1"));

  let published = client
    .marketing_activity_voucher_publish(serde_json::json!({
      "activity_id": "ACT_1",
      "out_biz_no": "OUT_2",
      "merchant_access_mode": "STANDARD"
    }))
    .await
    .unwrap();
  assert_eq!(
    published.recharge_url.as_deref(),
    Some("https://recharge.example.com/1")
  );

  let queried = client
    .marketing_activity_voucher_query(serde_json::json!({
      "activity_id": "ACT_1",
      "merchant_access_mode": "STANDARD"
    }))
    .await
    .unwrap();
  let base = queried.activity_base_info.as_ref().unwrap();
  assert_eq!(base.activity_id, "ACT_1");
  assert_eq!(base.activity_status, "STARTED");
  assert_eq!(
    base.belong_merchant_info.as_ref().unwrap().merchant_id,
    "2088100000000001"
  );
  let send = queried.voucher_send_mode_info.as_ref().unwrap();
  assert_eq!(send.voucher_send_rule_info.as_ref().unwrap().quantity, 100);
  let deduct = queried.voucher_deduct_info.as_ref().unwrap();
  assert_eq!(deduct.voucher_type, "FIX_VOUCHER");
  assert_eq!(deduct.fix_voucher_info.as_ref().unwrap().amount, "10.00");
  let geo = queried
    .voucher_available_scope_info
    .as_ref()
    .unwrap()
    .voucher_available_geography_scope_info
    .as_ref()
    .unwrap();
  assert_eq!(
    geo
      .available_geography_shop_info
      .as_ref()
      .unwrap()
      .available_shop_ids,
    vec!["SHOP_1".to_string()]
  );
  assert_eq!(
    queried
      .voucher_display_pattern_info
      .as_ref()
      .unwrap()
      .voucher_name,
    "满100减10"
  );
  assert_eq!(
    queried
      .voucher_customer_guide_info
      .as_ref()
      .unwrap()
      .voucher_use_guide_info
      .as_ref()
      .unwrap()
      .use_guide_mode,
    vec!["MINI_APP".to_string()]
  );
  assert_eq!(
    queried.voucher_budget_supply_info.as_ref().unwrap().budget_type,
    "BUDGET_SUPPLY"
  );
  let inventory = queried.voucher_inventory_info.as_ref().unwrap();
  assert_eq!(inventory.send_count, 10);
  assert_eq!(inventory.use_count, 2);

  let modified = client
    .marketing_activity_voucher_modify(serde_json::json!({
      "out_biz_no": "OUT_3",
      "merchant_access_mode": "STANDARD",
      "activity_base_info": { "activity_id": "ACT_1", "activity_name": "改名" }
    }))
    .await
    .unwrap();
  assert_eq!(modified.code, "10000");

  let appended = client
    .marketing_activity_voucher_append(serde_json::json!({
      "activity_id": "ACT_1",
      "voucher_quantity": 50,
      "out_biz_no": "OUT_4",
      "merchant_access_mode": "STANDARD"
    }))
    .await
    .unwrap();
  assert_eq!(
    appended.recharge_url.as_deref(),
    Some("https://recharge.example.com/2")
  );

  let stopped = client
    .marketing_activity_voucher_stop(serde_json::json!({
      "activity_id": "ACT_1",
      "out_biz_no": "OUT_5",
      "merchant_access_mode": "STANDARD"
    }))
    .await
    .unwrap();
  assert_eq!(stopped.code, "10000");

  {
    let captured = captured.lock().unwrap();
    let methods: Vec<&str> = captured
      .iter()
      .map(|c| c.params.get("method").map(String::as_str).unwrap_or_default())
      .collect();
    assert_eq!(
      methods,
      vec![
        "alipay.marketing.activity.voucher.create",
        "alipay.marketing.activity.voucher.publish",
        "alipay.marketing.activity.voucher.query",
        "alipay.marketing.activity.voucher.modify",
        "alipay.marketing.activity.voucher.append",
        "alipay.marketing.activity.voucher.stop",
      ]
    );
  }
  let biz = biz_of(&captured, 0);
  assert_eq!(biz["out_biz_no"], "OUT_1");
  assert_eq!(biz["voucher_send_mode_info"]["voucher_send_mode"], "PUBLIC");
  let biz = biz_of(&captured, 4);
  assert_eq!(biz["voucher_quantity"], 50);
}

#[tokio::test]
async fn order_voucher_lifecycle() {
  let (state, captured) = state_for(vec![
    json_reply(
      r#"{"code":"10000","msg":"Success","activity_id":"ORDER_ACT_1","voucher_available_scope_result_info":{"voucher_available_geography_scope_result_info":{"available_geography_shop_result_info":{"success_available_shop_ids":["SHOP_1"],"fail_available_shop_infos":[{"shop_id":"SHOP_2","fail_reasons":["NOT_EXIST"],"fail_message":"门店不存在"}]}}}}"#,
    ),
    json_reply(
      r#"{"code":"10000","msg":"Success","success_count":2,"fail_count":1,"success_voucher_code_list":["CODE_1","CODE_2"],"fail_voucher_code_detail_list":[{"voucher_code":"CODE_3","error_code":"INVALID","error_msg":"无效券码"}]}"#,
    ),
    json_reply(
      r#"{"code":"10000","msg":"Success","voucher_available_scope_result_info":{"voucher_available_geography_scope_result_info":{"available_geography_shop_result_info":{"success_available_shop_ids":["SHOP_3"]}}}}"#,
    ),
    json_reply(r#"{"code":"10000","msg":"Success"}"#),
    json_reply(r#"{"code":"10000","msg":"Success"}"#),
    json_reply(
      r#"{"code":"10000","msg":"Success","activity_id":"ORDER_ACT_1","voucher_use_detail_result_info":{"voucher_max_un_use_times":2}}"#,
    ),
    json_reply(
      r#"{"code":"10000","msg":"Success","activity_id":"ORDER_ACT_1","voucher_use_detail_result_info":{"voucher_max_un_use_times":3}}"#,
    ),
    json_reply(
      r#"{"code":"10000","msg":"Success","activity_base_info":{"activity_id":"ORDER_ACT_1","activity_status":"STARTED"},"voucher_send_mode_info":{"voucher_send_mode":"PUBLIC"},"voucher_deduct_info":{"voucher_type":"FIX_VOUCHER","fix_voucher_info":{"amount":"5.00"}},"voucher_inventory_info":{"send_count":3,"use_count":1}}"#,
    ),
    json_reply(r#"{"code":"10000","msg":"Success","success_count":2}"#),
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let created = client
    .marketing_activity_order_voucher_create(serde_json::json!({
      "out_biz_no": "OUT_1",
      "activity_base_info": { "activity_name": "商家券" },
      "merchant_access_mode": "STANDARD",
      "voucher_send_mode_info": {},
      "voucher_deduct_info": {},
      "voucher_available_scope_info": {},
      "voucher_use_rule_info": {},
      "voucher_customer_guide_info": {},
      "voucher_display_pattern_info": {}
    }))
    .await
    .unwrap();
  assert_eq!(created.activity_id.as_deref(), Some("ORDER_ACT_1"));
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

  let deposited = client
    .marketing_activity_order_voucher_code_deposit(serde_json::json!({
      "out_biz_no": "OUT_2",
      "activity_id": "ORDER_ACT_1",
      "merchant_access_mode": "STANDARD",
      "voucher_codes": ["CODE_1", "CODE_2", "CODE_3"]
    }))
    .await
    .unwrap();
  assert_eq!(deposited.success_count, Some(2));
  assert_eq!(deposited.fail_count, Some(1));
  assert_eq!(
    deposited.success_voucher_code_list,
    vec!["CODE_1".to_string(), "CODE_2".to_string()]
  );
  assert_eq!(deposited.fail_voucher_code_detail_list[0].error_code, "INVALID");

  let modified = client
    .marketing_activity_order_voucher_modify(serde_json::json!({
      "out_biz_no": "OUT_3",
      "activity_id": "ORDER_ACT_1",
      "merchant_access_mode": "STANDARD",
      "activity_base_info": { "activity_name": "商家券2" }
    }))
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
    .marketing_activity_order_voucher_stop(serde_json::json!({
      "out_biz_no": "OUT_4",
      "activity_id": "ORDER_ACT_1",
      "merchant_access_mode": "STANDARD"
    }))
    .await
    .unwrap();

  client
    .marketing_activity_order_voucher_append(serde_json::json!({
      "out_biz_no": "OUT_5",
      "activity_id": "ORDER_ACT_1",
      "merchant_access_mode": "STANDARD",
      "voucher_quantity": 10
    }))
    .await
    .unwrap();

  let used = client
    .marketing_activity_order_voucher_use(serde_json::json!({
      "biz_dt": "2024-01-01 12:00:00",
      "activity_id": "ORDER_ACT_1",
      "voucher_code": "CODE_1",
      "trade_channel": "ALIPAY",
      "total_fee": "100.00",
      "out_biz_no": "OUT_6"
    }))
    .await
    .unwrap();
  assert_eq!(used.activity_id.as_deref(), Some("ORDER_ACT_1"));
  assert_eq!(
    used
      .voucher_use_detail_result_info
      .as_ref()
      .unwrap()
      .voucher_max_un_use_times,
    2
  );

  let refunded = client
    .marketing_activity_order_voucher_refund(serde_json::json!({
      "biz_dt": "2024-01-01 12:30:00",
      "activity_id": "ORDER_ACT_1",
      "voucher_code": "CODE_1",
      "out_biz_no": "OUT_7"
    }))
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
    .marketing_activity_order_voucher_query(serde_json::json!({
      "activity_id": "ORDER_ACT_1",
      "merchant_access_mode": "STANDARD"
    }))
    .await
    .unwrap();
  assert_eq!(
    queried.activity_base_info.as_ref().unwrap().activity_id,
    "ORDER_ACT_1"
  );
  assert_eq!(queried.voucher_inventory_info.as_ref().unwrap().send_count, 3);

  let counted = client
    .marketing_activity_order_voucher_code_count(serde_json::json!({
      "activity_id": "ORDER_ACT_1",
      "merchant_access_mode": "STANDARD"
    }))
    .await
    .unwrap();
  assert_eq!(counted.success_count, Some(2));

  {
    let captured = captured.lock().unwrap();
    let methods: Vec<&str> = captured
      .iter()
      .map(|c| c.params.get("method").map(String::as_str).unwrap_or_default())
      .collect();
    assert_eq!(
      methods,
      vec![
        "alipay.marketing.activity.ordervoucher.create",
        "alipay.marketing.activity.ordervoucher.codedeposit",
        "alipay.marketing.activity.ordervoucher.modify",
        "alipay.marketing.activity.ordervoucher.stop",
        "alipay.marketing.activity.ordervoucher.append",
        "alipay.marketing.activity.ordervoucher.use",
        "alipay.marketing.activity.ordervoucher.refund",
        "alipay.marketing.activity.ordervoucher.query",
        "alipay.marketing.activity.ordervoucher.codecount",
      ]
    );
  }
  let biz = biz_of(&captured, 1);
  assert_eq!(biz["voucher_codes"][0], "CODE_1");
  let biz = biz_of(&captured, 5);
  assert_eq!(biz["trade_channel"], "ALIPAY");
  assert_eq!(biz["total_fee"], "100.00");
}

#[tokio::test]
async fn activity_queries_and_delivery() {
  let (state, captured) = state_for(vec![
    json_reply(
      r#"{"code":"10000","msg":"Success","activity_lite_infos":[{"activity_base_info":{"activity_id":"ACT_1","activity_status":"STARTED"},"voucher_deduct_info":{"voucher_type":"FIX_VOUCHER"}}],"page_num":1,"page_size":10,"total_size":"1"}"#,
    ),
    json_reply(
      r#"{"code":"10000","msg":"Success","user_id":"2088100000000001","consult_result_info_list":[{"activity_id":"ACT_1","consult_result_code":"CONSULT_SUCCESS"}]}"#,
    ),
    json_reply(
      r#"{"code":"10000","msg":"Success","activity_base_info":{"activity_id":"ACT_1"},"voucher_deduct_info":{"voucher_type":"FIX_VOUCHER"},"voucher_use_rule_info":{"voucher_max_use_times":1}}"#,
    ),
    json_reply(
      r#"{"code":"10000","msg":"Success","activity_id":"ACT_1","merchant_infos":[{"merchant_id":"2088100000000001","merchant_id_type":"PID"}],"page_num":1,"page_size":10,"total_size":1}"#,
    ),
    json_reply(
      r#"{"code":"10000","msg":"Success","activity_id":"ACT_1","app_infos":[{"mini_app_id":"2021000000000002"}],"page_num":1,"page_size":10,"total_size":1}"#,
    ),
    json_reply(
      r#"{"code":"10000","msg":"Success","activity_id":"ACT_1","shop_infos":[{"shop_id":"SHOP_1","shop_type":"ALIPAY","shop_name":"门店","longitude":"120.1","latitude":"30.2"}],"page_num":1,"page_size":10,"total_size":1}"#,
    ),
    json_reply(
      r#"{"code":"10000","msg":"Success","activity_id":"ACT_1","app_item_infos":[{"item_id":"ITEM_1","item_use_type":"APP","mini_app_id":"2021000000000002"}],"goods_infos":[{"goods_id":"GOODS_1","goods_use_type":"ALL"}],"page_num":1,"page_size":10,"total_size":1}"#,
    ),
    json_reply(
      r#"{"code":"10000","msg":"Success","user_voucher_infos":[{"user_voucher_base_info":{"voucher_id":"V_1","voucher_code":"CODE_1","voucher_name":"满100减10","voucher_status":"UNUSED"},"activity_base_info":{"activity_id":"ACT_1"}}],"page_num":1,"page_size":10,"total_size":1}"#,
    ),
    json_reply(
      r#"{"code":"10000","msg":"Success","user_voucher_base_info":{"voucher_id":"V_1","voucher_code":"CODE_1","voucher_status":"UNUSED","voucher_max_use_times":1,"voucher_used_times":0},"activity_base_info":{"activity_id":"ACT_1"},"voucher_deduct_info":{"voucher_type":"FIX_VOUCHER"}}"#,
    ),
    json_reply(r#"{"code":"10000","msg":"Success","delivery_id":"DELIVERY_1"}"#),
    json_reply(
      r#"{"code":"10000","msg":"Success","delivery_id":"DELIVERY_1","delivery_status":"STARTED","delivery_booth_code":"BOOTH_1","delivery_base_info":{"delivery_name":"推广","delivery_begin_time":"2024-01-01 00:00:00","delivery_end_time":"2024-02-01 00:00:00"},"delivery_play_config":{"delivery_single_send_config":{"delivery_content_info":{"delivery_content_type":"ACTIVITY","delivery_activity_content":{"activity_id":"ACT_1"},"delivery_display_info":{"main_title":"领券","sub_title":"立减10元"}}}},"delivery_target_rule":{"delivery_merchant_rule":{"delivery_merchant_mode":"ALL"},"delivery_city_code_rule":{"city_codes":["310100"],"all_city":false},"delivery_promo_tags":"PROMO"}}"#,
    ),
    json_reply(r#"{"code":"10000","msg":"Success","delivery_id":"DELIVERY_1"}"#),
    MockReply::Raw(b"success".to_vec()),
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let batch = client
    .marketing_activity_batch_query(serde_json::json!({
      "page_num": 1,
      "page_size": 10,
      "merchant_access_mode": "STANDARD"
    }))
    .await
    .unwrap();
  assert_eq!(batch.activity_lite_infos.len(), 1);
  assert_eq!(
    batch.activity_lite_infos[0]
      .activity_base_info
      .as_ref()
      .unwrap()
      .activity_id,
    "ACT_1"
  );
  assert_eq!(batch.total_size.as_deref(), Some("1"));

  let consult = client
    .marketing_activity_consult(serde_json::json!({
      "consult_activity_info_list": [{ "activity_id": "ACT_1" }],
      "merchant_access_mode": "STANDARD"
    }))
    .await
    .unwrap();
  assert_eq!(consult.user_id.as_deref(), Some("2088100000000001"));
  assert_eq!(
    consult.consult_result_info_list[0].consult_result_code,
    "CONSULT_SUCCESS"
  );

  let detail = client
    .marketing_activity_query(serde_json::json!({
      "activity_id": "ACT_1",
      "merchant_access_mode": "STANDARD"
    }))
    .await
    .unwrap();
  assert_eq!(detail.activity_base_info.as_ref().unwrap().activity_id, "ACT_1");
  assert_eq!(
    detail
      .voucher_use_rule_info
      .as_ref()
      .unwrap()
      .voucher_max_use_times,
    1
  );

  let merchants = client
    .marketing_activity_query_merchant_batch_query(serde_json::json!({
      "activity_id": "ACT_1",
      "page_num": 1,
      "page_size": 10
    }))
    .await
    .unwrap();
  assert_eq!(merchants.merchant_infos[0].merchant_id, "2088100000000001");

  let apps = client
    .marketing_activity_query_app_batch_query(serde_json::json!({
      "activity_id": "ACT_1",
      "page_num": 1,
      "page_size": 10,
      "merchant_access_mode": "STANDARD"
    }))
    .await
    .unwrap();
  assert_eq!(apps.app_infos[0].mini_app_id, "2021000000000002");

  let shops = client
    .marketing_activity_query_shop_batch_query(serde_json::json!({
      "activity_id": "ACT_1",
      "page_num": 1,
      "page_size": 10
    }))
    .await
    .unwrap();
  assert_eq!(shops.shop_infos[0].shop_name, "门店");

  let goods = client
    .marketing_activity_query_goods_batch_query(serde_json::json!({
      "activity_id": "ACT_1",
      "page_num": 1,
      "page_size": 10
    }))
    .await
    .unwrap();
  assert_eq!(goods.app_item_infos[0].item_id, "ITEM_1");
  assert_eq!(goods.goods_infos[0].goods_id, "GOODS_1");

  let user_vouchers = client
    .marketing_activity_query_user_batch_query_voucher(serde_json::json!({
      "merchant_access_mode": "STANDARD",
      "page_num": 1,
      "page_size": 10,
      "user_id": "2088100000000001"
    }))
    .await
    .unwrap();
  assert_eq!(
    user_vouchers.user_voucher_infos[0]
      .user_voucher_base_info
      .as_ref()
      .unwrap()
      .voucher_code,
    "CODE_1"
  );

  let user_voucher = client
    .marketing_activity_query_user_query_voucher(serde_json::json!({
      "voucher_id": "V_1"
    }))
    .await
    .unwrap();
  assert_eq!(
    user_voucher.user_voucher_base_info.as_ref().unwrap().voucher_id,
    "V_1"
  );
  assert_eq!(
    user_voucher.voucher_deduct_info.as_ref().unwrap().voucher_type,
    "FIX_VOUCHER"
  );

  let delivery = client
    .marketing_activity_delivery_create(serde_json::json!({
      "delivery_booth_code": "BOOTH_1",
      "out_biz_no": "OUT_1",
      "delivery_base_info": { "delivery_name": "推广" },
      "delivery_play_config": {},
      "delivery_target_rule": {},
      "merchant_access_mode": "STANDARD"
    }))
    .await
    .unwrap();
  assert_eq!(delivery.delivery_id.as_deref(), Some("DELIVERY_1"));

  let delivery_query = client
    .marketing_activity_delivery_query(serde_json::json!({
      "delivery_id": "DELIVERY_1",
      "merchant_access_mode": "STANDARD"
    }))
    .await
    .unwrap();
  assert_eq!(delivery_query.delivery_status.as_deref(), Some("STARTED"));
  assert_eq!(
    delivery_query.delivery_base_info.as_ref().unwrap().delivery_name,
    "推广"
  );
  let content = delivery_query
    .delivery_play_config
    .as_ref()
    .unwrap()
    .delivery_single_send_config
    .as_ref()
    .unwrap()
    .delivery_content_info
    .as_ref()
    .unwrap();
  assert_eq!(
    content.delivery_activity_content.as_ref().unwrap().activity_id,
    "ACT_1"
  );
  assert_eq!(content.delivery_display_info.as_ref().unwrap().main_title, "领券");
  let rule = delivery_query.delivery_target_rule.as_ref().unwrap();
  assert_eq!(
    rule.delivery_city_code_rule.as_ref().unwrap().city_codes,
    vec!["310100".to_string()]
  );
  assert_eq!(rule.delivery_promo_tags, "PROMO");

  let delivery_stop = client
    .marketing_activity_delivery_stop(serde_json::json!({
      "delivery_id": "DELIVERY_1",
      "out_biz_no": "OUT_2",
      "merchant_access_mode": "STANDARD"
    }))
    .await
    .unwrap();
  assert_eq!(delivery_stop.delivery_id.as_deref(), Some("DELIVERY_1"));

  let changed = client
    .marketing_activity_delivery_changed(serde_json::json!({
      "event_time": "2024-01-01 00:00:00",
      "delivery_id": "DELIVERY_1",
      "delivery_status": "STOPPED",
      "delivery_error_msg": "",
      "delivery_booth_code": "BOOTH_1"
    }))
    .await
    .unwrap();
  assert!(changed);

  let captured = captured.lock().unwrap();
  let methods: Vec<&str> = captured
    .iter()
    .map(|c| c.params.get("method").map(String::as_str).unwrap_or_default())
    .collect();
  assert_eq!(
    methods,
    vec![
      "alipay.marketing.activity.batchquery",
      "alipay.marketing.activity.consult",
      "alipay.marketing.activity.query",
      "alipay.marketing.activity.merchant.batchquery",
      "alipay.marketing.activity.app.batchquery",
      "alipay.marketing.activity.shop.batchquery",
      "alipay.marketing.activity.goods.batchquery",
      "alipay.marketing.activity.user.batchqueryvoucher",
      "alipay.marketing.activity.user.queryvoucher",
      "alipay.marketing.activity.delivery.create",
      "alipay.marketing.activity.delivery.query",
      "alipay.marketing.activity.delivery.stop",
      "alipay.marketing.activity.delivery.changed",
    ]
  );
}

#[tokio::test]
async fn material_image_upload_multipart() {
  let (state, captured) = state_for(vec![json_reply(
    r#"{"code":"10000","msg":"Success","resource_id":"RES_1","resource_enhance":false,"resource_url":"https://img.alipay.com/RES_1.png"}"#,
  )]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let uploaded = client
    .marketing_material_image_upload("PROMO_VOUCHER_IMAGE", "logo.png", b"PNGDATA")
    .await
    .unwrap();
  assert_eq!(uploaded.resource_id.as_deref(), Some("RES_1"));
  assert!(!uploaded.resource_enhance);
  assert_eq!(
    uploaded.resource_url.as_deref(),
    Some("https://img.alipay.com/RES_1.png")
  );

  let captured = captured.lock().unwrap();
  let request = &captured[0];
  assert!(request.content_type.starts_with("multipart/form-data; boundary="));
  assert_eq!(
    request.params.get("method").map(String::as_str),
    Some("alipay.marketing.material.image.upload")
  );
  assert_eq!(
    request.params.get("file_key").map(String::as_str),
    Some("PROMO_VOUCHER_IMAGE")
  );
  assert!(!request.params.contains_key("biz_content"));
  assert!(request.body.contains("name=\"file_key\""));
  assert!(request.body.contains("PROMO_VOUCHER_IMAGE"));
  assert!(
    request
      .body
      .contains("name=\"file_content\"; filename=\"logo.png\"")
  );
  assert!(request.body.contains("PNGDATA"));
}

#[tokio::test]
async fn acquire_customs_legacy_mapi() {
  let xml = br"<alipay><is_success>T</is_success><request><trade_no>2024010122001</trade_no></request><response><alipay_declare_no>DECLARE_1</alipay_declare_no><result_code>SUCCESS</result_code></response></alipay>";
  let query_xml = br"<alipay><is_success>T</is_success><response><result><result_code>SUCCESS</result_code><out_request_no>OUT_1</out_request_no></result></response></alipay>";
  let (state, captured) = state_for(vec![
    MockReply::Raw(xml.to_vec()),
    MockReply::Raw(query_xml.to_vec()),
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let biz = AcquireCustomsBiz {
    partner: "2088100000000001".to_string(),
    out_request_no: "OUT_1".to_string(),
    trade_no: "2024010122001".to_string(),
    merchant_customs_code: "CUSTOMS_1".to_string(),
    merchant_customs_name: "杭州海关".to_string(),
    amount: "100.00".to_string(),
    customs_place: "HANGZHOU_ZS".to_string(),
    buyer_name: Some("张三".to_string()),
    buyer_id: None,
    buyer_phone: None,
    extra: BTreeMap::new(),
  };
  let response = client.acquire_customs(&biz).await.unwrap();
  assert_eq!(response, xml);

  let query_biz = AcquireCustomsQueryBiz {
    partner: "2088100000000001".to_string(),
    out_request_nos: "OUT_1".to_string(),
    extra: BTreeMap::new(),
  };
  let query_response = client.acquire_customs_query(&query_biz).await.unwrap();
  assert_eq!(query_response, query_xml);

  {
    let captured = captured.lock().unwrap();
    let first = &captured[0];
    assert_eq!(
      first.params.get("service").map(String::as_str),
      Some("alipay.acquire.customs")
    );
    assert_eq!(
      first.params.get("_input_charset").map(String::as_str),
      Some("utf-8")
    );
    assert_eq!(first.params.get("sign_type").map(String::as_str), Some("RSA"));
    assert_eq!(
      first.params.get("partner").map(String::as_str),
      Some("2088100000000001")
    );
    assert_eq!(first.params.get("amount").map(String::as_str), Some("100.00"));
    assert_eq!(first.params.get("buyer_name").map(String::as_str), Some("张三"));
    assert!(!first.params.contains_key("method"));
    assert!(!first.params.contains_key("biz_content"));

    let second = &captured[1];
    assert_eq!(
      second.params.get("service").map(String::as_str),
      Some("alipay.overseas.acquire.customs.query")
    );
    assert_eq!(
      second.params.get("out_request_nos").map(String::as_str),
      Some("OUT_1")
    );
  }
}

#[tokio::test]
async fn voucher_and_customs_validation() {
  let (state, captured) = state_for(vec![json_reply(r#"{"code":"10000","msg":"Success"}"#)]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  assert!(
    client
      .marketing_activity_voucher_create(serde_json::json!({ "out_biz_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_voucher_publish(serde_json::json!({ "activity_id": "ACT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_voucher_query(serde_json::json!({ "activity_id": "ACT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_voucher_modify(serde_json::json!({ "out_biz_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_voucher_append(serde_json::json!({
        "activity_id": "ACT_1",
        "out_biz_no": "OUT_1",
        "merchant_access_mode": "STANDARD"
      }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_voucher_stop(serde_json::json!({ "activity_id": "ACT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_create(serde_json::json!({ "out_biz_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_code_deposit(serde_json::json!({
        "out_biz_no": "OUT_1",
        "activity_id": "ACT_1",
        "merchant_access_mode": "STANDARD",
        "voucher_codes": []
      }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_modify(serde_json::json!({
        "out_biz_no": "OUT_1",
        "activity_id": "ACT_1",
        "merchant_access_mode": "STANDARD"
      }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_stop(serde_json::json!({ "out_biz_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_append(serde_json::json!({ "out_biz_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_use(serde_json::json!({
        "biz_dt": "2024-01-01 12:00:00",
        "activity_id": "ACT_1",
        "voucher_code": "CODE_1",
        "out_biz_no": "OUT_1"
      }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_refund(serde_json::json!({
        "activity_id": "ACT_1",
        "voucher_code": "CODE_1",
        "out_biz_no": "OUT_1"
      }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_query(serde_json::json!({ "activity_id": "ACT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_order_voucher_code_count(serde_json::json!({ "activity_id": "ACT_1" }))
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
      .marketing_activity_consult(serde_json::json!({ "merchant_access_mode": "STANDARD" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_query(serde_json::json!({ "activity_id": "ACT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_query_merchant_batch_query(serde_json::json!({ "activity_id": "ACT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_query_app_batch_query(serde_json::json!({
        "activity_id": "ACT_1",
        "page_num": 1,
        "page_size": 10
      }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_query_shop_batch_query(serde_json::json!({ "activity_id": "ACT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_query_goods_batch_query(serde_json::json!({ "activity_id": "ACT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_query_user_batch_query_voucher(serde_json::json!({ "page_num": 1 }))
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
      .marketing_activity_delivery_query(serde_json::json!({ "delivery_id": "D_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_delivery_stop(serde_json::json!({ "delivery_id": "D_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_activity_delivery_changed(serde_json::json!({ "delivery_id": "D_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_material_image_upload("", "logo.png", b"PNG")
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_material_image_upload("KEY", "logo.png", b"")
      .await
      .is_err()
  );

  let empty_customs = AcquireCustomsBiz::default();
  assert!(client.acquire_customs(&empty_customs).await.is_err());
  let empty_query = AcquireCustomsQueryBiz::default();
  assert!(client.acquire_customs_query(&empty_query).await.is_err());

  // Validation errors must not reach the gateway.
  assert!(captured.lock().unwrap().is_empty());
}
