//! End-to-end tests for Stripe Payment Links, Payment Methods and the Billing
//! Portal against a local mock Stripe REST API.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::Error;
use rspay_stripe::{StripeClient, StripeConfig};

const SECRET_KEY: &str = "sk_test_51H8testsecretkey";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;
type Responses = Arc<Mutex<Vec<(u16, String)>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  method: String,
  path: String,
  idempotency_key: Option<String>,
  body: String,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  responses: Responses,
}

async fn mock_api(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let method = req.method().clone();
  let uri = req.uri().clone();
  let headers = req.hyper().headers().clone();
  let body = req.bytes().await.unwrap();
  let path = uri
    .path_and_query()
    .map_or_else(|| uri.path().to_string(), |pq| pq.as_str().to_string());
  state.captured.lock().unwrap().push(CapturedRequest {
    method: method.as_str().to_string(),
    path,
    idempotency_key: headers
      .get("idempotency-key")
      .and_then(|value| value.to_str().ok())
      .map(str::to_string),
    body: String::from_utf8_lossy(&body).into_owned(),
  });
  let (status, body) = {
    let mut responses = state.responses.lock().unwrap();
    if responses.len() > 1 {
      responses.remove(0)
    } else {
      responses.first().cloned().unwrap_or((200, "{}".to_string()))
    }
  };
  Response::builder()
    .status(StatusCode::from_u16(status).unwrap())
    .header_str("content-type", "application/json")
    .body(desirable::Body::from(body))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_api);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
}

fn setup(responses: Vec<(u16, &str)>) -> (MockState, Captured, Responses) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let responses: Responses = Arc::new(Mutex::new(
    responses
      .into_iter()
      .map(|(status, body)| (status, body.to_string()))
      .collect(),
  ));
  let state = MockState {
    captured: captured.clone(),
    responses: responses.clone(),
  };
  (state, captured, responses)
}

fn client_for(base_url: &str) -> StripeClient {
  StripeClient::new(StripeConfig::new(SECRET_KEY).unwrap().base_url(base_url)).unwrap()
}

fn form_fields(body: &str) -> HashMap<String, String> {
  form_urlencoded::parse(body.as_bytes())
    .map(|(key, value)| (key.into_owned(), value.into_owned()))
    .collect()
}

const PAYMENT_LINK_RESPONSE: &str = r#"{
  "id": "plink_123",
  "object": "payment_link",
  "active": true,
  "url": "https://buy.stripe.com/test_123",
  "currency": "usd",
  "payment_method_types": ["card", "alipay"],
  "allow_promotion_codes": true,
  "billing_address_collection": "auto",
  "customer_creation": "always",
  "after_completion": {"type": "hosted_confirmation", "hosted_confirmation": {"custom_message": "Thanks!"}},
  "metadata": {"out_trade_no": "ORDER_LINK"},
  "livemode": false
}"#;

const LINE_ITEM_RESPONSE: &str = r#"{
  "id": "li_link_123",
  "object": "item",
  "amount_discount": 0,
  "amount_subtotal": 2000,
  "amount_tax": 0,
  "amount_total": 2000,
  "currency": "usd",
  "description": "Pro plan",
  "quantity": 1,
  "price": {
    "id": "price_123",
    "object": "price",
    "currency": "usd",
    "unit_amount": 2000,
    "product": "prod_123",
    "active": true,
    "type": "one_time"
  },
  "metadata": {}
}"#;

const PAYMENT_METHOD_RESPONSE: &str = r#"{
  "id": "pm_123",
  "object": "payment_method",
  "type": "card",
  "customer": "cus_123",
  "billing_details": {
    "email": "buyer@example.com",
    "name": "Buyer",
    "phone": "+15555550100",
    "address": {"country": "US", "postal_code": "10001"}
  },
  "card": {
    "brand": "visa",
    "country": "US",
    "display_brand": "visa",
    "exp_month": 12,
    "exp_year": 2030,
    "fingerprint": "fp_123",
    "funding": "credit",
    "last4": "4242",
    "wallet": null
  },
  "allow_redisplay": "always",
  "metadata": {"tier": "gold"},
  "created": 1735689600,
  "livemode": false
}"#;

const PORTAL_SESSION_RESPONSE: &str = r#"{
  "id": "bps_123",
  "object": "billing_portal.session",
  "customer": "cus_123",
  "configuration": "bpc_123",
  "locale": "en-US",
  "return_url": "https://merchant.example.com/account",
  "url": "https://billing.stripe.com/p/session/test_123",
  "created": 1735689600,
  "livemode": false
}"#;

const PORTAL_CONFIGURATION_RESPONSE: &str = r#"{
  "id": "bpc_123",
  "object": "billing_portal.configuration",
  "active": true,
  "is_default": false,
  "name": "Default portal",
  "default_return_url": "https://merchant.example.com/account",
  "business_profile": {"headline": "Merchant"},
  "features": {"invoice_history": {"enabled": true}, "payment_method_update": {"enabled": true}},
  "login_page": {"enabled": false},
  "metadata": {"env": "test"},
  "created": 1735689600,
  "updated": 1735689600,
  "livemode": false
}"#;

#[tokio::test]
async fn payment_link_lifecycle() {
  let inactive = PAYMENT_LINK_RESPONSE.replace(r#""active": true"#, r#""active": false"#);
  let link_list = format!(r#"{{"object":"list","has_more":false,"data":[{PAYMENT_LINK_RESPONSE}]}}"#);
  let line_item_list = format!(r#"{{"object":"list","has_more":false,"data":[{LINE_ITEM_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, PAYMENT_LINK_RESPONSE),
    (200, PAYMENT_LINK_RESPONSE),
    (200, &inactive),
    (200, &link_list),
    (200, &line_item_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_payment_link(
      &serde_json::json!({
        "line_items": [{
          "price_data": {
            "currency": "usd",
            "product_data": {"name": "Pro plan"},
            "unit_amount": 2000
          },
          "quantity": 1
        }],
        "allow_promotion_codes": true,
        "billing_address_collection": "auto",
        "customer_creation": "always",
        "after_completion": {"type": "hosted_confirmation"},
        "metadata": {"out_trade_no": "ORDER_LINK"}
      }),
      Some("link-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "plink_123");
  assert!(created.active);
  assert_eq!(created.url, "https://buy.stripe.com/test_123");
  assert_eq!(created.currency, "usd");
  assert_eq!(created.payment_method_types, vec!["card", "alipay"]);
  assert_eq!(created.allow_promotion_codes, Some(true));
  assert_eq!(
    created.after_completion.as_ref().unwrap()["type"],
    "hosted_confirmation"
  );
  assert_eq!(
    created.metadata.get("out_trade_no").map(String::as_str),
    Some("ORDER_LINK")
  );

  let retrieved = client.retrieve_payment_link("plink_123").await.unwrap();
  assert_eq!(retrieved.id, "plink_123");

  let updated = client
    .update_payment_link("plink_123", &serde_json::json!({"active": false}))
    .await
    .unwrap();
  assert!(!updated.active);

  let links = client.list_payment_links(Some(true), Some(10)).await.unwrap();
  assert_eq!(links.data.len(), 1);

  let items = client
    .list_payment_link_line_items("plink_123", Some(5))
    .await
    .unwrap();
  assert_eq!(items.data.len(), 1);
  let item = &items.data[0];
  assert_eq!(item.id, "li_link_123");
  assert_eq!(item.amount_total, 2000);
  assert_eq!(item.quantity, Some(1));
  assert_eq!(item.price.as_ref().unwrap().id, "price_123");

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/payment_links"),
      ("GET", "/v1/payment_links/plink_123"),
      ("POST", "/v1/payment_links/plink_123"),
      ("GET", "/v1/payment_links?active=true&limit=10"),
      ("GET", "/v1/payment_links/plink_123/line_items?limit=5"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("link-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(
    fields
      .get("line_items[0][price_data][product_data][name]")
      .map(String::as_str),
    Some("Pro plan")
  );
  assert_eq!(
    fields
      .get("line_items[0][price_data][unit_amount]")
      .map(String::as_str),
    Some("2000")
  );
  assert_eq!(
    fields.get("line_items[0][quantity]").map(String::as_str),
    Some("1")
  );
  assert_eq!(
    fields.get("allow_promotion_codes").map(String::as_str),
    Some("true")
  );
  assert_eq!(
    fields.get("after_completion[type]").map(String::as_str),
    Some("hosted_confirmation")
  );
  assert_eq!(
    fields.get("metadata[out_trade_no]").map(String::as_str),
    Some("ORDER_LINK")
  );
  let fields = form_fields(&captured[2].body);
  assert_eq!(fields.get("active").map(String::as_str), Some("false"));
}

#[tokio::test]
async fn payment_method_lifecycle() {
  let detached = PAYMENT_METHOD_RESPONSE.replace(r#""customer": "cus_123""#, r#""customer": null"#);
  let pm_list = format!(r#"{{"object":"list","has_more":false,"data":[{PAYMENT_METHOD_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, PAYMENT_METHOD_RESPONSE),
    (200, PAYMENT_METHOD_RESPONSE),
    (200, PAYMENT_METHOD_RESPONSE),
    (200, &pm_list),
    (200, PAYMENT_METHOD_RESPONSE),
    (200, &detached),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_payment_method(
      &serde_json::json!({
        "type": "card",
        "card": {"number": "4242424242424242", "exp_month": 12, "exp_year": 2030, "cvc": "123"},
        "billing_details": {"name": "Buyer", "email": "buyer@example.com"},
        "metadata": {"tier": "gold"}
      }),
      Some("pm-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "pm_123");
  assert_eq!(created.method_type, "card");
  assert_eq!(created.customer.as_deref(), Some("cus_123"));
  let card = created.card.as_ref().unwrap();
  assert_eq!(card.brand, "visa");
  assert_eq!(card.last4, "4242");
  assert_eq!(card.exp_month, 12);
  assert_eq!(card.exp_year, 2030);
  assert_eq!(card.funding.as_deref(), Some("credit"));
  let billing = created.billing_details.as_ref().unwrap();
  assert_eq!(billing.email.as_deref(), Some("buyer@example.com"));
  assert_eq!(billing.name.as_deref(), Some("Buyer"));
  assert_eq!(billing.address.as_ref().unwrap()["postal_code"], "10001");
  assert_eq!(created.allow_redisplay.as_deref(), Some("always"));

  let retrieved = client.retrieve_payment_method("pm_123").await.unwrap();
  assert_eq!(retrieved.id, "pm_123");

  let updated = client
    .update_payment_method("pm_123", &serde_json::json!({"metadata": {"tier": "platinum"}}))
    .await
    .unwrap();
  assert_eq!(updated.id, "pm_123");

  let methods = client
    .list_payment_methods(Some("cus_123"), Some("card"), Some(10))
    .await
    .unwrap();
  assert_eq!(methods.data.len(), 1);

  let attached = client.attach_payment_method("pm_123", "cus_123").await.unwrap();
  assert_eq!(attached.customer.as_deref(), Some("cus_123"));

  let detached = client.detach_payment_method("pm_123").await.unwrap();
  assert!(detached.customer.is_none());

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/payment_methods"),
      ("GET", "/v1/payment_methods/pm_123"),
      ("POST", "/v1/payment_methods/pm_123"),
      ("GET", "/v1/payment_methods?customer=cus_123&type=card&limit=10"),
      ("POST", "/v1/payment_methods/pm_123/attach"),
      ("POST", "/v1/payment_methods/pm_123/detach"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("pm-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("type").map(String::as_str), Some("card"));
  assert_eq!(
    fields.get("card[number]").map(String::as_str),
    Some("4242424242424242")
  );
  assert_eq!(fields.get("card[exp_month]").map(String::as_str), Some("12"));
  assert_eq!(fields.get("card[exp_year]").map(String::as_str), Some("2030"));
  assert_eq!(
    fields.get("billing_details[name]").map(String::as_str),
    Some("Buyer")
  );
  assert_eq!(fields.get("metadata[tier]").map(String::as_str), Some("gold"));
  let fields = form_fields(&captured[4].body);
  assert_eq!(fields.get("customer").map(String::as_str), Some("cus_123"));
}

#[tokio::test]
async fn billing_portal_sessions_and_configurations() {
  let config_list =
    format!(r#"{{"object":"list","has_more":false,"data":[{PORTAL_CONFIGURATION_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, PORTAL_SESSION_RESPONSE),
    (200, PORTAL_CONFIGURATION_RESPONSE),
    (200, PORTAL_CONFIGURATION_RESPONSE),
    (200, PORTAL_CONFIGURATION_RESPONSE),
    (200, &config_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let session = client
    .create_billing_portal_session(&serde_json::json!({
      "customer": "cus_123",
      "return_url": "https://merchant.example.com/account",
      "configuration": "bpc_123",
      "locale": "en-US"
    }))
    .await
    .unwrap();
  assert_eq!(session.id, "bps_123");
  assert_eq!(session.customer.as_deref(), Some("cus_123"));
  assert_eq!(session.configuration.as_deref(), Some("bpc_123"));
  assert_eq!(session.url, "https://billing.stripe.com/p/session/test_123");
  assert_eq!(session.locale.as_deref(), Some("en-US"));

  let config = client
    .create_billing_portal_configuration(&serde_json::json!({
      "name": "Default portal",
      "default_return_url": "https://merchant.example.com/account",
      "features": {
        "invoice_history": {"enabled": true},
        "payment_method_update": {"enabled": true},
        "subscription_cancel": {"enabled": false}
      },
      "metadata": {"env": "test"}
    }))
    .await
    .unwrap();
  assert_eq!(config.id, "bpc_123");
  assert!(config.active);
  assert!(!config.is_default);
  assert_eq!(config.name.as_deref(), Some("Default portal"));
  assert_eq!(
    config.features.as_ref().unwrap()["invoice_history"]["enabled"],
    true
  );
  assert_eq!(config.metadata.get("env").map(String::as_str), Some("test"));

  let retrieved = client
    .retrieve_billing_portal_configuration("bpc_123")
    .await
    .unwrap();
  assert_eq!(retrieved.id, "bpc_123");

  let updated = client
    .update_billing_portal_configuration("bpc_123", &serde_json::json!({"active": false}))
    .await
    .unwrap();
  assert_eq!(updated.id, "bpc_123");

  let configs = client
    .list_billing_portal_configurations(Some(true), Some(false), Some(10))
    .await
    .unwrap();
  assert_eq!(configs.data.len(), 1);

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/billing_portal/sessions"),
      ("POST", "/v1/billing_portal/configurations"),
      ("GET", "/v1/billing_portal/configurations/bpc_123"),
      ("POST", "/v1/billing_portal/configurations/bpc_123"),
      (
        "GET",
        "/v1/billing_portal/configurations?active=true&is_default=false&limit=10"
      ),
    ]
  );
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("customer").map(String::as_str), Some("cus_123"));
  assert_eq!(
    fields.get("return_url").map(String::as_str),
    Some("https://merchant.example.com/account")
  );
  assert_eq!(fields.get("configuration").map(String::as_str), Some("bpc_123"));
  let fields = form_fields(&captured[1].body);
  assert_eq!(
    fields
      .get("features[invoice_history][enabled]")
      .map(String::as_str),
    Some("true")
  );
  assert_eq!(
    fields
      .get("features[subscription_cancel][enabled]")
      .map(String::as_str),
    Some("false")
  );
  assert_eq!(fields.get("metadata[env]").map(String::as_str), Some("test"));
}

#[tokio::test]
async fn links_and_portal_validation_rejects_missing_fields() {
  let (state, captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  // payment link requires a non-empty line_items array.
  assert!(matches!(
    client
      .create_payment_link(&serde_json::json!({"allow_promotion_codes": true}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .create_payment_link(&serde_json::json!({"line_items": []}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_payment_link("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .update_payment_link("", &serde_json::json!({}))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.list_payment_link_line_items("", None).await.unwrap_err(),
    Error::InvalidParam(_)
  ));

  // payment methods require non-empty ids / customer.
  assert!(matches!(
    client.retrieve_payment_method(" ").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.attach_payment_method("pm_123", "").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.detach_payment_method("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));

  // portal session requires customer (or customer_account) and return_url.
  for params in [
    serde_json::json!({"return_url": "https://merchant.example.com/account"}),
    serde_json::json!({"customer": "cus_123"}),
    serde_json::json!({"customer": " ", "return_url": "https://merchant.example.com/account"}),
  ] {
    assert!(matches!(
      client.create_billing_portal_session(&params).await.unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  // configuration requires features.
  assert!(matches!(
    client
      .create_billing_portal_configuration(&serde_json::json!({"name": "No features"}))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .retrieve_billing_portal_configuration("")
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .update_billing_portal_configuration("", &serde_json::json!({}))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));

  // No requests were issued for rejected calls.
  assert!(captured.lock().unwrap().is_empty());
}
