//! End-to-end tests for the Alipay v2 face verification / OCR / smilepay,
//! data & ad, special fee rate, risk, commerce, ant merchant shop, koubei and
//! qipan (棋盘密云) endpoints.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_alipay::{AlipayClient, AlipayConfig, AlipayUploadFile};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};

const APP_PRIVATE: &str = include_str!("fixtures/app_private.pem");
const APP_PUBLIC: &str = include_str!("fixtures/app_public.pem");
const ALIPAY_PRIVATE: &str = include_str!("fixtures/alipay_private.pem");
const ALIPAY_PUBLIC: &str = include_str!("fixtures/alipay_public.pem");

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
  responses: Arc<Mutex<Vec<String>>>,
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

  let node = {
    let mut responses = state.responses.lock().unwrap();
    if responses.len() > 1 {
      responses.remove(0)
    } else {
      responses
        .first()
        .cloned()
        .unwrap_or_else(|| r#"{"code":"10000","msg":"Success"}"#.to_string())
    }
  };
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

fn client_for(gateway: &str) -> AlipayClient {
  let config = AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC)
    .unwrap()
    .gateway(gateway);
  AlipayClient::new(config).unwrap()
}

fn biz_of(captured: &Captured, index: usize) -> serde_json::Value {
  let captured = captured.lock().unwrap();
  serde_json::from_str(captured[index].params.get("biz_content").unwrap()).unwrap()
}

fn method_of(captured: &Captured, index: usize) -> String {
  let captured = captured.lock().unwrap();
  captured[index].params.get("method").cloned().unwrap_or_default()
}

#[tokio::test]
async fn face_verification_certification_and_liveness() {
  let (state, captured) = state_for(&[
    r#"{"code":"10000","msg":"Success","certify_id":"CERT_1","web_url":"https://face.example.com/1"}"#,
    r#"{"code":"10000","msg":"Success","certify_state":"PASS","score":"98.5","quality":"0.9","alive_photo":"BASE64PHOTO","attack_flag":"N"}"#,
    r#"{"code":"10000","msg":"Success","certify_id":"CERT_2"}"#,
    r#"{"code":"10000","msg":"Success","certify_url":"https://face.example.com/h5"}"#,
    r#"{"code":"10000","msg":"Success","passed":"T"}"#,
    r#"{"code":"10000","msg":"Success","certify_no":"CERT_NO_1","passed":"T","score":"99.0","quality":"0.95","mismatch_reason":""}"#,
    r#"{"code":"10000","msg":"Success","certify_id":"CERT_3","web_url":"https://liveness.example.com/1"}"#,
    r#"{"code":"10000","msg":"Success","certify_state":"PASS","quality":"0.88","alive_photo":"BASE64LIVE"}"#,
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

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
  assert_eq!(init.web_url.as_deref(), Some("https://face.example.com/1"));

  let query = client
    .face_verification_query(serde_json::json!({ "certify_id": "CERT_1" }))
    .await
    .unwrap();
  assert_eq!(query.certify_state.as_deref(), Some("PASS"));
  assert_eq!(query.score.as_deref(), Some("98.5"));
  assert_eq!(query.attack_flag.as_deref(), Some("N"));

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
    .face_certify_query(serde_json::json!({ "certify_id": "CERT_2" }))
    .await
    .unwrap();
  assert_eq!(certify_query.passed.as_deref(), Some("T"));

  let source = client
    .face_source_certify(serde_json::json!({
      "outer_biz_no": "OUT_3",
      "cert_type": "IDENTITY_CARD",
      "cert_no": "110101199001011234",
      "cert_name": "张三",
      "face_picture": "BASE64FACE"
    }))
    .await
    .unwrap();
  assert_eq!(source.certify_no.as_deref(), Some("CERT_NO_1"));
  assert_eq!(source.passed.as_deref(), Some("T"));
  assert_eq!(source.score.as_deref(), Some("99.0"));

  let check_init = client
    .face_check_initialize(serde_json::json!({
      "outer_order_no": "OUT_4",
      "biz_code": "LIVENESS"
    }))
    .await
    .unwrap();
  assert_eq!(check_init.certify_id.as_deref(), Some("CERT_3"));
  assert_eq!(
    check_init.web_url.as_deref(),
    Some("https://liveness.example.com/1")
  );

  let check_query = client
    .face_check_query(serde_json::json!({ "certify_id": "CERT_3" }))
    .await
    .unwrap();
  assert_eq!(check_query.certify_state.as_deref(), Some("PASS"));
  assert_eq!(check_query.quality.as_deref(), Some("0.88"));

  let methods: Vec<String> = (0..8).map(|i| method_of(&captured, i)).collect();
  assert_eq!(
    methods,
    vec![
      "datadigital.fincloud.generalsaas.face.verification.initialize",
      "datadigital.fincloud.generalsaas.face.verification.query",
      "datadigital.fincloud.generalsaas.face.certify.initialize",
      "datadigital.fincloud.generalsaas.face.certify.verify",
      "datadigital.fincloud.generalsaas.face.certify.query",
      "datadigital.fincloud.generalsaas.face.source.certify",
      "datadigital.fincloud.generalsaas.face.check.initialize",
      "datadigital.fincloud.generalsaas.face.check.query",
    ]
  );
  let biz = biz_of(&captured, 0);
  assert_eq!(biz["outer_order_no"], "OUT_1");
  assert_eq!(biz["cert_name"], "张三");
  let biz = biz_of(&captured, 5);
  assert_eq!(biz["face_picture"], "BASE64FACE");
}

#[tokio::test]
async fn ocr_and_smilepay() {
  let (state, captured) = state_for(&[
    r#"{"code":"10000","msg":"Success","ocr_data":"{\"name\":\"张三\"}","certify_id":"OCR_1"}"#,
    r#"{"code":"10000","msg":"Success","certify_id":"OCR_2"}"#,
    r#"{"code":"10000","msg":"Success","certify_id":"OCR_3","ocr_data":"{\"number\":\"1234\"}"}"#,
    r#"{"code":"10000","msg":"Success","ret_code_sub":"SUCCESS","ret_message_sub":"ok","zim_id":"ZIM_1","zim_init_client_data":"CLIENT_DATA"}"#,
    r#"{"code":"10000","msg":"Success","uid":"2088100000000001","open_id":"OPEN_1","uid_tel_pair_list":[{"user_id":"2088100000000001","open_id":"OPEN_1"}],"age_check_result":"ADULT","cert_no":"110101199001011234","cert_name":"张三","face_id":"FACE_1"}"#,
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let server = client
    .ocr_server_detect(serde_json::json!({
      "ocr_type": "ID_CARD",
      "outer_order_no": "OUT_1",
      "image_content": "BASE64IMG"
    }))
    .await
    .unwrap();
  assert_eq!(server.certify_id.as_deref(), Some("OCR_1"));
  assert!(server.ocr_data.as_deref().unwrap().contains("张三"));

  let mobile = client
    .ocr_mobile_initialize(serde_json::json!({
      "outer_order_no": "OUT_2",
      "biz_code": "ID_CARD"
    }))
    .await
    .unwrap();
  assert_eq!(mobile.certify_id.as_deref(), Some("OCR_2"));

  let common = client
    .ocr_common_detect(serde_json::json!({
      "ocr_type": "BANK_CARD",
      "outer_order_no": "OUT_3",
      "file_content": "BASE64IMG"
    }))
    .await
    .unwrap();
  assert_eq!(common.certify_id.as_deref(), Some("OCR_3"));
  assert!(common.ocr_data.as_deref().unwrap().contains("1234"));

  let smile = client
    .zoloz_authentication_smilepay_initialize(serde_json::json!({
      "biz_id": "BIZ_1",
      "scene": "pay"
    }))
    .await
    .unwrap();
  assert_eq!(smile.zim_id.as_deref(), Some("ZIM_1"));
  assert_eq!(smile.zim_init_client_data.as_deref(), Some("CLIENT_DATA"));
  assert_eq!(smile.ret_code_sub.as_deref(), Some("SUCCESS"));

  let ftoken = client
    .zoloz_authentication_customer_ftoken_query(serde_json::json!({
      "ftoken": "FTOKEN_1",
      "biz_type": "PAY"
    }))
    .await
    .unwrap();
  assert_eq!(ftoken.uid.as_deref(), Some("2088100000000001"));
  assert_eq!(ftoken.age_check_result.as_deref(), Some("ADULT"));
  assert_eq!(ftoken.uid_tel_pair_list.len(), 1);
  assert_eq!(ftoken.face_id.as_deref(), Some("FACE_1"));

  let methods: Vec<String> = (0..5).map(|i| method_of(&captured, i)).collect();
  assert_eq!(
    methods,
    vec![
      "datadigital.fincloud.generalsaas.ocr.server.detect",
      "datadigital.fincloud.generalsaas.ocr.mobile.initialize",
      "datadigital.fincloud.generalsaas.ocr.common.detect",
      "zoloz.authentication.smilepay.initialize",
      "zoloz.authentication.customer.ftoken.query",
    ]
  );
  let biz = biz_of(&captured, 2);
  assert_eq!(biz["ocr_type"], "BANK_CARD");
  assert_eq!(biz["file_content"], "BASE64IMG");
}

#[tokio::test]
async fn data_bills_and_ad_apis() {
  let (state, captured) = state_for(&[
    r#"{"code":"10000","msg":"Success","total_amount":"1000.00","available_amount":"900.00","freeze_amount":"50.00","settle_amount":"50.00"}"#,
    r#"{"code":"10000","msg":"Success","page_no":"1","page_size":"10","total_size":"1","detail_list":[{"trans_dt":"2024-01-01","account_log_id":"LOG_1","alipay_order_no":"2024010122001","merchant_order_no":"ORDER_1","trans_amount":"100.00","balance":"1000.00","type":"TRADE","direction":"IN","bill_source":"ALIPAY"}]}"#,
    r#"{"code":"10000","msg":"Success","file_id":"FILE_1"}"#,
    r#"{"code":"10000","msg":"Success","status":"SUCCESS","download_url":"https://bill.example.com/FILE_1.pdf","error_message":""}"#,
    r#"{"code":"10000","msg":"Success"}"#,
    r#"{"code":"10000","msg":"Success","data_list":[{"data_id":"D1","biz_date":"2024-01-01","impression":1000,"click":50,"cost":1200,"plan_name":"计划A","plan_id":"PLAN_1","cost_format":"12.00","click_rate":"0.05","conv_result":"3","cvr":"0.06","conversion_data_list":[{"conversion_type":"PAY","conversion_type_name":"支付","conversion_result":"3"}]}],"total":1}"#,
    r#"{"code":"10000","msg":"Success","page_no":1,"page_size":10,"total":1,"list":[{"id":1001,"type":"LANDING","name":"推广页A","gmt_create":"2024-01-01 00:00:00","property_list":[{"key":"k","name":"名称","type":"TEXT","value":"v"}]}]}"#,
    r#"{"code":"10000","msg":"Success","page_no":1,"page_size":10,"total":1,"conversion_id":"CONV_1","list":[{"biz_no":"BIZ_1","property_list":[{"key":"phone","name":"手机","type":"TEXT","value":"13800000000"}],"encrypt_uid":"ENC_UID"}]}"#,
    r#"{"code":"10000","msg":"Success","status":"FINISHED","finish_time":"2024-01-01 12:00:00","task_reward_amount":"100"}"#,
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let balance = client
    .data_bill_balance_query(serde_json::json!({}))
    .await
    .unwrap();
  assert_eq!(balance.total_amount.as_deref(), Some("1000.00"));
  assert_eq!(balance.available_amount.as_deref(), Some("900.00"));
  assert_eq!(balance.freeze_amount.as_deref(), Some("50.00"));

  let logs = client
    .data_bill_account_log_query(serde_json::json!({
      "start_time": "2024-01-01 00:00:00",
      "end_time": "2024-01-02 00:00:00",
      "page_no": 1,
      "page_size": 10
    }))
    .await
    .unwrap();
  assert_eq!(logs.total_size.as_deref(), Some("1"));
  assert_eq!(logs.detail_list[0].account_log_id, "LOG_1");
  assert_eq!(logs.detail_list[0].r#type, "TRADE");
  assert_eq!(logs.detail_list[0].trans_amount, "100.00");

  let apply = client
    .data_bill_ereceipt_apply(serde_json::json!({
      "type": "TRADE",
      "key": "2024010122001"
    }))
    .await
    .unwrap();
  assert_eq!(apply.file_id.as_deref(), Some("FILE_1"));

  let ereceipt = client
    .data_bill_ereceipt_query(serde_json::json!({ "file_id": "FILE_1" }))
    .await
    .unwrap();
  assert_eq!(ereceipt.status.as_deref(), Some("SUCCESS"));
  assert_eq!(
    ereceipt.download_url.as_deref(),
    Some("https://bill.example.com/FILE_1.pdf")
  );

  client
    .data_service_ad_conversion_upload(serde_json::json!({
      "biz_token": "TOKEN_1",
      "conversion_data_list": [{ "conversion_type": "PAY", "conversion_time": "2024-01-01 00:00:00" }]
    }))
    .await
    .unwrap();

  let report = client
    .data_service_ad_reportdata_query(serde_json::json!({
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
  assert_eq!(report.data_list[0].cost, 1200);
  assert_eq!(report.data_list[0].conversion_data_list[0].conversion_type, "PAY");

  let pages = client
    .data_service_ad_promotepage_batchquery(serde_json::json!({
      "biz_token": "TOKEN_1",
      "principal_tag": "TAG_1",
      "page_no": 1,
      "page_size": 10
    }))
    .await
    .unwrap();
  assert_eq!(pages.total, 1);
  assert_eq!(pages.list[0].id, 1001);
  assert_eq!(pages.list[0].property_list[0].key, "k");

  let leads = client
    .data_service_ad_promotepage_download(serde_json::json!({
      "start_date": "2024-01-01",
      "end_date": "2024-01-02",
      "page_no": 1,
      "page_size": 10,
      "biz_token": "TOKEN_1",
      "principal_tag": "TAG_1",
      "promote_page_id": 1001
    }))
    .await
    .unwrap();
  assert_eq!(leads.conversion_id.as_deref(), Some("CONV_1"));
  assert_eq!(leads.list[0].biz_no, "BIZ_1");
  assert_eq!(leads.list[0].encrypt_uid, "ENC_UID");

  let task = client
    .data_service_xlight_task_query(serde_json::json!({ "biz_id": "TASK_1" }))
    .await
    .unwrap();
  assert_eq!(task.status.as_deref(), Some("FINISHED"));
  assert_eq!(task.task_reward_amount.as_deref(), Some("100"));

  let methods: Vec<String> = (0..9).map(|i| method_of(&captured, i)).collect();
  assert_eq!(
    methods,
    vec![
      "alipay.data.bill.balance.query",
      "alipay.data.bill.accountlog.query",
      "alipay.data.bill.ereceipt.apply",
      "alipay.data.bill.ereceipt.query",
      "alipay.data.dataservice.ad.conversion.upload",
      "alipay.data.dataservice.ad.reportdata.query",
      "alipay.data.dataservice.ad.promotepage.batchquery",
      "alipay.data.dataservice.ad.promotepage.download",
      "alipay.data.dataservice.xlight.task.query",
    ]
  );
  let biz = biz_of(&captured, 4);
  assert_eq!(biz["biz_token"], "TOKEN_1");
  assert_eq!(biz["conversion_data_list"][0]["conversion_type"], "PAY");
}

#[tokio::test]
async fn fee_adjust_and_complaint_uploads() {
  let (state, captured) = state_for(&[
    r#"{"code":"10000","msg":"Success"}"#,
    r#"{"code":"10000","msg":"Success","file_name":"evidence.png","file_key":"FILE_KEY_1","file_url":"https://file.example.com/evidence.png"}"#,
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let mut fields = BTreeMap::new();
  fields.insert("account".to_string(), "test@alipay.com".to_string());
  fields.insert("product_code".to_string(), "FACE_TO_FACE_PAYMENT".to_string());
  fields.insert("application_fee".to_string(), "0.38".to_string());
  fields.insert("cert_type".to_string(), "DEFAULT_LICENSE".to_string());
  let files = [
    AlipayUploadFile::new("attachment", "license.jpg", b"LICENSE"),
    AlipayUploadFile::new("shop_scene_pic", "scene.jpg", b"SCENE"),
  ];
  let resp = client.open_fee_adjust_apply(&fields, &files).await.unwrap();
  assert_eq!(resp.code, "10000");

  let uploaded = client
    .security_risk_complaint_file_upload("evidence.png", b"PNGDATA")
    .await
    .unwrap();
  assert_eq!(uploaded.file_name.as_deref(), Some("evidence.png"));
  assert_eq!(uploaded.file_key.as_deref(), Some("FILE_KEY_1"));
  assert_eq!(
    uploaded.file_url.as_deref(),
    Some("https://file.example.com/evidence.png")
  );

  {
    let captured = captured.lock().unwrap();
    let first = &captured[0];
    assert_eq!(
      first.params.get("method").map(String::as_str),
      Some("alipay.open.fee.adjust.apply")
    );
    assert_eq!(
      first.params.get("account").map(String::as_str),
      Some("test@alipay.com")
    );
    assert_eq!(
      first.params.get("application_fee").map(String::as_str),
      Some("0.38")
    );
    assert!(!first.params.contains_key("biz_content"));
    assert!(first.content_type.starts_with("multipart/form-data; boundary="));
    assert!(first.body.contains("name=\"account\""));
    assert!(first.body.contains("test@alipay.com"));
    assert!(
      first
        .body
        .contains("name=\"attachment\"; filename=\"license.jpg\"")
    );
    assert!(first.body.contains("LICENSE"));
    assert!(
      first
        .body
        .contains("name=\"shop_scene_pic\"; filename=\"scene.jpg\"")
    );
    assert!(first.body.contains("SCENE"));

    let second = &captured[1];
    assert_eq!(
      second.params.get("method").map(String::as_str),
      Some("alipay.security.risk.complaint.file.upload")
    );
    assert!(
      second
        .body
        .contains("name=\"file_content\"; filename=\"evidence.png\"")
    );
    assert!(second.body.contains("PNGDATA"));
  }
}

#[tokio::test]
async fn risk_complaints_and_risk_queries() {
  let (state, captured) = state_for(&[
    r#"{"code":"10000","msg":"Success","complaint_process_success":true}"#,
    r#"{"code":"10000","msg":"Success","id":10001,"opposite_pid":"2088100000000002","opposite_name":"商户A","complain_amount":"100.00","contact":"13800000000","gmt_complain":"2024-01-01 00:00:00","complain_content":"未收到货","trade_no":"2024010122001","status":"PROCESSING","status_description":"处理中","process_code":"REFUND","process_message":"已退款","process_img_url_list":["https://img.example.com/1.png"],"task_id":"TASK_1","complaint_trade_info_list":[{"id":1,"complaint_record_id":10001,"trade_no":"2024010122001","out_no":"ORDER_1","amount":"100.00","status":"REFUNDED"}]}"#,
    r#"{"code":"10000","msg":"Success","total_size":1,"current_page":1,"page_size":10,"complaint_list":[{"id":10001,"opposite_pid":"2088100000000002","complain_amount":"100.00","status":"PROCESSING","trade_no":"2024010122001"}]}"#,
    r#"{"code":"10000","msg":"Success","risk_result":[{"risk_type":"AWARDING","risk_value":"HIGH","risk_desc":"高风险","info_code":"R1"}]}"#,
    r#"{"code":"10000","msg":"Success","risk_result":[{"risk_type":"PURCHASE","risk_value":"MEDIUM","risk_desc":"中风险","info_code":"R2"}]}"#,
    r#"{"code":"10000","msg":"Success","risk_result":[{"risk_type":"SCALPER","risk_value":"LOW","risk_desc":"低风险","info_code":"R3"}]}"#,
    r#"{"code":"10000","msg":"Success","risk_result":[{"risk_type":"FARMING","risk_value":"HIGH","risk_desc":"高风险","info_code":"R4"}]}"#,
    r#"{"code":"10000","msg":"Success","risk_result":[{"risk_type":"NSF","risk_value":"MEDIUM","risk_desc":"中风险","info_code":"R5"}]}"#,
    r#"{"code":"10000","msg":"Success","request_id":"REQ_1","result_code":"SUCCESS","result_msg":"ok","suggestion":"review","is_meter":true,"meter_products":"CONTENT","is_sync":true,"detect_check_labels":{"label":"TEXT","rate":"0.8","sub_check_labels":[{"hit_strategy":1,"sub_label":"AD","rate":"0.6"}]}}"#,
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let finished = client
    .security_risk_complaint_process_finish(serde_json::json!({
      "id_list": [10001],
      "process_code": "REFUND",
      "process_message": "已退款"
    }))
    .await
    .unwrap();
  assert!(finished.complaint_process_success);

  let info = client
    .security_risk_complaint_info_query(serde_json::json!({ "complaint_ids": [10001] }))
    .await
    .unwrap();
  assert_eq!(info.detail.id, 10001);
  assert_eq!(info.detail.opposite_name, "商户A");
  assert_eq!(info.detail.status, "PROCESSING");
  assert_eq!(info.detail.complaint_trade_info_list[0].trade_no, "2024010122001");
  assert_eq!(info.detail.process_img_url_list.len(), 1);

  let list = client
    .security_risk_complaint_info_batchquery(serde_json::json!({
      "current_page": 1,
      "page_size": 10
    }))
    .await
    .unwrap();
  assert_eq!(list.total_size, 1);
  assert_eq!(list.complaint_list[0].id, 10001);

  let base = serde_json::json!({
    "role": "MERCHANT",
    "risk_type": "ALL",
    "service": "SVC",
    "merchant_scene": "SCENE",
    "scene": "SCENE",
    "business_code": "BIZ",
    "channel": "ALIPAY"
  });

  let awarding = client
    .security_risk_marketing_awarding_query(base.clone())
    .await
    .unwrap();
  assert_eq!(awarding.risk_result[0].risk_value, "HIGH");

  let purchase = client
    .security_risk_marketing_purchase_query(base.clone())
    .await
    .unwrap();
  assert_eq!(purchase.risk_result[0].info_code, "R2");

  let scalper = client
    .security_risk_industry_scalper_query(base.clone())
    .await
    .unwrap();
  assert_eq!(scalper.risk_result[0].risk_type, "SCALPER");

  let farming = client
    .security_risk_industry_farming_query(base.clone())
    .await
    .unwrap();
  assert_eq!(farming.risk_result[0].risk_value, "HIGH");

  let nsf = client.security_risk_industry_nsf_query(base).await.unwrap();
  assert_eq!(nsf.risk_result[0].info_code, "R5");

  let detect = client
    .security_risk_content_sync_detect(serde_json::json!({
      "request_id": "REQ_1",
      "products": ["CONTENT"],
      "channel": "ALIPAY",
      "content_type": "TEXT",
      "data_list": [{ "content": "测试内容" }]
    }))
    .await
    .unwrap();
  assert_eq!(detect.suggestion.as_deref(), Some("review"));
  assert!(detect.is_meter);
  assert_eq!(
    detect.detect_check_labels.as_ref().unwrap().sub_check_labels[0].sub_label,
    "AD"
  );

  let methods: Vec<String> = (0..9).map(|i| method_of(&captured, i)).collect();
  assert_eq!(
    methods,
    vec![
      "alipay.security.risk.complaint.process.finish",
      "alipay.security.risk.complaint.info.query",
      "alipay.security.risk.complaint.info.batchquery",
      "alipay.security.risk.marketing.awarding.query",
      "alipay.security.risk.marketing.purchase.query",
      "alipay.security.risk.industry.scalper.query",
      "alipay.security.risk.industry.farming.query",
      "alipay.security.risk.industry.nsf.query",
      "alipay.security.risk.content.sync.detect",
    ]
  );
  let biz = biz_of(&captured, 0);
  assert_eq!(biz["process_code"], "REFUND");
  let biz = biz_of(&captured, 3);
  assert_eq!(biz["role"], "MERCHANT");
  assert_eq!(biz["channel"], "ALIPAY");
}

#[tokio::test]
async fn commerce_and_ant_merchant_shop() {
  let (state, captured) = state_for(&[
    r#"{"code":"10000","msg":"Success"}"#,
    r#"{"code":"10000","msg":"Success"}"#,
    r#"{"code":"10000","msg":"Success","apply_voucher_code_list":"V_1,V_2"}"#,
    r#"{"code":"10000","msg":"Success","voucher_verify_status":true}"#,
    r#"{"code":"10000","msg":"Success","order_id":"ORDER_1"}"#,
    r#"{"code":"10000","msg":"Success","order_id":"ORDER_2"}"#,
    r#"{"code":"10000","msg":"Success","account_audit":true,"risk_audit":false,"order_id":"ORDER_3"}"#,
    r#"{"code":"10000","msg":"Success","ip_role_id":["2088100000000001"],"merchant_name":"商户A","status":"SUCCESS","apply_time":"2024-01-01 00:00:00","ext_info":"{}"}"#,
    r#"{"code":"10000","msg":"Success","shop_id":"SHOP_1","business_address":{"city_code":"310100","district_code":"310101","address":"人民路1号","province_code":"310000"},"shop_category":"FOOD","store_id":"STORE_1","shop_type":"DIRECT","ip_role_id":"2088100000000001","shop_name":"门店A","contact_phone":"021-12345678","contact_mobile":"13800000000","cert_no":"91310000000000001X","out_door_images":["IMG_1"],"new_shop_category":"201"}"#,
    r#"{"code":"10000","msg":"Success","shop_infos":[{"shop_id":"SHOP_1","business_address":{"city_code":"310100","district_code":"310101","address":"人民路1号","province_code":"310000"},"shop_category":"FOOD","new_shop_category":"201","store_id":"STORE_1","shop_type":"DIRECT","shop_name":"门店A","shop_status":"OPEN","shop_info_status":"AUDITED","business_time":[{"week_day":1,"open_time":"09:00","close_time":"18:00"}]}],"total_pages":1,"alipay_poiid":"POI_1"}"#,
    r#"{"code":"10000","msg":"Success"}"#,
    r#"{"code":"10000","msg":"Success","image_id":"IMG_1"}"#,
    r#"{"code":"10000","msg":"Success","mcc_info_list":[{"mcc_level_1":"5812","mcc_level_1_name":"餐饮","mcc_level_2":"581201","mcc_level_2_name":"中餐","is_special":false,"special_qual_required":true,"mcc_requirements":"需食品经营许可证"}]}"#,
    r#"{"code":"10000","msg":"Success"}"#,
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  client
    .commerce_transport_nfccard_send(serde_json::json!({
      "issue_org_no": "ORG_1",
      "card_no": "CARD_1",
      "card_status": "NORMAL"
    }))
    .await
    .unwrap();

  client
    .commerce_air_callcenter_trade_apply(serde_json::json!({
      "scene_code": "AIR_TICKET",
      "op_code": "APPLY",
      "channel": "CALL_CENTER",
      "target_id": "TARGET_1",
      "target_id_type": "ORDER",
      "trade_apply_params": { "amount": "100.00" }
    }))
    .await
    .unwrap();

  let benefit = client
    .commerce_benefit_apply(serde_json::json!({
      "activity_code": "ACT_1",
      "trade_no": "2024010122001",
      "user_account": "user@example.com",
      "platform": "ALIPAY"
    }))
    .await
    .unwrap();
  assert_eq!(benefit.apply_voucher_code_list.as_deref(), Some("V_1,V_2"));

  let verify = client
    .commerce_benefit_verify(serde_json::json!({
      "activity_code": "ACT_1",
      "voucher_code": "V_1",
      "user_account": "user@example.com",
      "trade_no": "2024010122001"
    }))
    .await
    .unwrap();
  assert!(verify.voucher_verify_status);

  let modified = client
    .ant_merchant_shop_modify(serde_json::json!({ "shop_id": "SHOP_1", "shop_name": "门店B" }))
    .await
    .unwrap();
  assert_eq!(modified.order_id.as_deref(), Some("ORDER_1"));

  let created = client
    .ant_merchant_shop_create(serde_json::json!({
      "business_address": { "city_code": "310100", "district_code": "310101", "address": "人民路1号", "province_code": "310000" },
      "shop_category": "FOOD",
      "store_id": "STORE_1",
      "shop_type": "DIRECT",
      "ip_role_id": "2088100000000001",
      "shop_name": "门店A"
    }))
    .await
    .unwrap();
  assert_eq!(created.order_id.as_deref(), Some("ORDER_2"));

  let consult = client
    .ant_merchant_shop_consult(serde_json::json!({
      "business_address": { "city_code": "310100", "district_code": "310101", "address": "人民路1号", "province_code": "310000" },
      "shop_category": "FOOD",
      "store_id": "STORE_1",
      "shop_type": "DIRECT",
      "ip_role_id": "2088100000000001",
      "shop_name": "门店A"
    }))
    .await
    .unwrap();
  assert!(consult.account_audit);
  assert!(!consult.risk_audit);
  assert_eq!(consult.order_id.as_deref(), Some("ORDER_3"));

  let order = client
    .ant_merchant_order_query(serde_json::json!({ "order_id": "ORDER_1" }))
    .await
    .unwrap();
  assert_eq!(order.status, "SUCCESS");
  assert_eq!(order.merchant_name, "商户A");
  assert_eq!(order.ip_role_id, vec!["2088100000000001".to_string()]);

  let shop = client
    .ant_merchant_shop_query(serde_json::json!({ "shop_id": "SHOP_1" }))
    .await
    .unwrap();
  assert_eq!(shop.shop_id.as_deref(), Some("SHOP_1"));
  assert_eq!(shop.shop_name.as_deref(), Some("门店A"));
  assert_eq!(shop.business_address.as_ref().unwrap().city_code, "310100");
  assert_eq!(shop.out_door_images, vec!["IMG_1".to_string()]);

  let page = client
    .ant_merchant_shop_page_query(serde_json::json!({
      "ip_role_id": "2088100000000001",
      "page_num": 1,
      "page_size": 10
    }))
    .await
    .unwrap();
  assert_eq!(page.total_pages, 1);
  assert_eq!(page.alipay_poiid.as_deref(), Some("POI_1"));
  assert_eq!(page.shop_infos[0].shop_id, "SHOP_1");
  assert_eq!(page.shop_infos[0].business_time[0].open_time, "09:00");

  client
    .ant_merchant_shop_close(serde_json::json!({ "shop_id": "SHOP_1" }))
    .await
    .unwrap();

  let image = client
    .ant_merchant_expand_indirect_image_upload("png", "logo.png", b"PNGDATA")
    .await
    .unwrap();
  assert_eq!(image.image_id.as_deref(), Some("IMG_1"));

  let mcc = client
    .ant_merchant_expand_mcc_query(serde_json::json!({ "mcc_level_1": "5812" }))
    .await
    .unwrap();
  assert_eq!(mcc.mcc_info_list[0].mcc_level_2_name, "中餐");
  assert!(mcc.mcc_info_list[0].special_qual_required);

  client
    .ant_merchant_expand_shop_receipt_account_save(serde_json::json!({
      "shop_id": "SHOP_1",
      "receipt_account_id": "2088100000000003"
    }))
    .await
    .unwrap();

  let methods: Vec<String> = (0..13).map(|i| method_of(&captured, i)).collect();
  assert_eq!(
    methods,
    vec![
      "alipay.commerce.transport.nfccard.send",
      "alipay.commerce.air.callcenter.trade.apply",
      "alipay.commerce.operation.gamemarketing.benefit.apply",
      "alipay.commerce.operation.gamemarketing.benefit.verify",
      "ant.merchant.expand.shop.modify",
      "ant.merchant.expand.shop.create",
      "ant.merchant.expand.shop.consult",
      "ant.merchant.expand.order.query",
      "ant.merchant.expand.shop.query",
      "ant.merchant.expand.shop.page.query",
      "ant.merchant.expand.shop.close",
      "ant.merchant.expand.indirect.image.upload",
      "ant.merchant.expand.mcc.query",
    ]
  );
  {
    let captured = captured.lock().unwrap();
    let upload = &captured[11];
    assert_eq!(upload.params.get("image_type").map(String::as_str), Some("png"));
    assert!(
      upload
        .body
        .contains("name=\"image_content\"; filename=\"logo.png\"")
    );
    assert!(upload.body.contains("PNGDATA"));
  }
}

#[tokio::test]
async fn koubei_trade_and_ticket_codes() {
  let (state, captured) = state_for(&[
    r#"{"code":"10000","msg":"Success","out_order_no":"OUT_1","order_no":"ORDER_1","trade_no":"2024010122001","buyer_id":"2088100000000002","buyer_id_type":"ALIPAY_USER_ID","total_amount":"100.00","receipt_amount":"90.00","buyer_pay_amount":"80.00","merchant_discount_amount":"10.00","platform_discount_amount":"10.00","discount_detail_list":[{"id":"D1","name":"满减","type":"FULL_REDUCTION","amount":"10.00"}],"order_status":"PAID","pay_channel":"ALIPAY","create_time":"2024-01-01 00:00:00","gmt_payment_time":"2024-01-01 00:01:00"}"#,
    r#"{"code":"10000","msg":"Success","order_no":"ORDER_2","qr_code":"https://qr.alipay.com/kb"}"#,
    r#"{"code":"10000","msg":"Success","order_no":"ORDER_3","trade_no":"2024010122003","cashier_order_id":"CASHIER_1"}"#,
    r#"{"code":"10000","msg":"Success","buyer_pay_amount":"90.00","request_id":"REQ_1","m_card_detail":{"name":"会员卡","available_amount":"20.00","pay_amount":"80.00"},"discount_detail":{"id":"D1","discount_desc":["满100减10"],"discount_type":"FULL_REDUCTION","is_hit":"true","is_purchased":"false","name":"满减","discount_amount":"10.00"}}"#,
    r#"{"code":"10000","msg":"Success","order_no":"ORDER_3","out_request_no":"REFUND_1","real_refund_amount":"90.00"}"#,
    r#"{"code":"10000","msg":"Success","order_no":"ORDER_3","out_order_no":"OUT_3","partner_id":"2088100000000001","trade_no":"2024010122003","status":"PAID","buyer_id":"2088100000000002","biz_product":"ITEM_ORDER","gmt_create":"2024-01-01 00:00:00","gmt_modified":"2024-01-01 00:01:00","total_amount":"100.00","real_pay_amount":"90.00","deliver_seller_real_amount":"80.00","item_order_vo":[{"item_order_no":"ITEM_ORDER_1","sku_id":"SKU_1","quantity":1,"price":"100.00","status":"PAID"}]}"#,
    r#"{"code":"10000","msg":"Success","request_id":"REQ_1","biz_code":"SUCCESS"}"#,
    r#"{"code":"10000","msg":"Success","request_id":"REQ_2","biz_code":"SUCCESS"}"#,
    r#"{"code":"10000","msg":"Success","ticket_code":"TICKET_1","ticket_status":"VALID","ticket_status_desc":"有效","item_name":"套餐","item_id":"ITEM_1","original_price":"100.00","current_price":"90.00","effect_date":"2024-01-01","expire_date":"2024-02-01","voucher_id":"V_1","order_no":"ORDER_3","time_cards":"TC","ticket_trans_info_list":[{"ticket_trans_id":"TT_1","ticket_trans_type":"SEND","create_time":"2024-01-01 00:00:00","last_modify_time":"2024-01-01 00:00:00","quantity":"1"}]}"#,
    r#"{"code":"10000","msg":"Success","request_id":"REQ_3","biz_code":"SUCCESS"}"#,
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let consult = client
    .koubei_trade_order_aggregate_consult(serde_json::json!({
      "shop_id": "SHOP_1",
      "total_amount": "100.00"
    }))
    .await
    .unwrap();
  assert_eq!(consult.order_no.as_deref(), Some("ORDER_1"));
  assert_eq!(consult.buyer_pay_amount.as_deref(), Some("80.00"));
  assert_eq!(consult.discount_detail_list[0].amount, "10.00");
  assert_eq!(consult.order_status.as_deref(), Some("PAID"));

  let precreate = client
    .koubei_trade_order_precreate(serde_json::json!({
      "request_id": "REQ_1",
      "biz_type": "ITEM_ORDER"
    }))
    .await
    .unwrap();
  assert_eq!(precreate.order_no.as_deref(), Some("ORDER_2"));
  assert_eq!(precreate.qr_code.as_deref(), Some("https://qr.alipay.com/kb"));

  let buy = client
    .koubei_trade_itemorder_buy(serde_json::json!({
      "out_order_no": "OUT_3",
      "subject": "套餐",
      "biz_product": "ITEM_ORDER",
      "biz_scene": "SHOP",
      "shop_id": "SHOP_1",
      "buyer_id": "2088100000000002",
      "total_amount": "100.00",
      "item_order_details": [{ "item_id": "ITEM_1", "quantity": 1, "price": "100.00" }]
    }))
    .await
    .unwrap();
  assert_eq!(buy.order_no.as_deref(), Some("ORDER_3"));
  assert_eq!(buy.trade_no.as_deref(), Some("2024010122003"));
  assert_eq!(buy.cashier_order_id.as_deref(), Some("CASHIER_1"));

  let order_consult = client
    .koubei_trade_order_consult(serde_json::json!({
      "request_id": "REQ_1",
      "user_id": "2088100000000002",
      "total_amount": "100.00",
      "shop_id": "SHOP_1"
    }))
    .await
    .unwrap();
  assert_eq!(order_consult.buyer_pay_amount.as_deref(), Some("90.00"));
  assert_eq!(
    order_consult.m_card_detail.as_ref().unwrap().available_amount,
    "20.00"
  );
  assert_eq!(
    order_consult.discount_detail.as_ref().unwrap().discount_desc,
    vec!["满100减10".to_string()]
  );

  let refund = client
    .koubei_trade_itemorder_refund(serde_json::json!({
      "order_no": "ORDER_3",
      "out_request_no": "REFUND_1",
      "refund_infos": [{ "item_order_no": "ITEM_ORDER_1", "refund_amount": "90.00" }]
    }))
    .await
    .unwrap();
  assert_eq!(refund.real_refund_amount.as_deref(), Some("90.00"));

  let query = client
    .koubei_trade_itemorder_query(serde_json::json!({ "order_no": "ORDER_3" }))
    .await
    .unwrap();
  assert_eq!(query.status.as_deref(), Some("PAID"));
  assert_eq!(query.item_order_vo[0].item_order_no, "ITEM_ORDER_1");
  assert_eq!(query.item_order_vo[0].quantity, 1);

  let send = client
    .koubei_trade_ticket_ticketcode_send(serde_json::json!({
      "request_id": "REQ_1",
      "isv_ma_list": ["2088100000000001"],
      "send_order_no": "SEND_1",
      "send_token": "TOKEN_1",
      "order_no": "ORDER_3"
    }))
    .await
    .unwrap();
  assert_eq!(send.biz_code.as_deref(), Some("SUCCESS"));

  let delay = client
    .koubei_trade_ticket_ticketcode_delay(serde_json::json!({
      "request_id": "REQ_2",
      "end_date": "2024-03-01",
      "ticket_code": "TICKET_1",
      "code_type": "TICKET",
      "order_no": "ORDER_3"
    }))
    .await
    .unwrap();
  assert_eq!(delay.request_id.as_deref(), Some("REQ_2"));

  let ticket = client
    .koubei_trade_ticket_ticketcode_query(serde_json::json!({
      "ticket_code": "TICKET_1",
      "shop_id": "SHOP_1"
    }))
    .await
    .unwrap();
  assert_eq!(ticket.ticket_status.as_deref(), Some("VALID"));
  assert_eq!(ticket.item_name.as_deref(), Some("套餐"));
  assert_eq!(ticket.ticket_trans_info_list[0].ticket_trans_type, "SEND");

  let cancel = client
    .koubei_trade_ticket_ticketcode_cancel(serde_json::json!({
      "request_id": "REQ_3",
      "request_biz_no": "BIZ_3",
      "ticket_code": "TICKET_1"
    }))
    .await
    .unwrap();
  assert_eq!(cancel.biz_code.as_deref(), Some("SUCCESS"));

  let methods: Vec<String> = (0..10).map(|i| method_of(&captured, i)).collect();
  assert_eq!(
    methods,
    vec![
      "koubei.trade.order.aggregate.consult",
      "koubei.trade.order.precreate",
      "koubei.trade.itemorder.buy",
      "koubei.trade.order.consult",
      "koubei.trade.itemorder.refund",
      "koubei.trade.itemorder.query",
      "koubei.trade.ticket.ticketcode.send",
      "koubei.trade.ticket.ticketcode.delay",
      "koubei.trade.ticket.ticketcode.query",
      "koubei.trade.ticket.ticketcode.cancel",
    ]
  );
  let biz = biz_of(&captured, 0);
  assert_eq!(biz["shop_id"], "SHOP_1");
  assert_eq!(biz["total_amount"], "100.00");
}

#[tokio::test]
async fn qipan_crowds_tags_and_analysis() {
  let (state, captured) = state_for(&[
    r#"{"code":"10000","msg":"Success","crowd_code":"CROWD_1"}"#,
    r#"{"code":"10000","msg":"Success"}"#,
    r#"{"code":"10000","msg":"Success"}"#,
    r#"{"code":"10000","msg":"Success","operation_tag_list":[{"tag_code":"TAG_1","tag_name":"消费能力","tag_desc":"消费能力标签"}]}"#,
    r#"{"code":"10000","msg":"Success","operation_tag":{"tag_code":"TAG_1","tag_name":"消费能力","tag_desc":"消费能力标签","operation_option_list":[{"option_code":"OPT_1","option_name":"等级","option_data_type":"ENUM","option_list":[{"id":1,"value":"1","text":"高","desc":"高消费","parent_id":"0","parent_value":"0"}]}]}}"#,
    r#"{"code":"10000","msg":"Success","crowd_code":"CROWD_2"}"#,
    r#"{"code":"10000","msg":"Success","select_tag_list":[{"tag_id":1,"tag_name":"消费能力","category_tag_option_list":[{"tag_option_category_id":10,"tag_option_category_name":"消费","tag_option_list":[{"text":"高","value":"1","children":[{"text":"很高","value":"11"}]}]}]}]}"#,
    r#"{"code":"10000","msg":"Success","crowd_id":"CROWD_3"}"#,
    r#"{"code":"10000","msg":"Success","count_range":"1000-2000"}"#,
    r#"{"code":"10000","msg":"Success","total_number":"1","crowd_list":[{"crowd_code":"CROWD_1","crowd_name":"人群A","crowd_desc":"描述","external_crowd_code":"EXT_1","status":"READY","processable":true,"apply_channel_list":["ALIPAY"],"crowd_size":"1000","hidden":false}]}"#,
    r#"{"code":"10000","msg":"Success","crowd_info":{"crowd_code":"CROWD_1","crowd_name":"人群A","crowd_desc":"描述","external_crowd_code":"EXT_1","status":"READY","processable":true,"apply_channel_list":["ALIPAY"],"crowd_size":"1000","hidden":false}}"#,
    r#"{"code":"10000","msg":"Success"}"#,
    r#"{"code":"10000","msg":"Success","index_list":[{"index_key":"UV","index_name":"访客数","index_desc":"访客数","index_value":"1000","report_date":"2024-01-01"}]}"#,
    r#"{"code":"10000","msg":"Success","portrait_data_list":[{"portrait_key":"AGE","portrait_name":"年龄","portrait_desc":"年龄分布","coverage":"0.9","report_date":"2024-01-01","data_list":[{"value":"18-25","num":"500"}]}]}"#,
    r#"{"code":"10000","msg":"Success","multi_data_list":[{"object_type":"SHOP","object_id":"SHOP_1","object_name":"门店A","feature_key":"VISIT","user_cnt":"1000","user_ratio":"0.5","avg_num":"2.0"}]}"#,
    r#"{"code":"10000","msg":"Success","index_trend_results":[{"index_key":"UV","index_name":"访客数","index_desc":"访客数","index_value":"1000","report_date":"2024-01-01","start_date":"2024-01-01","end_date":"2024-01-07"}]}"#,
    r#"{"code":"10000","msg":"Success","portrait_key":"CITY","portrait_name":"常住城市","portrait_desc":"城市分布","coverage":"0.8","report_date":"2024-01-01","data_list":[{"portrait_value":"上海","num":600,"area_code":"310000","city_list":[{"portrait_value":"上海","area_code":"310100","num":600}]}]}"#,
  ]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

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
    .marketing_qipan_tag_query(serde_json::json!({ "tag_code": "TAG_1" }))
    .await
    .unwrap();
  let operation_tag = tag.operation_tag.as_ref().unwrap();
  assert_eq!(operation_tag.operation_option_list[0].option_list[0].text, "高");

  let operation = client
    .marketing_qipan_crowd_operation_create(serde_json::json!({
      "crowd_name": "人群B",
      "operation_pool_list": [{ "tag_code": "TAG_1" }]
    }))
    .await
    .unwrap();
  assert_eq!(operation.crowd_code.as_deref(), Some("CROWD_2"));

  let crowd_tag = client.marketing_qipan_crowd_tag_query().await.unwrap();
  assert_eq!(crowd_tag.select_tag_list[0].tag_name, "消费能力");
  assert_eq!(
    crowd_tag.select_tag_list[0].category_tag_option_list[0].tag_option_list[0].children[0].text,
    "很高"
  );

  let with_tag = client
    .marketing_qipan_crowd_with_tag_create(serde_json::json!({
      "crowd_name": "人群C",
      "apply_channel_list": ["ALIPAY"],
      "select_tag_list": [{ "tag_id": 1, "tag_value_list": ["1"] }]
    }))
    .await
    .unwrap();
  assert_eq!(with_tag.crowd_id.as_deref(), Some("CROWD_3"));

  let estimate = client
    .marketing_qipan_crowd_with_tag_query(serde_json::json!({ "crowd_id": "CROWD_3" }))
    .await
    .unwrap();
  assert_eq!(estimate.count_range.as_deref(), Some("1000-2000"));

  let batch = client
    .marketing_qipan_crowd_batch_query(serde_json::json!({ "page_num": 1, "page_size": 10 }))
    .await
    .unwrap();
  assert_eq!(batch.total_number.as_deref(), Some("1"));
  assert_eq!(batch.crowd_list[0].crowd_code, "CROWD_1");
  assert!(batch.crowd_list[0].processable);

  let crowd = client
    .marketing_qipan_crowd_query(serde_json::json!({ "crowd_code": "CROWD_1" }))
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

  let board = client
    .marketing_qipan_board_query(serde_json::json!({ "scene_code": "OVERVIEW" }))
    .await
    .unwrap();
  assert_eq!(board.index_list[0].index_value, "1000");

  let insight = client
    .marketing_qipan_insight_query(serde_json::json!({
      "scene_code": "OVERVIEW",
      "portrait_keys": ["AGE"]
    }))
    .await
    .unwrap();
  assert_eq!(insight.portrait_data_list[0].data_list[0].value, "18-25");

  let behavior = client
    .marketing_qipan_behavior_query(serde_json::json!({
      "scene_code": "BEHAVIOR",
      "request_params": { "object_type": "SHOP" }
    }))
    .await
    .unwrap();
  assert_eq!(behavior.multi_data_list[0].feature_key, "VISIT");

  let trend = client
    .marketing_qipan_trend_query(serde_json::json!({
      "index_key": "UV",
      "request_params": { "start_date": "2024-01-01", "end_date": "2024-01-07" }
    }))
    .await
    .unwrap();
  assert_eq!(trend.index_trend_results[0].index_key, "UV");
  assert_eq!(trend.index_trend_results[0].end_date, "2024-01-07");

  let city = client
    .marketing_qipan_insight_city_query(serde_json::json!({ "scene_code": "CITY" }))
    .await
    .unwrap();
  assert_eq!(city.portrait_name.as_deref(), Some("常住城市"));
  assert_eq!(city.data_list[0].city_list[0].num, 600);

  let methods: Vec<String> = (0..17).map(|i| method_of(&captured, i)).collect();
  assert_eq!(
    methods,
    vec![
      "alipay.merchant.qipan.crowd.create",
      "alipay.merchant.qipan.crowduser.add",
      "alipay.merchant.qipan.crowduser.delete",
      "alipay.marketing.qipan.tagbase.batchquery",
      "alipay.marketing.qipan.tag.query",
      "alipay.marketing.qipan.crowdoperation.create",
      "alipay.marketing.qipan.crowdtag.query",
      "alipay.marketing.qipan.crowdwithtag.create",
      "alipay.marketing.qipan.crowdwithtag.query",
      "alipay.merchant.qipan.crowd.batchquery",
      "alipay.merchant.qipan.crowd.query",
      "alipay.merchant.qipan.crowd.modify",
      "alipay.merchant.qipan.board.query",
      "alipay.merchant.qipan.insight.query",
      "alipay.merchant.qipan.behavior.query",
      "alipay.merchant.qipan.trend.query",
      "alipay.merchant.qipan.insightcity.query",
    ]
  );
  {
    let captured = captured.lock().unwrap();
    // Methods without a business body must not send biz_content.
    for index in [3, 6] {
      assert!(!captured[index].params.contains_key("biz_content"));
    }
  }
  let biz = biz_of(&captured, 0);
  assert_eq!(biz["crowd_name"], "人群A");
  assert_eq!(biz["user_list"][0]["user_id"], "2088100000000002");
}

#[tokio::test]
async fn face_data_risk_validation() {
  let (state, captured) = state_for(&["{}"]);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  assert!(
    client
      .face_verification_initialize(serde_json::json!({ "outer_order_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .face_verification_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .face_certify_initialize(serde_json::json!({ "outer_order_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(client.face_certify_verify(serde_json::json!({})).await.is_err());
  assert!(client.face_certify_query(serde_json::json!({})).await.is_err());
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
  assert!(client.face_check_query(serde_json::json!({})).await.is_err());
  assert!(
    client
      .ocr_server_detect(serde_json::json!({ "ocr_type": "ID_CARD" }))
      .await
      .is_err()
  );
  assert!(
    client
      .ocr_mobile_initialize(serde_json::json!({ "outer_order_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .ocr_common_detect(serde_json::json!({ "ocr_type": "ID_CARD", "outer_order_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .zoloz_authentication_customer_ftoken_query(serde_json::json!({ "ftoken": "F" }))
      .await
      .is_err()
  );
  assert!(
    client
      .data_bill_ereceipt_apply(serde_json::json!({ "type": "TRADE" }))
      .await
      .is_err()
  );
  assert!(
    client
      .data_bill_ereceipt_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .data_service_ad_conversion_upload(serde_json::json!({ "biz_token": "T" }))
      .await
      .is_err()
  );
  assert!(
    client
      .data_service_ad_reportdata_query(serde_json::json!({ "biz_token": "T" }))
      .await
      .is_err()
  );
  assert!(
    client
      .data_service_ad_promotepage_batchquery(serde_json::json!({ "biz_token": "T" }))
      .await
      .is_err()
  );
  assert!(
    client
      .data_service_ad_promotepage_download(serde_json::json!({ "biz_token": "T" }))
      .await
      .is_err()
  );
  assert!(
    client
      .data_service_xlight_task_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(client.open_fee_adjust_apply(&BTreeMap::new(), &[]).await.is_err());
  assert!(
    client
      .security_risk_complaint_process_finish(serde_json::json!({ "id_list": [1] }))
      .await
      .is_err()
  );
  assert!(
    client
      .security_risk_complaint_file_upload("", b"PNG")
      .await
      .is_err()
  );
  assert!(
    client
      .security_risk_complaint_file_upload("a.png", b"")
      .await
      .is_err()
  );
  assert!(
    client
      .security_risk_complaint_info_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .security_risk_marketing_awarding_query(serde_json::json!({ "role": "MERCHANT" }))
      .await
      .is_err()
  );
  assert!(
    client
      .security_risk_content_sync_detect(serde_json::json!({ "request_id": "R1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .commerce_transport_nfccard_send(serde_json::json!({ "issue_org_no": "ORG" }))
      .await
      .is_err()
  );
  assert!(
    client
      .commerce_air_callcenter_trade_apply(serde_json::json!({ "scene_code": "AIR" }))
      .await
      .is_err()
  );
  assert!(
    client
      .commerce_benefit_apply(serde_json::json!({ "activity_code": "ACT" }))
      .await
      .is_err()
  );
  assert!(
    client
      .commerce_benefit_verify(serde_json::json!({ "activity_code": "ACT" }))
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
      .ant_merchant_shop_consult(serde_json::json!({ "shop_name": "门店" }))
      .await
      .is_err()
  );
  assert!(
    client
      .ant_merchant_order_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .ant_merchant_shop_page_query(serde_json::json!({ "ip_role_id": "2088" }))
      .await
      .is_err()
  );
  assert!(
    client
      .ant_merchant_expand_indirect_image_upload("", "a.png", b"PNG")
      .await
      .is_err()
  );
  assert!(
    client
      .ant_merchant_expand_indirect_image_upload("png", "a.png", b"")
      .await
      .is_err()
  );
  assert!(
    client
      .ant_merchant_expand_shop_receipt_account_save(serde_json::json!({ "shop_id": "SHOP_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .koubei_trade_order_aggregate_consult(serde_json::json!({ "shop_id": "SHOP_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .koubei_trade_order_precreate(serde_json::json!({ "request_id": "REQ_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .koubei_trade_itemorder_buy(serde_json::json!({ "out_order_no": "OUT_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .koubei_trade_order_consult(serde_json::json!({ "request_id": "REQ_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .koubei_trade_itemorder_refund(serde_json::json!({ "order_no": "ORDER_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .koubei_trade_itemorder_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .koubei_trade_ticket_ticketcode_send(serde_json::json!({ "request_id": "REQ_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .koubei_trade_ticket_ticketcode_delay(serde_json::json!({ "request_id": "REQ_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .koubei_trade_ticket_ticketcode_query(serde_json::json!({ "ticket_code": "TICKET_1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .koubei_trade_ticket_ticketcode_cancel(serde_json::json!({ "request_id": "REQ_1" }))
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
  assert!(
    client
      .marketing_qipan_tag_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_qipan_crowd_operation_create(serde_json::json!({ "crowd_name": "人群B" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_qipan_crowd_with_tag_create(serde_json::json!({ "crowd_name": "人群C" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_qipan_crowd_with_tag_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_qipan_crowd_modify(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_qipan_board_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_qipan_behavior_query(serde_json::json!({ "scene_code": "S" }))
      .await
      .is_err()
  );
  assert!(
    client
      .marketing_qipan_trend_query(serde_json::json!({ "index_key": "UV" }))
      .await
      .is_err()
  );

  // Validation errors must not reach the gateway.
  assert!(captured.lock().unwrap().is_empty());
}
