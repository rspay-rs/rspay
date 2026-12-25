//! End-to-end tests for the Alipay subscription (订阅 / Nexus Pay) and industry
//! invoice (支付开票) openapi v2 endpoints.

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
async fn subscription_product_price_customer_flow() {
  let node = r#"{"code":"10000","msg":"Success","product_id":"PROD_1"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let product = client
    .trade_product_create(serde_json::json!({
      "name": "视频会员",
      "description": "每月会员订阅",
      "metadata": "{\"tier\":\"gold\"}"
    }))
    .await
    .unwrap();
  assert_eq!(product.product_id.as_deref(), Some("PROD_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","product_id":"PROD_1"}"#.to_string();
  let modified = client
    .trade_product_modify(serde_json::json!({
      "product_id": "PROD_1",
      "description": "每月会员订阅 v2"
    }))
    .await
    .unwrap();
  assert_eq!(modified.product_id.as_deref(), Some("PROD_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","product_list":[{"id":"PROD_1","name":"视频会员","description":"每月会员订阅","active":true,"default_price_id":"PRICE_1","default_price":{"id":"PRICE_1","active":true,"type":"recurring","unit_amount":1000,"product_id":"PROD_1","recurring":{"interval":"MONTH","interval_count":1,"trial_period_days":7}},"gmt_create":"2024-01-01 12:00:00"}]}"#.to_string();
  let products = client
    .trade_product_query(serde_json::json!({ "product_id": "PROD_1" }))
    .await
    .unwrap();
  assert_eq!(products.product_list.len(), 1);
  let queried = &products.product_list[0];
  assert_eq!(queried.id, "PROD_1");
  assert!(queried.active);
  assert_eq!(queried.default_price.as_ref().unwrap().unit_amount, 1000);
  assert_eq!(
    queried
      .default_price
      .as_ref()
      .unwrap()
      .recurring
      .as_ref()
      .unwrap()
      .interval
      .as_deref(),
    Some("MONTH")
  );
  assert_eq!(
    queried
      .default_price
      .as_ref()
      .unwrap()
      .recurring
      .as_ref()
      .unwrap()
      .trial_period_days,
    Some(7)
  );

  *response_node.lock().unwrap() =
    r#"{"code":"10000","msg":"Success","price_id":"PRICE_1","product_id":"PROD_1"}"#.to_string();
  let price = client
    .trade_price_create(serde_json::json!({
      "product_id": "PROD_1",
      "unit_amount": 1000,
      "type": "recurring",
      "recurring": { "interval": "MONTH", "interval_count": 1, "trial_period_days": 7 }
    }))
    .await
    .unwrap();
  assert_eq!(price.price_id.as_deref(), Some("PRICE_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","id":"PRICE_1","active":true,"product_id":"PROD_1","unit_amount":1000,"type":"recurring","metadata":"{\"plan\":\"monthly\"}","gmt_create":"2024-01-01 12:00:00","product":{"id":"PROD_1","name":"视频会员","active":true},"recurring":{"interval":"MONTH","interval_count":1,"trial_period_days":7}}"#.to_string();
  let price_query = client
    .trade_price_query(serde_json::json!({ "price_id": "PRICE_1" }))
    .await
    .unwrap();
  assert_eq!(price_query.id.as_deref(), Some("PRICE_1"));
  assert_eq!(price_query.unit_amount, Some(1000));
  assert_eq!(price_query.price_type.as_deref(), Some("recurring"));
  assert_eq!(price_query.product.as_ref().unwrap().name, "视频会员");
  assert_eq!(price_query.recurring.as_ref().unwrap().interval_count, Some(1));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","customer_id":"CUST_1"}"#.to_string();
  let customer = client
    .trade_customer_create(serde_json::json!({
      "name": "张三",
      "email": "buyer@example.com",
      "phone": "13800138000"
    }))
    .await
    .unwrap();
  assert_eq!(customer.customer_id.as_deref(), Some("CUST_1"));

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.trade.product.create")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["name"], "视频会员");
  assert_eq!(biz["description"], "每月会员订阅");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.trade.product.modify")
  );
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("alipay.trade.product.query")
  );
  assert_eq!(
    captured[3].get("method").map(String::as_str),
    Some("alipay.trade.price.create")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[3].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["unit_amount"], 1000);
  assert_eq!(biz["recurring"]["interval"], "MONTH");
  assert_eq!(
    captured[4].get("method").map(String::as_str),
    Some("alipay.trade.price.query")
  );
  assert_eq!(
    captured[5].get("method").map(String::as_str),
    Some("alipay.trade.customer.create")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[5].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["name"], "张三");
  assert_eq!(biz["email"], "buyer@example.com");
}

#[tokio::test]
async fn subscription_create_modify_query() {
  let node = r#"{"code":"10000","msg":"Success","pay_amount":1000,"alipay_jump_schema":"alipays://platformapi/startapp?appId=20000067","alipay_schema":"alipays://short","subscription_id":"SUB_1"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let created = client
    .trade_subscription_create(serde_json::json!({
      "customer_id": "CUST_1",
      "items": [{ "price_id": "PRICE_1", "quantity": 1 }],
      "subscribe_title": "视频会员订阅"
    }))
    .await
    .unwrap();
  assert_eq!(created.subscription_id.as_deref(), Some("SUB_1"));
  assert_eq!(created.pay_amount, Some(1000));
  assert_eq!(created.alipay_schema.as_deref(), Some("alipays://short"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","pay_amount":1000,"alipay_jump_schema":"alipays://platformapi/startapp?appId=20000067","alipay_schema":"alipays://short2","subscription_id":"SUB_1"}"#.to_string();
  let modified = client
    .trade_subscription_modify(serde_json::json!({
      "subscription_id": "SUB_1",
      "items": [{ "price_id": "PRICE_2", "quantity": 1 }]
    }))
    .await
    .unwrap();
  assert_eq!(modified.alipay_schema.as_deref(), Some("alipays://short2"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","subscriptions":[{"subscription_id":"SUB_1","customer_id":"CUST_1","subscribe_title":"视频会员订阅","subscription_status":"ACTIVE","current_period_start":"2024-01-01 00:00:00","current_period_end":"2024-02-01 00:00:00","cancel_at_period_end":false,"start_date":"2024-01-01","created":"2024-01-01 12:00:00","items":[{"item_id":"ITEM_1","price_id":"PRICE_1","quantity":1,"created":"2024-01-01 12:00:00","price":{"id":"PRICE_1","active":true,"type":"recurring","unit_amount":1000,"product_id":"PROD_1","recurring":{"interval":"MONTH","interval_count":1}}}]}]}"#.to_string();
  let queried = client
    .trade_subscription_query(serde_json::json!({ "customer_id": "CUST_1" }))
    .await
    .unwrap();
  assert_eq!(queried.subscriptions.len(), 1);
  let sub = &queried.subscriptions[0];
  assert_eq!(sub.subscription_id, "SUB_1");
  assert_eq!(sub.subscription_status, "ACTIVE");
  assert!(!sub.cancel_at_period_end);
  assert_eq!(sub.items[0].price_id, "PRICE_1");
  assert_eq!(sub.items[0].price.as_ref().unwrap().unit_amount, 1000);

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.trade.subscription.create")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["customer_id"], "CUST_1");
  assert_eq!(biz["items"][0]["price_id"], "PRICE_1");
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.trade.subscription.modify")
  );
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("alipay.trade.subscription.query")
  );
}

#[tokio::test]
async fn subscription_validation() {
  let node = r#"{"code":"10000","msg":"Success"}"#;
  let (state, _captured) = state_for(node);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  assert!(
    client
      .trade_product_create(serde_json::json!({ "name": "x" }))
      .await
      .is_err()
  );
  assert!(client.trade_product_modify(serde_json::json!({})).await.is_err());
  assert!(client.trade_price_create(serde_json::json!({})).await.is_err());
  assert!(client.trade_price_query(serde_json::json!({})).await.is_err());
  assert!(client.trade_customer_create(serde_json::json!({})).await.is_err());
  assert!(
    client
      .trade_subscription_create(serde_json::json!({ "customer_id": "C1" }))
      .await
      .is_err()
  );
  assert!(
    client
      .trade_subscription_modify(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .trade_subscription_query(serde_json::json!({}))
      .await
      .is_err()
  );
}

#[tokio::test]
async fn industry_invoice_apply_query_company_and_retry() {
  let node = r#"{"code":"10000","msg":"Success","invoice_apply_id":"APPLY_1"}"#;
  let (state, captured) = state_for(node);
  let response_node = state.response_node.clone();
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  let created = client
    .industry_invoice_apply_create(serde_json::json!({
      "outer_apply_id": "OUTER_1",
      "product_id": "PROD_1",
      "invoice_type": "BLUE",
      "invoice_kind": "ALL_ELECTRONIC_GENERAL",
      "tax_no": "91440300MA5XXXXX",
      "trade_list": [{ "trade_no": "2024010122001", "channel_type": "ALIPAY" }],
      "buyer_name": "测试公司",
      "buyer_tax_no": "91440300MA5XXXXX",
      "show_seller_bank_info": true
    }))
    .await
    .unwrap();
  assert_eq!(created.invoice_apply_id.as_deref(), Some("APPLY_1"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","invoice_apply_id":"APPLY_1","outer_apply_id":"OUTER_1","trade_list":[{"channel_type":"ALIPAY","trade_no":"2024010122001"}],"tax_no":"91440300MA5XXXXX","product_id":"PROD_1","buyer_name":"测试公司","buyer_tax_no":"91440300MA5XXXXX","seller_name":"测试商户","seller_tax_no":"91440300MA5YYYYY","invoice_type":"BLUE","invoice_no":"12345678","invoice_date":"2024-01-02","invoice_kind":"ALL_ELECTRONIC_GENERAL","invoice_status":"SUCCESS","pdf_file_url":"https://example.com/invoice.pdf","invoice_amount_without_tax":"943.40","invoice_tax_amount":"56.60","invoice_amount":"1000.00","remark":"备注","invoice_item_list":[{"serial_no":1,"item_code":"ITEM_1","tax_code":"3040201010000000000","item_category_name":"信息技术服务","item_name":"服务费","item_spec":"","item_unit":"次","item_num":"1","item_amount":"943.40","item_tax_rate":"0.06","item_tax_amount":"56.60"}]}"#.to_string();
  let queried = client
    .industry_invoice_apply_query(serde_json::json!({
      "tax_no": "91440300MA5XXXXX",
      "product_id": "PROD_1",
      "outer_apply_id": "OUTER_1"
    }))
    .await
    .unwrap();
  assert_eq!(queried.invoice_apply_id.as_deref(), Some("APPLY_1"));
  assert_eq!(queried.invoice_no.as_deref(), Some("12345678"));
  assert_eq!(queried.invoice_status.as_deref(), Some("SUCCESS"));
  assert_eq!(queried.invoice_amount.as_deref(), Some("1000.00"));
  assert_eq!(
    queried.pdf_file_url.as_deref(),
    Some("https://example.com/invoice.pdf")
  );
  assert_eq!(queried.invoice_item_list.len(), 1);
  assert_eq!(queried.invoice_item_list[0].item_name, "服务费");
  assert_eq!(queried.trade_list[0].trade_no.as_deref(), Some("2024010122001"));

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success","tax_no":"91440300MA5XXXXX","company_name":"测试公司","invoice_clerk":{"clerk_cert_no":"440300199001010000","clerk_name":"张三","clerk_no":"CLERK_1"},"company_product_info_list":[{"product_id":"PROD_1","product_name":"支付开票","company_product_config":[{"config_key":"tax_rate","config_value":"0.06"}]}]}"#.to_string();
  let company = client
    .industry_invoice_company_query(serde_json::json!({ "tax_no": "91440300MA5XXXXX" }))
    .await
    .unwrap();
  assert_eq!(company.company_name.as_deref(), Some("测试公司"));
  assert_eq!(company.invoice_clerk.as_ref().unwrap().clerk_name, "张三");
  assert_eq!(company.company_product_info_list[0].product_id, "PROD_1");
  assert_eq!(
    company.company_product_info_list[0].company_product_config[0].config_key,
    "tax_rate"
  );

  *response_node.lock().unwrap() = r#"{"code":"10000","msg":"Success"}"#.to_string();
  let retried = client
    .industry_invoice_apply_retry(serde_json::json!({
      "invoice_apply_id": "APPLY_1",
      "product_id": "PROD_1",
      "tax_no": "91440300MA5XXXXX"
    }))
    .await
    .unwrap();
  assert_eq!(retried.code, "10000");

  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].get("method").map(String::as_str),
    Some("alipay.commerce.ec.industryinvoice.invoiceapply.create")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[0].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["outer_apply_id"], "OUTER_1");
  assert_eq!(biz["invoice_kind"], "ALL_ELECTRONIC_GENERAL");
  assert_eq!(biz["show_seller_bank_info"], true);
  assert_eq!(
    captured[1].get("method").map(String::as_str),
    Some("alipay.commerce.ec.industryinvoice.invoiceapply.query")
  );
  let biz: serde_json::Value = serde_json::from_str(captured[1].get("biz_content").unwrap()).unwrap();
  assert_eq!(biz["outer_apply_id"], "OUTER_1");
  assert_eq!(
    captured[2].get("method").map(String::as_str),
    Some("alipay.commerce.ec.industryinvoice.company.query")
  );
  assert_eq!(
    captured[3].get("method").map(String::as_str),
    Some("alipay.commerce.ec.industryinvoice.invoiceapply.retry")
  );
}

#[tokio::test]
async fn industry_invoice_validation() {
  let node = r#"{"code":"10000","msg":"Success"}"#;
  let (state, _captured) = state_for(node);
  let gateway = spawn_mock(state).await;
  let client = client_for(&gateway);

  // product_id and product_code must choose one.
  assert!(
    client
      .industry_invoice_apply_create(serde_json::json!({
        "outer_apply_id": "OUTER_1",
        "invoice_type": "BLUE",
        "invoice_kind": "ALL_ELECTRONIC_GENERAL",
        "tax_no": "TAX",
        "trade_list": [{ "trade_no": "T1" }],
        "buyer_name": "测试公司",
        "show_seller_bank_info": true
      }))
      .await
      .is_err()
  );
  // RED invoice requires red reason and related blue invoice no.
  assert!(
    client
      .industry_invoice_apply_create(serde_json::json!({
        "outer_apply_id": "OUTER_1",
        "product_id": "PROD_1",
        "invoice_type": "RED",
        "invoice_kind": "ALL_ELECTRONIC_GENERAL",
        "tax_no": "TAX",
        "trade_list": [{ "trade_no": "T1" }],
        "buyer_name": "测试公司",
        "show_seller_bank_info": true
      }))
      .await
      .is_err()
  );
  // query must choose one of invoice_apply_id / outer_apply_id.
  assert!(
    client
      .industry_invoice_apply_query(serde_json::json!({
        "tax_no": "TAX",
        "product_id": "PROD_1"
      }))
      .await
      .is_err()
  );
  assert!(
    client
      .industry_invoice_company_query(serde_json::json!({}))
      .await
      .is_err()
  );
  assert!(
    client
      .industry_invoice_apply_retry(serde_json::json!({ "invoice_apply_id": "A1" }))
      .await
      .is_err()
  );
}
