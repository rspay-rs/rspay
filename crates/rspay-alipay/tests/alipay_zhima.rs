//! End-to-end tests for the Alipay Zhima credit (芝麻信用) openapi v2 endpoints.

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
async fn zhima_score_and_enterprise_scene_flow() {
  let node = r#"{"code":"10000","msg":"Success","biz_no":"BIZ_1","zm_score":"750"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let score = client
    .zhima_credit_score_get(serde_json::json!({
      "transaction_id": "TX_1",
      "product_code": "w1010100100000000001",
      "open_id": "open_id_1"
    }))
    .await
    .unwrap();
  assert_eq!(score.zm_score.as_deref(), Some("750"));
  assert_eq!(score.biz_no.as_deref(), Some("BIZ_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","order_no":"RATING_1"}"#.to_string();
  let rating = client
    .zhima_credit_ep_scene_rating_initialize(serde_json::json!({
      "credit_category": "ENTERPRISE",
      "out_order_no": "OUT_1",
      "user_id": "2088100000000001"
    }))
    .await
    .unwrap();
  assert_eq!(rating.order_no.as_deref(), Some("RATING_1"));

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","fulfillment_order_no":"FULFILL_1"}"#.to_string();
  let fulfillment = client
    .zhima_credit_ep_scene_fulfillment_sync(serde_json::json!({
      "credit_order_no": "CREDIT_1",
      "out_order_no": "OUT_2",
      "biz_time": "2024-01-01 12:00:00",
      "biz_ext_param": "{}"
    }))
    .await
    .unwrap();
  assert_eq!(fulfillment.fulfillment_order_no.as_deref(), Some("FULFILL_1"));

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","credit_order_no":"CREDIT_1"}"#.to_string();
  let agreement = client
    .zhima_credit_ep_scene_agreement_use(serde_json::json!({
      "rating_order_no": "RATING_1",
      "out_order_no": "OUT_3",
      "biz_time": "2024-01-01 12:00:00",
      "provision_code": "CODE_1"
    }))
    .await
    .unwrap();
  assert_eq!(agreement.credit_order_no.as_deref(), Some("CREDIT_1"));

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","credit_order_no":"CREDIT_1"}"#.to_string();
  let cancelled = client
    .zhima_credit_ep_scene_agreement_cancel(serde_json::json!({
      "credit_order_no": "CREDIT_1",
      "out_order_no": "OUT_4",
      "biz_time": "2024-01-02 12:00:00"
    }))
    .await
    .unwrap();
  assert_eq!(cancelled.credit_order_no.as_deref(), Some("CREDIT_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","fulfillment_result_list":[{"fulfillment_order_no":"FULFILL_1","out_order_no":"OUT_1"},{"fulfillment_order_no":"FULFILL_2","out_order_no":"OUT_2"}]}"#.to_string();
  let list = client
    .zhima_credit_ep_scene_fulfillmentlist_sync(serde_json::json!({
      "credit_order_no": "CREDIT_1",
      "fulfillment_info_list": [{ "out_order_no": "OUT_1" }, { "out_order_no": "OUT_2" }]
    }))
    .await
    .unwrap();
  assert_eq!(list.fulfillment_result_list.len(), 2);
  assert_eq!(list.fulfillment_result_list[1].out_order_no, "OUT_2");

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("zhima.credit.score.get")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["transaction_id"], "TX_1");
  assert_eq!(biz["product_code"], "w1010100100000000001");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("zhima.credit.ep.scene.rating.initialize")
  );
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("zhima.credit.ep.scene.fulfillment.sync")
  );
  assert_eq!(
    captured[3].get("method").map(String::as_str),
    Some("zhima.credit.ep.scene.agreement.use")
  );
  assert_eq!(
    captured[4].get("method").map(String::as_str),
    Some("zhima.credit.ep.scene.agreement.cancel")
  );
  assert_eq!(
    captured[5].get("method").map(String::as_str),
    Some("zhima.credit.ep.scene.fulfillmentlist.sync")
  );
}

#[tokio::test]
async fn zhima_go_cumulation_template_and_settlement() {
  let node = r#"{"code":"10000","msg":"Success","out_biz_no":"OUT_1","aagreement_no":"AGR_1","user_id":"2088100000000001"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let cumulation = client
    .zhima_credit_pe_zmgo_cumulation_sync(serde_json::json!({
      "agreement_no": "AGR_1",
      "user_id": "2088100000000001",
      "partner_id": "2088100000000002",
      "out_biz_no": "OUT_1",
      "biz_time": "2024-01-01 12:00:00",
      "request_from": "ISV",
      "biz_action": "COMPLETE",
      "cumulate_data_type": "TASK"
    }))
    .await
    .unwrap();
  assert_eq!(cumulation.aagreement_no.as_deref(), Some("AGR_1"));

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","agreement_id":"AGR_1","out_biz_no":"OUT_2"}"#.to_string();
  let merchant_sync = client
    .zhima_merchant_zmgo_cumulate_sync(serde_json::json!({
      "agreement_id": "AGR_1",
      "user_id": "2088100000000001",
      "provider_pid": "2088100000000002",
      "out_biz_no": "OUT_2",
      "biz_time": "2024-01-01 12:00:00",
      "biz_action": "COMPLETE",
      "sub_biz_action": "TASK",
      "data_type": "TASK"
    }))
    .await
    .unwrap();
  assert_eq!(merchant_sync.agreement_id.as_deref(), Some("AGR_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","agreement_id":"AGR_1","aggr_amount":"100.00","aggr_times":3,"aggr_discount_amount":"10.00","page_no":1,"page_size":10,"detail_list":[{"out_biz_no":"OUT_2","biz_time":"2024-01-01 12:00:00","action_type":"COMPLETE","data_type":"TASK","task_desc":"任务","task_amount":"100.00","task_times":1,"discount_amount":"10.00"}]}"#.to_string();
  let query = client
    .zhima_merchant_zmgo_cumulate_query(serde_json::json!({
      "agreement_id": "AGR_1",
      "user_id": "2088100000000001",
      "provider_pid": "2088100000000002"
    }))
    .await
    .unwrap();
  assert_eq!(query.aggr_times, Some(3));
  assert_eq!(query.detail_list[0].task_amount, "100.00");

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","template_no":"TPL_1"}"#.to_string();
  let template = client
    .zhima_merchant_zmgo_template_create(serde_json::json!({
      "basic_config": { "template_name": "芝麻GO模板", "partner_id": "2088100000000002", "biz_type": "ZMGO" },
      "right_config": { "custom_benefit_desc": "优惠" },
      "open_config": { "freeze_amount": "10.00" },
      "settlement_config": { "settlement_type": "CYCLE" }
    }))
    .await
    .unwrap();
  assert_eq!(template.template_no.as_deref(), Some("TPL_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","basic_config":{"template_name":"芝麻GO模板","partner_id":"2088100000000002","template_no":"TPL_1"},"obligation_config":{"obligation_template":"T1","obligation_times":"3","obligation_amount":100},"right_config":{"custom_benefit_desc":"优惠"},"open_config":{"freeze_amount":"10.00","support_expire_deferral":true},"settlement_config":{"settlement_type":"CYCLE","cycle_withhold_config":{"withhold_mode":"CYCLE","period_type":"MONTH","period":"1"}},"quit_config":{"quit_type":"FREE"},"ext_config":{"text_content_fill_rule_id":"RULE_1"}}"#.to_string();
  let template_query = client
    .zhima_merchant_zmgo_template_query(serde_json::json!({
      "template_no": "TPL_1",
      "partner_id": "2088100000000002"
    }))
    .await
    .unwrap();
  assert_eq!(
    template_query.basic_config.as_ref().unwrap().template_name,
    "芝麻GO模板"
  );
  assert_eq!(
    template_query
      .obligation_config
      .as_ref()
      .unwrap()
      .obligation_amount,
    100
  );
  assert!(
    template_query
      .open_config
      .as_ref()
      .unwrap()
      .support_expire_deferral
  );
  assert_eq!(
    template_query
      .settlement_config
      .as_ref()
      .unwrap()
      .cycle_withhold_config
      .as_ref()
      .unwrap()
      .period_type,
    "MONTH"
  );
  assert_eq!(
    template_query
      .ext_config
      .as_ref()
      .unwrap()
      .text_content_fill_rule_id,
    "RULE_1"
  );

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","out_request_no":"REQ_1","agreement_id":"AGR_1","withhold_plan_no":"PLAN_1","settle_status":"SUCCESS"}"#.to_string();
  let settle = client
    .zhima_credit_pe_zmgo_settle_apply(serde_json::json!({
      "agreement_id": "AGR_1",
      "partner_id": "2088100000000002",
      "out_request_no": "REQ_1",
      "withhold_plan_no": "PLAN_1",
      "pay_amount": "10.00"
    }))
    .await
    .unwrap();
  assert_eq!(settle.settle_status.as_deref(), Some("SUCCESS"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","user_id":"2088100000000001","biz_opt_no":"OPT_1","partner_id":"2088100000000002","out_request_no":"REQ_2"}"#.to_string();
  let closed = client
    .zhima_credit_pe_zmgo_bizopt_close(serde_json::json!({
      "alipay_user_id": "2088100000000001",
      "partner_id": "2088100000000002",
      "out_request_no": "REQ_2",
      "template_id": "TPL_1"
    }))
    .await
    .unwrap();
  assert_eq!(closed.biz_opt_no.as_deref(), Some("OPT_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","out_request_no":"REQ_3","withhold_plan_no":"PLAN_1","refund_amount":"5.00","retry":true}"#.to_string();
  let refund = client
    .zhima_credit_pe_zmgo_settle_refund(serde_json::json!({
      "agreement_id": "AGR_1",
      "partner_id": "2088100000000002",
      "alipay_user_id": "2088100000000001",
      "refund_amount": "5.00",
      "out_request_no": "REQ_3"
    }))
    .await
    .unwrap();
  assert_eq!(refund.refund_amount.as_deref(), Some("5.00"));
  assert!(refund.retry);

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("zhima.credit.pe.zmgo.cumulation.sync")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["agreement_no"], "AGR_1");
  assert_eq!(biz["cumulate_data_type"], "TASK");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("zhima.merchant.zmgo.cumulate.sync")
  );
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("zhima.merchant.zmgo.cumulate.query")
  );
  assert_eq!(
    captured[3].get("method").map(String::as_str),
    Some("zhima.merchant.zmgo.template.create")
  );
  assert_eq!(
    captured[4].get("method").map(String::as_str),
    Some("zhima.merchant.zmgo.template.query")
  );
  assert_eq!(
    captured[5].get("method").map(String::as_str),
    Some("zhima.credit.pe.zmgo.settle.apply")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[5].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["pay_amount"], "10.00");
  assert_eq!(
    captured[6].get("method").map(String::as_str),
    Some("zhima.credit.pe.zmgo.bizopt.close")
  );
  assert_eq!(
    captured[7].get("method").map(String::as_str),
    Some("zhima.credit.pe.zmgo.settle.refund")
  );
}

#[tokio::test]
async fn zhima_go_agreement_and_pay_after_use() {
  let node = r#"{"code":"10000","msg":"Success","preorder_no":"PRE_1","partner_id":"2088100000000002","biz_type":"ZMGO"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let preorder = client
    .zhima_credit_pe_zmgo_preorder_create(serde_json::json!({
      "partner_id": "2088100000000002",
      "template_id": "TPL_1",
      "out_request_no": "REQ_1",
      "biz_time": "2024-01-01 12:00:00"
    }))
    .await
    .unwrap();
  assert_eq!(preorder.preorder_no.as_deref(), Some("PRE_1"));

  let sign_params = client
    .zhima_credit_pe_zmgo_sign_apply(&serde_json::json!({
      "partner_id": "2088100000000002",
      "template_id": "TPL_1",
      "out_request_no": "REQ_1"
    }))
    .unwrap();
  assert!(sign_params.contains("method=zhima.credit.pe.zmgo.sign.apply"));
  assert!(sign_params.contains("sign="));

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","agreement_id":"AGR_1","withhold_plan_no":"PLAN_1"}"#.to_string();
  let unsigned = client
    .zhima_credit_pe_zmgo_agreement_unsign(serde_json::json!({
      "partner_id": "2088100000000002",
      "agreement_id": "AGR_1"
    }))
    .await
    .unwrap();
  assert_eq!(unsigned.agreement_id.as_deref(), Some("AGR_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","agreement_id":"AGR_1","agreement_name":"芝麻GO协议","alipay_user_id":"2088100000000001","agreement_status":"NORMAL"}"#.to_string();
  let agreement = client
    .zhima_credit_pe_zmgo_agreement_query(serde_json::json!({
      "agreement_id": "AGR_1",
      "alipay_user_id": "2088100000000001"
    }))
    .await
    .unwrap();
  assert_eq!(agreement.agreement_status.as_deref(), Some("NORMAL"));

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","unfreeze_status":"SUCCESS","unfreeze_amount":"10.00"}"#.to_string();
  let unfreeze = client
    .zhima_credit_pe_zmgo_settle_unfreeze(serde_json::json!({
      "agreement_id": "AGR_1",
      "out_request_no": "REQ_2",
      "unfreeze_amount": "10.00",
      "biz_time": "2024-01-01 12:00:00",
      "alipay_user_id": "2088100000000001"
    }))
    .await
    .unwrap();
  assert_eq!(unfreeze.unfreeze_status.as_deref(), Some("SUCCESS"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","biz_type":"PAYSIGN","zmgo_opt_no":"OPT_1","idempotent":true,"agreement_id":"AGR_1"}"#.to_string();
  let paysign = client
    .zhima_credit_pe_zmgo_paysign_apply(serde_json::json!({
      "alipay_user_id": "2088100000000001",
      "partner_id": "2088100000000002",
      "template_id": "TPL_1",
      "merchant_app_id": "wx1234567890abcdef",
      "out_request_no": "REQ_3",
      "biz_time": "2024-01-01 12:00:00",
      "timeout_express": "30m"
    }))
    .await
    .unwrap();
  assert_eq!(paysign.zmgo_opt_no.as_deref(), Some("OPT_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","agreement_id":"AGR_1"}"#.to_string();
  let confirm = client
    .zhima_credit_pe_zmgo_paysign_confirm(serde_json::json!({
      "alipay_user_id": "2088100000000001",
      "partner_id": "2088100000000002",
      "merchant_app_id": "wx1234567890abcdef",
      "zmgo_opt_no": "OPT_1",
      "biz_type": "PAYSIGN"
    }))
    .await
    .unwrap();
  assert_eq!(confirm.agreement_id.as_deref(), Some("AGR_1"));

  let pay_after_use_sign = client
    .zhima_credit_pay_after_use_agreement_sign(&serde_json::json!({
      "out_agreement_no": "OUT_AGR_1",
      "zm_service_id": "ZM_SERVICE_1"
    }))
    .unwrap();
  assert!(pay_after_use_sign.contains("method=zhima.credit.payafteruse.creditagreement.sign"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","out_agreement_no":"OUT_AGR_1","agreement_status":"NORMAL","credit_agreement_id":"CREDIT_AGR_1","alipay_user_id":"2088100000000001"}"#.to_string();
  let pay_after_use_query = client
    .zhima_credit_pay_after_use_agreement_query(serde_json::json!({ "out_agreement_no": "OUT_AGR_1" }))
    .await
    .unwrap();
  assert_eq!(
    pay_after_use_query.credit_agreement_id.as_deref(),
    Some("CREDIT_AGR_1")
  );

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","out_order_no":"OUT_ORDER_1","credit_biz_order_id":"BIZ_ORDER_1"}"#
      .to_string();
  let order = client
    .zhima_credit_pay_after_use_credit_biz_order(serde_json::json!({
      "out_order_no": "OUT_ORDER_1",
      "credit_agreement_id": "CREDIT_AGR_1",
      "subject": "先享后付"
    }))
    .await
    .unwrap();
  assert_eq!(order.credit_biz_order_id.as_deref(), Some("BIZ_ORDER_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","credit_biz_order_id":"BIZ_ORDER_1","credit_agreement_id":"CREDIT_AGR_1","total_amount":"10.00","order_status":"INIT","trade_no":"TRADE_1"}"#.to_string();
  let order_query = client
    .zhima_credit_pay_after_use_credit_biz_order_query(
      serde_json::json!({ "credit_biz_order_id": "BIZ_ORDER_1" }),
    )
    .await
    .unwrap();
  assert_eq!(order_query.order_status.as_deref(), Some("INIT"));
  assert_eq!(order_query.trade_no.as_deref(), Some("TRADE_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","out_request_no":"REQ_4","credit_biz_order_id":"BIZ_ORDER_1","order_status":"FINISHED"}"#.to_string();
  let finished = client
    .zhima_credit_pay_after_use_credit_biz_order_finish(serde_json::json!({
      "out_request_no": "REQ_4",
      "credit_biz_order_id": "BIZ_ORDER_1"
    }))
    .await
    .unwrap();
  assert_eq!(finished.order_status.as_deref(), Some("FINISHED"));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("zhima.credit.pe.zmgo.preorder.create")
  );
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("zhima.credit.pe.zmgo.agreement.unsign")
  );
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("zhima.credit.pe.zmgo.agreement.query")
  );
  assert_eq!(
    captured[3].get("method").map(String::as_str),
    Some("zhima.credit.pe.zmgo.settle.unfreeze")
  );
  assert_eq!(
    captured[4].get("method").map(String::as_str),
    Some("zhima.credit.pe.zmgo.paysign.apply")
  );
  assert_eq!(
    captured[5].get("method").map(String::as_str),
    Some("zhima.credit.pe.zmgo.paysign.confirm")
  );
  assert_eq!(
    captured[6].get("method").map(String::as_str),
    Some("zhima.credit.payafteruse.creditagreement.query")
  );
  assert_eq!(
    captured[7].get("method").map(String::as_str),
    Some("zhima.credit.payafteruse.creditbizorder.order")
  );
  assert_eq!(
    captured[8].get("method").map(String::as_str),
    Some("zhima.credit.payafteruse.creditbizorder.query")
  );
  assert_eq!(
    captured[9].get("method").map(String::as_str),
    Some("zhima.credit.payafteruse.creditbizorder.finish")
  );
}

#[tokio::test]
async fn zhima_jobworth_and_validation() {
  let node = r#"{"code":"10000","msg":"Success","adapter_score":"80","url":"https://example.com/jobworth"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let adapter = client
    .zhima_customer_jobworth_adapter_query(serde_json::json!({
      "conn_key": "KEY_1",
      "once_token": "TOKEN_1"
    }))
    .await
    .unwrap();
  assert_eq!(adapter.adapter_score.as_deref(), Some("80"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success"}"#.to_string();
  let scene = client
    .zhima_customer_jobworth_scene_use(serde_json::json!({
      "conn_key": "KEY_1",
      "once_token": "TOKEN_1"
    }))
    .await
    .unwrap();
  assert_eq!(scene.code, "10000");

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","identity_result":"MATCH","identity_result_skip_url":"https://example.com/skip","token_status":"VALID","user_id":"2088100000000001"}"#.to_string();
  let auth_query = client
    .zhima_customer_jobworth_auth_query(serde_json::json!({
      "conn_key": "KEY_1",
      "once_token": "TOKEN_1",
      "query_type": "IDENTITY",
      "identity_type": "CERT_INFO",
      "service_id": "SERVICE_1"
    }))
    .await
    .unwrap();
  assert_eq!(auth_query.identity_result.as_deref(), Some("MATCH"));
  assert_eq!(auth_query.token_status.as_deref(), Some("VALID"));

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","pre_check_success":true,"reason":""}"#.to_string();
  let preconsult = client
    .zhima_customer_jobworth_auth_preconsult(serde_json::json!({
      "out_agreement_no": "AGR_1",
      "once_token": "TOKEN_1",
      "identity_type": "CERT_INFO",
      "query_type": "IDENTITY",
      "zm_service_id": "ZM_SERVICE_1"
    }))
    .await
    .unwrap();
  assert!(preconsult.pre_check_success);

  {
    let captured = captured.lock().unwrap();
    assert_eq!(
      captured[0].get("method").map(String::as_str),
      Some("zhima.customer.jobworth.adapter.query")
    );
    assert_eq!(
      captured[1].get("method").map(String::as_str),
      Some("zhima.customer.jobworth.scene.use")
    );
    assert_eq!(
      captured[2].get("method").map(String::as_str),
      Some("zhima.customer.jobworth.authentication.query")
    );
    assert_eq!(
      captured[3].get("method").map(String::as_str),
      Some("zhima.customer.jobworth.authentication.preconsult")
    );
  }

  assert!(
    client
      .zhima_credit_score_get(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .zhima_credit_ep_scene_rating_initialize(serde_json::json!({ "credit_category": "ENTERPRISE" }))
      .await
      .is_err()
  );
  assert!(
    client
      .zhima_merchant_zmgo_template_create(serde_json::json!({ "basic_config": {} }))
      .await
      .is_err()
  );
  assert!(
    client
      .zhima_credit_pe_zmgo_settle_apply(serde_json::json!({ "agreement_id": "A" }))
      .await
      .is_err()
  );
  assert!(
    client
      .zhima_credit_pe_zmgo_sign_apply(&serde_json::json!({ "partner_id": "P" }))
      .is_err()
  );
  assert!(
    client
      .zhima_credit_pay_after_use_credit_biz_order(serde_json::json!({ "out_order_no": "O" }))
      .await
      .is_err()
  );
  assert!(
    client
      .zhima_customer_jobworth_auth_query(serde_json::json!({ "conn_key": "K" }))
      .await
      .is_err()
  );
  assert!(
    client
      .zhima_customer_jobworth_auth_preconsult(serde_json::json!({ "out_agreement_no": "A" }))
      .await
      .is_err()
  );
}
