//! End-to-end tests for the Alipay v2 third-party app dev, marketing card
//! extras, fund batch transfer, cash red packet app/page pay and trade extras.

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

#[derive(Debug, Clone)]
enum MockReply {
  Json(String),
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

  let params: BTreeMap<String, String> = if content_type.starts_with("multipart/form-data") {
    let query = uri.query().unwrap_or_default();
    form_urlencoded::parse(query.as_bytes())
      .map(|(k, v)| (k.into_owned(), v.into_owned()))
      .collect()
  } else {
    form_urlencoded::parse(&body)
      .map(|(k, v)| (k.into_owned(), v.into_owned()))
      .collect()
  };

  state.captured.lock().unwrap().push(CapturedRequest {
    params: params.clone(),
    content_type: content_type.clone(),
    body: body_text,
  });

  let sign = params.get("sign").cloned().unwrap_or_default();
  let mut verify_map = params.clone();
  verify_map.remove("sign");
  let canonical = rspay_alipay::canonicalize(&verify_map);
  state
    .verifier
    .verify(HashAlgorithm::Sha256, canonical.as_bytes(), &sign)
    .expect("merchant request signature must verify");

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

  let MockReply::Json(node) = reply;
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
async fn third_party_app_dev_apis() {
  let (state, captured) = state_for(vec![
    json_reply(
      r#"{"code":"10000","msg":"Success","apis":[{"api_name":"alipay.user.info.share","field_name":"mobile","package_code":"PKG_1"}]}"#,
    ),
    json_reply(r#"{"code":"10000","msg":"Success"}"#),
    json_reply(
      r#"{"code":"10000","msg":"Success","auth_field_scene":[{"scene_code":"SCENE_1","scene_desc":"场景一"}]}"#,
    ),
    json_reply(
      r#"{"code":"10000","msg":"Success","auth_field_response":{"records":[{"user_app_id":"2021000000000002","api_name":"alipay.user.info.share","field_name":"mobile","status":"APPROVED","reason":"","package_code":"PKG_1"}]}}"#,
    ),
    json_reply(r#"{"code":"10000","msg":"Success"}"#),
    json_reply(r#"{"code":"10000","msg":"Success","open_id_config":"{\"enabled\":true}"}"#),
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let apis = client
    .open_app_api_query(serde_json::json!({ "app_auth_token": "TOKEN_1" }))
    .await
    .unwrap();
  assert_eq!(apis.apis[0].api_name, "alipay.user.info.share");
  assert_eq!(apis.apis[0].field_name, "mobile");
  assert_eq!(apis.apis[0].package_code, "PKG_1");

  client
    .open_app_api_field_apply(serde_json::json!({
      "auth_field_apply": { "api_name": "alipay.user.info.share", "field_name": "mobile" }
    }))
    .await
    .unwrap();

  let scenes = client
    .open_app_api_scene_query(serde_json::json!({
      "field_name": "mobile",
      "api_name": "alipay.user.info.share"
    }))
    .await
    .unwrap();
  assert_eq!(scenes.auth_field_scene[0].scene_code, "SCENE_1");

  let fields = client
    .open_app_api_field_query(serde_json::json!({ "status": "APPROVED" }))
    .await
    .unwrap();
  let records = &fields.auth_field_response.as_ref().unwrap().records;
  assert_eq!(records[0].user_app_id, "2021000000000002");
  assert_eq!(records[0].status, "APPROVED");

  client
    .open_app_info_modify(serde_json::json!({ "open_id_config": { "enabled": true } }))
    .await
    .unwrap();

  let info = client.open_app_info_query(serde_json::json!({})).await.unwrap();
  assert!(info.open_id_config.as_deref().unwrap().contains("enabled"));

  {
    let requests = captured.lock().unwrap();
    let methods: Vec<&str> = requests
      .iter()
      .map(|c| c.params.get("method").map(String::as_str).unwrap_or_default())
      .collect();
    assert_eq!(
      methods,
      vec![
        "alipay.open.app.api.query",
        "alipay.open.app.api.field.apply",
        "alipay.open.app.api.scene.query",
        "alipay.open.app.api.field.query",
        "alipay.open.appinfo.modify",
        "alipay.open.appinfo.query",
      ]
    );
    assert_eq!(
      requests[0].params.get("app_auth_token").map(String::as_str),
      Some("TOKEN_1")
    );
  }
  let biz = biz_of(&captured, 1);
  assert_eq!(biz["auth_field_apply"]["api_name"], "alipay.user.info.share");
  let biz = biz_of(&captured, 2);
  assert_eq!(biz["field_name"], "mobile");
}

#[tokio::test]
async fn marketing_card_extras_and_offline_material_upload() {
  let (state, captured) = state_for(vec![
    json_reply(r#"{"code":"10000","msg":"Success"}"#),
    json_reply(r#"{"code":"10000","msg":"Success","result_code":"SUCCESS"}"#),
    json_reply(
      r#"{"code":"10000","msg":"Success","image_id":"IMG_1","image_url":"https://img.alipay.com/IMG_1.jpg"}"#,
    ),
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  client
    .marketing_card_form_template_set(serde_json::json!({
      "template_id": "TPL_1",
      "fields": { "required": ["name"], "optional": ["phone"] }
    }))
    .await
    .unwrap();

  let notified = client
    .marketing_card_message_notify(serde_json::json!({
      "target_card_no": "BIZ_CARD_1",
      "target_card_no_type": "BIZ_CARD",
      "occur_time": "2024-01-01 00:00:00",
      "notify_type": "CONSUME",
      "notify_no": "NOTIFY_1"
    }))
    .await
    .unwrap();
  assert_eq!(notified.result_code.as_deref(), Some("SUCCESS"));

  let uploaded = client
    .offline_material_image_upload("jpg", "门店照片", "store.jpg", b"JPGDATA")
    .await
    .unwrap();
  assert_eq!(uploaded.image_id.as_deref(), Some("IMG_1"));
  assert_eq!(
    uploaded.image_url.as_deref(),
    Some("https://img.alipay.com/IMG_1.jpg")
  );

  {
    let requests = captured.lock().unwrap();
    let methods: Vec<&str> = requests
      .iter()
      .map(|c| c.params.get("method").map(String::as_str).unwrap_or_default())
      .collect();
    assert_eq!(
      methods,
      vec![
        "alipay.marketing.card.formtemplate.set",
        "alipay.marketing.card.message.notify",
        "alipay.offline.material.image.upload",
      ]
    );
    let upload = &requests[2];
    assert_eq!(upload.params.get("image_type").map(String::as_str), Some("jpg"));
    assert_eq!(
      upload.params.get("image_name").map(String::as_str),
      Some("门店照片")
    );
    assert!(upload.content_type.starts_with("multipart/form-data; boundary="));
    assert!(upload.body.contains("name=\"image_type\""));
    assert!(
      upload
        .body
        .contains("name=\"image_content\"; filename=\"store.jpg\"")
    );
    assert!(upload.body.contains("JPGDATA"));
  }
  let biz = biz_of(&captured, 0);
  assert_eq!(biz["template_id"], "TPL_1");
  let biz = biz_of(&captured, 1);
  assert_eq!(biz["target_card_no"], "BIZ_CARD_1");
}

#[tokio::test]
async fn fund_batch_and_cash_red_packet_pay() {
  let (state, captured) = state_for(vec![
    json_reply(
      r#"{"code":"10000","msg":"Success","out_batch_no":"BATCH_1","batch_trans_id":"BT_1","status":"SUCCESS"}"#,
    ),
    json_reply(r#"{"code":"10000","msg":"Success","batch_trans_id":"BT_1","status":"CLOSED"}"#),
    json_reply(
      r#"{"code":"10000","msg":"Success","batch_trans_id":"BT_1","batch_no":"BATCH_NO_1","biz_scene":"FUND_BATCH","batch_status":"SUCCESS","payment_amount":"100.00","page_size":10,"page_num":1,"total_page_count":"1","out_batch_no":"BATCH_1","total_amount":"100.00","success_amount":"100.00","fail_amount":"0.00","success_count":"1","fail_count":"0","acc_detail_list":[{"detail_no":"D1","payment_amount":"100.00","trans_amount":"100.00","payee_info":{"payee_account":"a@alipay.com","payee_type":"ALIPAY_LOGON_ID","payee_name":"张三"},"status":"SUCCESS","alipay_order_no":"2024010122001","out_biz_no":"OUT_1","detail_id":"DETAIL_1"}]}"#,
    ),
    json_reply(
      r#"{"code":"10000","msg":"Success","out_biz_no":"OUT_1","order_id":"ORDER_1","status":"SUCCESS"}"#,
    ),
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let created = client
    .fund_batch_create(serde_json::json!({
      "out_batch_no": "BATCH_1",
      "product_code": "STANDARD_WITHOUT_PAY",
      "biz_scene": "FUND_BATCH",
      "order_title": "批量转账",
      "total_trans_amount": "100.00",
      "total_count": 1,
      "trans_order_list": [{ "out_biz_no": "OUT_1", "payee_info": { "identity": "a@alipay.com", "identity_type": "ALIPAY_LOGON_ID" }, "trans_amount": "100.00" }]
    }))
    .await
    .unwrap();
  assert_eq!(created.out_batch_no.as_deref(), Some("BATCH_1"));
  assert_eq!(created.batch_trans_id.as_deref(), Some("BT_1"));
  assert_eq!(created.status.as_deref(), Some("SUCCESS"));

  let closed = client
    .fund_batch_close(serde_json::json!({
      "biz_scene": "FUND_BATCH",
      "batch_trans_id": "BT_1"
    }))
    .await
    .unwrap();
  assert_eq!(closed.status.as_deref(), Some("CLOSED"));

  let detail = client
    .fund_batch_detail_query(serde_json::json!({
      "biz_scene": "FUND_BATCH",
      "batch_trans_id": "BT_1",
      "page_num": 1,
      "page_size": 10
    }))
    .await
    .unwrap();
  assert_eq!(detail.batch_no.as_deref(), Some("BATCH_NO_1"));
  assert_eq!(detail.success_count.as_deref(), Some("1"));
  assert_eq!(detail.acc_detail_list.len(), 1);
  let item = &detail.acc_detail_list[0];
  assert_eq!(item.detail_id, "DETAIL_1");
  assert_eq!(item.payee_info.as_ref().unwrap().payee_name, "张三");

  let page_pay = client
    .fund_trans_page_pay(serde_json::json!({
      "out_biz_no": "OUT_1",
      "trans_amount": "10.00",
      "product_code": "TRANS_ACCOUNT_NO_PWD",
      "biz_scene": "DIRECT_TRANSFER"
    }))
    .await
    .unwrap();
  assert_eq!(page_pay.order_id.as_deref(), Some("ORDER_1"));

  let app_order_str = client
    .fund_trans_app_pay(&serde_json::json!({
      "out_biz_no": "OUT_2",
      "trans_amount": "10.00",
      "product_code": "TRANS_ACCOUNT_NO_PWD",
      "biz_scene": "DIRECT_TRANSFER"
    }))
    .unwrap();
  assert!(app_order_str.contains("method=alipay.fund.trans.app.pay"));
  let parsed: BTreeMap<String, String> = form_urlencoded::parse(app_order_str.as_bytes())
    .map(|(k, v)| (k.into_owned(), v.into_owned()))
    .collect();
  let biz: serde_json::Value = serde_json::from_str(parsed.get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["out_biz_no"], "OUT_2");

  let freeze_order_str = client
    .fund_auth_order_app_freeze(&serde_json::json!({
      "out_order_no": "ORDER_1",
      "out_request_no": "REQ_1",
      "order_title": "预授权",
      "amount": "100.00",
      "product_code": "PRE_AUTH_ONLINE"
    }))
    .unwrap();
  assert!(freeze_order_str.contains("method=alipay.fund.auth.order.app.freeze"));
  let parsed: BTreeMap<String, String> = form_urlencoded::parse(freeze_order_str.as_bytes())
    .map(|(k, v)| (k.into_owned(), v.into_owned()))
    .collect();
  let biz: serde_json::Value = serde_json::from_str(parsed.get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["product_code"], "PRE_AUTH_ONLINE");

  let requests = captured.lock().unwrap();
  let methods: Vec<&str> = requests
    .iter()
    .map(|c| c.params.get("method").map(String::as_str).unwrap_or_default())
    .collect();
  assert_eq!(
    methods,
    vec![
      "alipay.fund.batch.create",
      "alipay.fund.batch.close",
      "alipay.fund.batch.detail.query",
      "alipay.fund.trans.page.pay",
    ]
  );
}

#[tokio::test]
async fn trade_advance_huabei_mybank_repaybill_and_ad_data() {
  let (state, captured) = state_for(vec![
    json_reply(
      r#"{"code":"10000","msg":"Success","refer_result":true,"wait_repayment_amount":"100.00","wait_repayment_order_count":"1","risk_level":"LOW","result_message":"ok","result_code":"SUCCESS","wait_repayment_order_infos":[{"advance_order_id":"ADV_1","alipay_user_id":"2088100000000002","orig_biz_order_id":"ORIG_1","biz_product":"TRADE","wait_repayment_amount":"100.00"}]}"#,
    ),
    json_reply(r#"{"code":"10000","msg":"Success","out_request_no":"REQ_1","fail_reason":""}"#),
    json_reply(
      r#"{"code":"10000","msg":"Success","data_list":[{"outer_id":"OUTER_1","impression":1000,"click":50,"cost":1200,"biz_date":"2024-01-01","conversion_data_list":[{"conversion_id":"CONV_1","conversion_result":"3"}]}]}"#,
    ),
    json_reply(r#"{"code":"10000","msg":"Success"}"#),
    json_reply(
      r#"{"code":"10000","msg":"Success","bill_no":"BILL_1","bill_amount":"100.00","bill_overdue_amount":"0.00","bill_paid_amount":"50.00","bill_paid_revoked_amount":"0.00","bill_revoked_amount":"0.00","bill_status":"PARTIAL_PAID"}"#,
    ),
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let consult = client
    .trade_advance_consult(serde_json::json!({
      "alipay_user_id": "2088100000000002",
      "advance_order_id": "ADV_1"
    }))
    .await
    .unwrap();
  assert!(consult.refer_result);
  assert_eq!(consult.wait_repayment_amount.as_deref(), Some("100.00"));
  assert_eq!(consult.wait_repayment_order_infos[0].advance_order_id, "ADV_1");
  assert_eq!(consult.result_code.as_deref(), Some("SUCCESS"));

  let settle = client
    .pcredit_huabei_auth_settle_apply(serde_json::json!({
      "agreement_no": "AGREE_1",
      "pay_amount": "50.00",
      "out_request_no": "REQ_1",
      "alipay_user_id": "2088100000000002"
    }))
    .await
    .unwrap();
  assert_eq!(settle.out_request_no.as_deref(), Some("REQ_1"));

  let ad = client
    .data_dataservice_ad_data_query(serde_json::json!({
      "query_type": "SUMMARY",
      "biz_token": "TOKEN_1",
      "ad_level": "PLAN",
      "start_date": "2024-01-01",
      "end_date": "2024-01-02",
      "outer_id_list": ["OUTER_1"]
    }))
    .await
    .unwrap();
  assert_eq!(ad.data_list[0].outer_id, "OUTER_1");
  assert_eq!(ad.data_list[0].impression, 1000);
  assert_eq!(ad.data_list[0].conversion_data_list[0].conversion_id, "CONV_1");

  client
    .payment_trade_order_create(serde_json::json!({
      "partner_id": "2088100000000001",
      "out_trade_no": "ORDER_1",
      "recon_related_no": "RECON_1",
      "pd_code": "PD_1",
      "ev_code": "EV_1",
      "total_amount": "100.00",
      "currency_code": "CNY",
      "goods_info": { "goods_name": "商品" },
      "seller_id": "2088100000000002",
      "pay_type": "ALIPAY",
      "pay_date": "2024-01-01"
    }))
    .await
    .unwrap();

  let bill = client
    .trade_repaybill_query(serde_json::json!({ "bill_no": "BILL_1" }))
    .await
    .unwrap();
  assert_eq!(bill.bill_no.as_deref(), Some("BILL_1"));
  assert_eq!(bill.bill_paid_amount.as_deref(), Some("50.00"));
  assert_eq!(bill.bill_status.as_deref(), Some("PARTIAL_PAID"));

  {
    let requests = captured.lock().unwrap();
    let methods: Vec<&str> = requests
      .iter()
      .map(|c| c.params.get("method").map(String::as_str).unwrap_or_default())
      .collect();
    assert_eq!(
      methods,
      vec![
        "alipay.trade.advance.consult",
        "alipay.pcredit.huabei.auth.settle.apply",
        "alipay.data.dataservice.ad.data.query",
        "mybank.payment.trade.order.create",
        "alipay.trade.repaybill.query",
      ]
    );
  }
  let biz = biz_of(&captured, 1);
  assert_eq!(biz["agreement_no"], "AGREE_1");
  assert_eq!(biz["pay_amount"], "50.00");
  let biz = biz_of(&captured, 3);
  assert_eq!(biz["pd_code"], "PD_1");
}

#[tokio::test]
async fn v2_extra_validation() {
  let (state, captured) = state_for(vec![json_reply(r#"{"code":"10000","msg":"Success"}"#)]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  assert!(
    client
      .open_app_api_field_apply(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .open_app_api_scene_query(serde_json::json!({ "api_name": "a" }))
      .await
      .is_err()
  );
  assert!(client.open_app_info_modify(serde_json::json!({})).await.is_err());
  assert!(
    client
      .marketing_card_form_template_set(serde_json::json!({ "template_id": "TPL_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_card_message_notify(serde_json::json!({ "target_card_no": "C1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .offline_material_image_upload("", "名称", "a.jpg", b"J")
      .await
      .is_err()
  );
  assert!(
    client
      .offline_material_image_upload("jpg", "", "a.jpg", b"J")
      .await
      .is_err()
  );
  assert!(
    client
      .offline_material_image_upload("jpg", "名称", "a.jpg", b"")
      .await
      .is_err()
  );
  assert!(
    client
      .fund_batch_create(serde_json::json!({ "out_batch_no": "B1" }))
      .await
      .is_err()
  );
  assert!(client.fund_batch_close(serde_json::json!({})).await.is_err());
  assert!(
    client
      .fund_batch_detail_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .fund_trans_page_pay(serde_json::json!({ "out_biz_no": "O1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .fund_trans_app_pay(&serde_json::json!({ "out_biz_no": "O1" }))
      .is_err()
  );
  assert!(
    client
      .fund_auth_order_app_freeze(&serde_json::json!({ "out_order_no": "O1" }))
      .is_err()
  );
  assert!(
    client
      .pcredit_huabei_auth_settle_apply(serde_json::json!({ "agreement_no": "A1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .data_dataservice_ad_data_query(serde_json::json!({ "query_type": "SUMMARY" }))
      .await
      .is_err()
  );
  assert!(
    client
      .payment_trade_order_create(serde_json::json!({ "partner_id": "P1" }))
      .await
      .is_err()
  );

  assert!(captured.lock().unwrap().is_empty());
}
