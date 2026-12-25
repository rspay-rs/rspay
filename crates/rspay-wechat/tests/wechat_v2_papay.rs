//! End-to-end tests for WeChat Pay v2 customs declaration, papay (代扣) and
//! Open Platform OAuth2 helpers against a local mock server.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::Error;
use rspay_wechat::v2::{
  CustomsDeclareOrderRequest, CustomsDeclareQueryRequest, CustomsRedeclareRequest, EntrustApplyPayRequest,
  EntrustDeleteRequest, EntrustPayingRequest, EntrustQueryRequest, EntrustRequest, SignType,
  WechatOauth2Client, WechatV2Client, WechatV2Config, parse_xml, sign_params, to_xml, verify_params,
};

const APP_ID: &str = "wx1234567890abcdef";
const MCH_ID: &str = "1900000001";
const API_KEY: &str = "0123456789ABCDEF0123456789ABCDEF";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  method: String,
  path: String,
  query: BTreeMap<String, String>,
  fields: BTreeMap<String, String>,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  response_body: Arc<Mutex<String>>,
  content_type: Arc<Mutex<String>>,
}

async fn mock_server(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let method = req.method().clone();
  let uri = req.uri().clone();
  let body = req.bytes().await.unwrap();
  let query: BTreeMap<String, String> = uri
    .query()
    .map(|q| form_urlencoded::parse(q.as_bytes()).into_owned().collect())
    .unwrap_or_default();
  let content_type = state.content_type.lock().unwrap().clone();
  let fields = if body.is_empty() || content_type.contains("json") {
    BTreeMap::new()
  } else {
    let text = String::from_utf8_lossy(&body).into_owned();
    let fields = parse_xml(&text).expect("request body must be XML");
    let sign_type = match fields.get("sign_type").map(String::as_str) {
      Some("HMAC-SHA256") => SignType::HmacSha256,
      Some("MD5") | None => SignType::Md5,
      Some(other) => panic!("unexpected sign_type {other}"),
    };
    verify_params(&fields, API_KEY, sign_type).expect("request signature must verify");
    fields
  };
  state.captured.lock().unwrap().push(CapturedRequest {
    method: method.as_str().to_string(),
    path: uri.path().to_string(),
    query,
    fields,
  });
  let response_body = state.response_body.lock().unwrap().clone();
  let body = if content_type.contains("json") {
    response_body
  } else {
    let mut map = parse_xml(&response_body).unwrap_or_default();
    if map.contains_key("return_code") && !map.contains_key("sign") {
      let sign_type = if map.get("sign_type").map(String::as_str) == Some("HMAC-SHA256") {
        SignType::HmacSha256
      } else {
        SignType::Md5
      };
      map
        .entry("sign_type".to_string())
        .or_insert_with(|| sign_type.as_str().to_string());
      let sign = sign_params(&map, sign_type, API_KEY).unwrap();
      map.insert("sign".to_string(), sign);
      to_xml(&map)
    } else {
      response_body
    }
  };
  Response::builder()
    .status(StatusCode::OK)
    .header_str("content-type", &content_type)
    .body(desirable::Body::from(body))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_server);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
}

fn mock_state(response: &str) -> (MockState, Captured) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let state = MockState {
    captured: captured.clone(),
    response_body: Arc::new(Mutex::new(response.to_string())),
    content_type: Arc::new(Mutex::new("text/xml".to_string())),
  };
  (state, captured)
}

fn client_for(base_url: &str) -> WechatV2Client {
  let config = WechatV2Config::new(APP_ID, MCH_ID, API_KEY)
    .unwrap()
    .base_url(base_url);
  WechatV2Client::new(config).unwrap()
}

#[tokio::test]
async fn customs_declare_query_and_redeclare() {
  let response = r"<xml>
<return_code><![CDATA[SUCCESS]]></return_code>
<return_msg><![CDATA[OK]]></return_msg>
<appid><![CDATA[wx1234567890abcdef]]></appid>
<mch_id><![CDATA[1900000001]]></mch_id>
<result_code><![CDATA[SUCCESS]]></result_code>
<state><![CDATA[SUCCESS]]></state>
<transaction_id><![CDATA[4200000001202401010000000001]]></transaction_id>
<out_trade_no><![CDATA[ORDER_1]]></out_trade_no>
<sub_order_no><![CDATA[SUB_1]]></sub_order_no>
<sub_order_id><![CDATA[WXSUB_1]]></sub_order_id>
<modify_time><![CDATA[20240101120000]]></modify_time>
<cert_check_result><![CDATA[SAME]]></cert_check_result>
<verify_department><![CDATA[GUANGZHOU_ZS]]></verify_department>
<verify_department_trade_id><![CDATA[VT_1]]></verify_department_trade_id>
</xml>";
  let (state, captured) = mock_state(response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let declare = client
    .customs_declare_order(&CustomsDeclareOrderRequest {
      out_trade_no: "ORDER_1".into(),
      transaction_id: "4200000001202401010000000001".into(),
      customs: "GUANGZHOU_ZS".into(),
      mch_customs_no: "CUSTOMS_MCH".into(),
      duty: Some("USER".into()),
      sub_order_no: Some("SUB_1".into()),
      order_fee: Some(100),
      fee_type: Some("CNY".into()),
      ..CustomsDeclareOrderRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(declare.state, "SUCCESS");
  assert_eq!(declare.sub_order_id, "WXSUB_1");
  assert_eq!(declare.verify_department, "GUANGZHOU_ZS");

  let redeclare = client
    .customs_redeclare_order(&CustomsRedeclareRequest {
      customs: "GUANGZHOU_ZS".into(),
      mch_customs_no: "CUSTOMS_MCH".into(),
      out_trade_no: Some("ORDER_1".into()),
      ..CustomsRedeclareRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(redeclare.state, "SUCCESS");

  // Query response with indexed sub-order fields.
  let query_response = r"<xml>
<return_code><![CDATA[SUCCESS]]></return_code>
<result_code><![CDATA[SUCCESS]]></result_code>
<appid><![CDATA[wx1234567890abcdef]]></appid>
<mch_id><![CDATA[1900000001]]></mch_id>
<transaction_id><![CDATA[4200000001202401010000000001]]></transaction_id>
<count><![CDATA[2]]></count>
<sub_order_no_0><![CDATA[SUB_1]]></sub_order_no_0>
<sub_order_id_0><![CDATA[WXSUB_1]]></sub_order_id_0>
<mch_customs_no_0><![CDATA[CUSTOMS_MCH]]></mch_customs_no_0>
<customs_0><![CDATA[GUANGZHOU_ZS]]></customs_0>
<order_fee_0><![CDATA[100]]></order_fee_0>
<state_0><![CDATA[SUCCESS]]></state_0>
<explanation_0><![CDATA[ok]]></explanation_0>
<sub_order_no_1><![CDATA[SUB_2]]></sub_order_no_1>
<customs_1><![CDATA[GUANGZHOU_ZS]]></customs_1>
<order_fee_1><![CDATA[50]]></order_fee_1>
<state_1><![CDATA[FAIL]]></state_1>
</xml>";
  let (state, captured_query) = mock_state(query_response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let query = client
    .customs_declare_query(&CustomsDeclareQueryRequest {
      customs: "GUANGZHOU_ZS".into(),
      out_trade_no: Some("ORDER_1".into()),
      ..CustomsDeclareQueryRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(query.count, "2");
  assert_eq!(query.sub_orders.len(), 2);
  assert_eq!(query.sub_orders[0].sub_order_no, "SUB_1");
  assert_eq!(query.sub_orders[0].state, "SUCCESS");
  assert_eq!(query.sub_orders[1].state, "FAIL");
  assert_eq!(query.sub_orders[1].order_fee, "50");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/cgi-bin/mch/customs/customdeclareorder");
  // Customs requests do not carry nonce_str.
  assert!(!captured[0].fields.contains_key("nonce_str"));
  assert_eq!(
    captured[0].fields.get("customs").map(String::as_str),
    Some("GUANGZHOU_ZS")
  );
  assert_eq!(
    captured[0].fields.get("order_fee").map(String::as_str),
    Some("100")
  );
  assert_eq!(captured[1].path, "/cgi-bin/mch/newcustoms/customdeclareredeclare");
  assert!(!captured[1].fields.contains_key("nonce_str"));

  let captured_query = captured_query.lock().unwrap();
  assert_eq!(captured_query[0].path, "/cgi-bin/mch/customs/customdeclarequery");
  assert!(!captured_query[0].fields.contains_key("nonce_str"));
  assert_eq!(
    captured_query[0].fields.get("out_trade_no").map(String::as_str),
    Some("ORDER_1")
  );
}

#[tokio::test]
async fn customs_validation() {
  let (state, _captured) = mock_state("<xml><return_code>SUCCESS</return_code></xml>");
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  assert!(
    client
      .customs_declare_order(&CustomsDeclareOrderRequest {
        out_trade_no: String::new(),
        transaction_id: "TX".into(),
        customs: "GUANGZHOU_ZS".into(),
        mch_customs_no: "CUSTOMS_MCH".into(),
        ..CustomsDeclareOrderRequest::default()
      })
      .await
      .is_err()
  );
  assert!(
    client
      .customs_declare_query(&CustomsDeclareQueryRequest {
        customs: "GUANGZHOU_ZS".into(),
        ..CustomsDeclareQueryRequest::default()
      })
      .await
      .is_err()
  );
}

fn entrust_request() -> EntrustRequest {
  EntrustRequest {
    plan_id: "12535".into(),
    contract_code: "100000".into(),
    request_serial: "1000".into(),
    contract_display_account: "微信代扣".into(),
    notify_url: "https://merchant.example.com/papay/notify".into(),
    version: "1.0".into(),
    timestamp: 1_700_000_000,
    clientip: None,
    openid: None,
    extra: BTreeMap::new(),
  }
}

#[test]
fn entrust_public_url_is_md5_signed() {
  let client = client_for("https://api.mch.weixin.qq.com");
  let url = client.entrust_public_url(&entrust_request()).unwrap();
  let (base, query) = url.split_once('?').unwrap();
  assert_eq!(base, "https://api.mch.weixin.qq.com/papay/entrustweb");
  let params: BTreeMap<String, String> = form_urlencoded::parse(query.as_bytes()).into_owned().collect();
  assert_eq!(params.get("appid").map(String::as_str), Some(APP_ID));
  assert_eq!(params.get("mch_id").map(String::as_str), Some(MCH_ID));
  assert_eq!(params.get("plan_id").map(String::as_str), Some("12535"));
  assert_eq!(params.get("version").map(String::as_str), Some("1.0"));
  assert_eq!(params.get("timestamp").map(String::as_str), Some("1700000000"));
  assert!(!params.contains_key("nonce_str"));
  assert!(!params.contains_key("sign_type"));
  verify_params(&params, API_KEY, SignType::Md5).unwrap();
}

#[tokio::test]
async fn entrust_app_pre_and_h5_signing() {
  let pre_response = r"<xml>
<return_code><![CDATA[SUCCESS]]></return_code>
<result_code><![CDATA[SUCCESS]]></result_code>
<appid><![CDATA[wx1234567890abcdef]]></appid>
<mch_id><![CDATA[1900000001]]></mch_id>
<nonce_str><![CDATA[respnonce]]></nonce_str>
<pre_entrustweb_id><![CDATA[PRE-1]]></pre_entrustweb_id>
<miniprogram_username><![CDATA[gh_abc]]></miniprogram_username>
<miniprogram_path><![CDATA[pages/papay/index]]></miniprogram_path>
</xml>";
  let (state, captured) = mock_state(pre_response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let pre = client.entrust_app_pre(&entrust_request()).await.unwrap();
  assert_eq!(pre.pre_entrustweb_id, "PRE-1");
  assert_eq!(pre.miniprogram_username, "gh_abc");

  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[0].method, "POST");
    assert_eq!(captured[0].path, "/papay/preentrustweb");
    assert!(!captured[0].fields.contains_key("nonce_str"));
    assert_eq!(
      captured[0]
        .fields
        .get("contract_display_account")
        .map(String::as_str),
      Some("微信代扣")
    );
  }

  // H5 pure signing is a signed GET with HMAC-SHA256.
  let h5_response = r"<xml>
<return_code><![CDATA[SUCCESS]]></return_code>
<result_code><![CDATA[SUCCESS]]></result_code>
<result_msg><![CDATA[ok]]></result_msg>
<redirect_url><![CDATA[https://pay.weixin.qq.com/h5entrust?token=abc]]></redirect_url>
</xml>";
  let (state, captured) = mock_state(h5_response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let mut request = entrust_request();
  request.clientip = Some("127.0.0.1".into());
  let h5 = client.entrust_h5(&request).await.unwrap();
  assert_eq!(h5.redirect_url, "https://pay.weixin.qq.com/h5entrust?token=abc");
  assert_eq!(h5.result_code, "SUCCESS");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "GET");
  assert_eq!(captured[0].path, "/papay/h5entrustweb");
  let query = &captured[0].query;
  assert!(!query.contains_key("nonce_str"));
  assert_eq!(query.get("sign_type").map(String::as_str), Some("HMAC-SHA256"));
  assert_eq!(query.get("clientip").map(String::as_str), Some("127.0.0.1"));
  verify_params(query, API_KEY, SignType::HmacSha256).unwrap();
}

#[tokio::test]
async fn entrust_h5_requires_clientip() {
  let (state, _captured) = mock_state("<xml><return_code>SUCCESS</return_code></xml>");
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let err = client.entrust_h5(&entrust_request()).await.unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)), "got {err:?}");
}

#[tokio::test]
async fn entrust_paying_apply_delete_query() {
  let paying_response = r"<xml>
<return_code><![CDATA[SUCCESS]]></return_code>
<result_code><![CDATA[SUCCESS]]></result_code>
<appid><![CDATA[wx1234567890abcdef]]></appid>
<mch_id><![CDATA[1900000001]]></mch_id>
<nonce_str><![CDATA[respnonce]]></nonce_str>
<contract_result_code><![CDATA[0]]></contract_result_code>
<prepay_id><![CDATA[wx_prepay_1]]></prepay_id>
<trade_type><![CDATA[JSAPI]]></trade_type>
<plan_id><![CDATA[12535]]></plan_id>
<request_serial><![CDATA[1000]]></request_serial>
<contract_code><![CDATA[100000]]></contract_code>
<contract_display_account><![CDATA[微信代扣]]></contract_display_account>
<out_trade_no><![CDATA[ORDER_P1]]></out_trade_no>
</xml>";
  let (state, captured) = mock_state(paying_response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let paying = client
    .entrust_paying(&EntrustPayingRequest {
      contract_mchid: MCH_ID.into(),
      contract_appid: APP_ID.into(),
      out_trade_no: "ORDER_P1".into(),
      body: "测试签约".into(),
      total_fee: 1,
      spbill_create_ip: "127.0.0.1".into(),
      trade_type: "JSAPI".into(),
      plan_id: "12535".into(),
      contract_code: "100000".into(),
      request_serial: "1000".into(),
      contract_display_account: "微信代扣".into(),
      notify_url: "https://merchant.example.com/pay/notify".into(),
      contract_notify_url: "https://merchant.example.com/papay/notify".into(),
      openid: Some("o_openid_1".into()),
      ..EntrustPayingRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(paying.contract_result_code, "0");
  assert_eq!(paying.prepay_id, "wx_prepay_1");
  assert_eq!(paying.out_trade_no, "ORDER_P1");

  let apply_response = r"<xml>
<return_code><![CDATA[SUCCESS]]></return_code>
<result_code><![CDATA[SUCCESS]]></result_code>
<appid><![CDATA[wx1234567890abcdef]]></appid>
<mch_id><![CDATA[1900000001]]></mch_id>
<nonce_str><![CDATA[respnonce]]></nonce_str>
</xml>";
  let (state, captured_apply) = mock_state(apply_response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let apply = client
    .entrust_apply_pay(&EntrustApplyPayRequest {
      body: "每月会员费".into(),
      out_trade_no: "ORDER_P2".into(),
      total_fee: 990,
      notify_url: "https://merchant.example.com/pay/notify".into(),
      trade_type: "PAP".into(),
      contract_id: "WXCONTRACT_1".into(),
      fee_type: Some("CNY".into()),
      ..EntrustApplyPayRequest::default()
    })
    .await
    .unwrap();
  assert!(apply.common.is_business_success());

  let delete_response = r"<xml>
<return_code><![CDATA[SUCCESS]]></return_code>
<result_code><![CDATA[SUCCESS]]></result_code>
<appid><![CDATA[wx1234567890abcdef]]></appid>
<mch_id><![CDATA[1900000001]]></mch_id>
<plan_id><![CDATA[12535]]></plan_id>
<contract_id><![CDATA[WXCONTRACT_1]]></contract_id>
<contract_code><![CDATA[100000]]></contract_code>
</xml>";
  let (state, captured_delete) = mock_state(delete_response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let deleted = client
    .entrust_delete(&EntrustDeleteRequest {
      contract_id: Some("WXCONTRACT_1".into()),
      contract_termination_remark: "用户解约".into(),
      version: "1.0".into(),
      ..EntrustDeleteRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(deleted.contract_id, "WXCONTRACT_1");
  assert_eq!(deleted.plan_id, "12535");

  let query_response = r"<xml>
<return_code><![CDATA[SUCCESS]]></return_code>
<result_code><![CDATA[SUCCESS]]></result_code>
<appid><![CDATA[wx1234567890abcdef]]></appid>
<mch_id><![CDATA[1900000001]]></mch_id>
<request_serial><![CDATA[1000]]></request_serial>
<plan_id><![CDATA[12535]]></plan_id>
<contract_id><![CDATA[WXCONTRACT_1]]></contract_id>
<contract_code><![CDATA[100000]]></contract_code>
<contract_display_account><![CDATA[微信代扣]]></contract_display_account>
<contract_state><![CDATA[0]]></contract_state>
<contract_signed_time><![CDATA[20240101120000]]></contract_signed_time>
<contract_expired_time><![CDATA[20250101120000]]></contract_expired_time>
<openid><![CDATA[o_openid_1]]></openid>
</xml>";
  let (state, captured_query) = mock_state(query_response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);
  let queried = client
    .entrust_query(&EntrustQueryRequest {
      contract_id: Some("WXCONTRACT_1".into()),
      version: "1.0".into(),
      ..EntrustQueryRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(queried.contract_state, "0");
  assert_eq!(queried.contract_id, "WXCONTRACT_1");
  assert_eq!(queried.openid, "o_openid_1");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/pay/contractorder");
  // contractorder carries nonce_str.
  assert!(captured[0].fields.contains_key("nonce_str"));
  assert_eq!(
    captured[0].fields.get("contract_mchid").map(String::as_str),
    Some(MCH_ID)
  );
  assert_eq!(
    captured[0].fields.get("openid").map(String::as_str),
    Some("o_openid_1")
  );

  let captured_apply = captured_apply.lock().unwrap();
  assert_eq!(captured_apply[0].path, "/pay/pappayapply");
  assert!(captured_apply[0].fields.contains_key("nonce_str"));
  assert_eq!(
    captured_apply[0].fields.get("trade_type").map(String::as_str),
    Some("PAP")
  );
  assert_eq!(
    captured_apply[0].fields.get("contract_id").map(String::as_str),
    Some("WXCONTRACT_1")
  );

  let captured_delete = captured_delete.lock().unwrap();
  assert_eq!(captured_delete[0].path, "/papay/deletecontract");
  assert!(!captured_delete[0].fields.contains_key("nonce_str"));
  assert_eq!(
    captured_delete[0]
      .fields
      .get("contract_termination_remark")
      .map(String::as_str),
    Some("用户解约")
  );

  let captured_query = captured_query.lock().unwrap();
  assert_eq!(captured_query[0].path, "/papay/querycontract");
  assert!(!captured_query[0].fields.contains_key("nonce_str"));
  assert_eq!(
    captured_query[0].fields.get("version").map(String::as_str),
    Some("1.0")
  );
}

#[tokio::test]
async fn entrust_validation() {
  let (state, _captured) = mock_state("<xml><return_code>SUCCESS</return_code></xml>");
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let mut invalid = entrust_request();
  invalid.plan_id.clear();
  assert!(client.entrust_public_url(&invalid).is_err());
  assert!(client.entrust_app_pre(&invalid).await.is_err());

  assert!(
    client
      .entrust_apply_pay(&EntrustApplyPayRequest {
        body: "x".into(),
        out_trade_no: "ORDER".into(),
        total_fee: 1,
        notify_url: "https://example.com/notify".into(),
        trade_type: "PAP".into(),
        contract_id: String::new(),
        ..EntrustApplyPayRequest::default()
      })
      .await
      .is_err()
  );
  assert!(
    client
      .entrust_delete(&EntrustDeleteRequest {
        contract_id: Some("C1".into()),
        contract_termination_remark: String::new(),
        version: "1.0".into(),
        ..EntrustDeleteRequest::default()
      })
      .await
      .is_err()
  );
  assert!(
    client
      .entrust_query(&EntrustQueryRequest {
        contract_code: Some("100000".into()),
        version: "1.0".into(),
        ..EntrustQueryRequest::default()
      })
      .await
      .is_err()
  );
}

type JsonCaptured = Arc<Mutex<Vec<(String, BTreeMap<String, String>)>>>;

async fn spawn_json_mock(response: &str) -> (String, JsonCaptured) {
  let captured: JsonCaptured = Arc::new(Mutex::new(Vec::new()));
  let captured_clone = captured.clone();
  let response = response.to_string();
  let mut app = Router::new();
  app.fallback(move |req: Request| {
    let captured = captured_clone.clone();
    let response = response.clone();
    async move {
      let uri = req.uri().clone();
      let query: BTreeMap<String, String> = uri
        .query()
        .map(|q| form_urlencoded::parse(q.as_bytes()).into_owned().collect())
        .unwrap_or_default();
      captured.lock().unwrap().push((uri.path().to_string(), query));
      Response::builder()
        .status(StatusCode::OK)
        .header_str("content-type", "application/json")
        .body(desirable::Body::from(response))
        .unwrap()
    }
  });
  let server = TestServer::spawn(app).await;
  (format!("http://{}", server.addr()), captured)
}

#[tokio::test]
async fn oauth2_access_token_refresh_check_and_user_info() {
  let token_json = r#"{"access_token":"ACCESS-1","expires_in":7200,"refresh_token":"REFRESH-1","openid":"o_openid_1","scope":"snsapi_login","unionid":"u_union_1"}"#;
  let (base, captured) = spawn_json_mock(token_json).await;
  let client = WechatOauth2Client::new(APP_ID, "APP_SECRET")
    .unwrap()
    .base_url(&base);
  let token = client.access_token("CODE-1").await.unwrap();
  assert_eq!(token.access_token, "ACCESS-1");
  assert_eq!(token.refresh_token, "REFRESH-1");
  assert_eq!(token.unionid, "u_union_1");

  let refreshed = client.refresh_token("REFRESH-1").await.unwrap();
  assert_eq!(refreshed.access_token, "ACCESS-1");

  let (base, captured_check) = spawn_json_mock(r#"{"errcode":0,"errmsg":"ok"}"#).await;
  let client = WechatOauth2Client::new(APP_ID, "APP_SECRET")
    .unwrap()
    .base_url(&base);
  let check = client.check_access_token("ACCESS-1", "o_openid_1").await.unwrap();
  assert!(check.is_valid());

  let user_json = r#"{"openid":"o_openid_1","nickname":"微信用户","sex":1,"city":"Guangzhou","province":"Guangdong","country":"CN","headimgurl":"https://wx.qlogo.cn/head","privilege":["chinaunicom"],"unionid":"u_union_1"}"#;
  let (base, captured_user) = spawn_json_mock(user_json).await;
  let client = WechatOauth2Client::new(APP_ID, "APP_SECRET")
    .unwrap()
    .base_url(&base);
  let user = client
    .user_info("ACCESS-1", "o_openid_1", Some("zh_CN"))
    .await
    .unwrap();
  assert_eq!(user.nickname, "微信用户");
  assert_eq!(user.sex, 1);
  assert_eq!(user.privilege, vec!["chinaunicom".to_string()]);

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].0, "/sns/oauth2/access_token");
  assert_eq!(captured[0].1.get("appid").map(String::as_str), Some(APP_ID));
  assert_eq!(
    captured[0].1.get("secret").map(String::as_str),
    Some("APP_SECRET")
  );
  assert_eq!(captured[0].1.get("code").map(String::as_str), Some("CODE-1"));
  assert_eq!(
    captured[0].1.get("grant_type").map(String::as_str),
    Some("authorization_code")
  );
  assert_eq!(captured[1].0, "/sns/oauth2/refresh_token");
  assert_eq!(
    captured[1].1.get("grant_type").map(String::as_str),
    Some("refresh_token")
  );
  assert_eq!(
    captured[1].1.get("refresh_token").map(String::as_str),
    Some("REFRESH-1")
  );

  let captured_check = captured_check.lock().unwrap();
  assert_eq!(captured_check[0].0, "/sns/auth");
  assert_eq!(
    captured_check[0].1.get("access_token").map(String::as_str),
    Some("ACCESS-1")
  );
  assert_eq!(
    captured_check[0].1.get("openid").map(String::as_str),
    Some("o_openid_1")
  );

  let captured_user = captured_user.lock().unwrap();
  assert_eq!(captured_user[0].0, "/sns/userinfo");
  assert_eq!(captured_user[0].1.get("lang").map(String::as_str), Some("zh_CN"));
}

#[tokio::test]
async fn oauth2_error_codes_are_mapped_to_channel_errors() {
  let (base, _captured) = spawn_json_mock(r#"{"errcode":40029,"errmsg":"invalid code, rid: 123"}"#).await;
  let client = WechatOauth2Client::new(APP_ID, "APP_SECRET")
    .unwrap()
    .base_url(&base);
  let err = client.access_token("BAD-CODE").await.unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "40029");
  assert!(channel.message.contains("invalid code"));

  let (base, _captured) = spawn_json_mock(r#"{"errcode":40001,"errmsg":"invalid credential"}"#).await;
  let client = WechatOauth2Client::new(APP_ID, "APP_SECRET")
    .unwrap()
    .base_url(&base);
  let err = client.check_access_token("BAD", "o_openid_1").await.unwrap_err();
  assert!(err.as_channel_error().is_some());
}

#[test]
fn oauth2_client_validates_config_and_params() {
  assert!(WechatOauth2Client::new("", "secret").is_err());
  assert!(WechatOauth2Client::new("appid", " ").is_err());
  let client = WechatOauth2Client::new(APP_ID, "APP_SECRET").unwrap();
  assert_eq!(client.base_url_value(), "https://api.weixin.qq.com");
}
