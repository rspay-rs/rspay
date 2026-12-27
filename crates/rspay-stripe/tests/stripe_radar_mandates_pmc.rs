//! End-to-end tests for Stripe Radar (early fraud warnings, value lists,
//! value list items), Mandates and Payment Method Configurations against a
//! local mock Stripe REST API.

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

const FRAUD_WARNING_RESPONSE: &str = r#"{
  "id": "issfr_123",
  "object": "radar.early_fraud_warning",
  "actionable": true,
  "charge": "ch_123",
  "payment_intent": "pi_123",
  "fraud_type": "made_with_stolen_card",
  "created": 1735689600,
  "livemode": false
}"#;

const VALUE_LIST_RESPONSE: &str = r#"{
  "id": "rsl_123",
  "object": "radar.value_list",
  "alias": "blocked_cards",
  "name": "Blocked cards",
  "item_type": "card_fingerprint",
  "created_by": "merchant",
  "metadata": {"owner": "risk"},
  "created": 1735689600,
  "livemode": false
}"#;

const VALUE_LIST_ITEM_RESPONSE: &str = r#"{
  "id": "rsli_123",
  "object": "radar.value_list_item",
  "value": "fp_123",
  "value_list": "rsl_123",
  "created_by": "merchant",
  "created": 1735689600,
  "livemode": false
}"#;

const MANDATE_RESPONSE: &str = r#"{
  "id": "mandate_123",
  "object": "mandate",
  "status": "active",
  "type": "multi_use",
  "payment_method": "pm_123",
  "payment_method_details": {"sepa_debit": {"reference": "REF123", "url": "https://mandate.example.com/REF123"}},
  "customer_acceptance": {"type": "online", "accepted_at": 1735689600},
  "multi_use": {"reference": "REF123"},
  "on_behalf_of": "acct_123",
  "livemode": false
}"#;

const PMC_RESPONSE: &str = r#"{
  "id": "pmc_123",
  "object": "payment_method_configuration",
  "name": "Default config",
  "active": true,
  "is_default": false,
  "application": "ca_123",
  "parent": null,
  "card": {"display_preference": {"preference": "on", "overridable": false}},
  "alipay": {"display_preference": {"preference": "off", "overridable": false}},
  "wechat_pay": {"display_preference": {"preference": "on", "overridable": true}},
  "livemode": false
}"#;

#[tokio::test]
async fn radar_early_fraud_warnings_and_value_lists() {
  let warning_list = format!(r#"{{"object":"list","has_more":false,"data":[{FRAUD_WARNING_RESPONSE}]}}"#);
  let list_list = format!(r#"{{"object":"list","has_more":false,"data":[{VALUE_LIST_RESPONSE}]}}"#);
  let item_list = format!(r#"{{"object":"list","has_more":false,"data":[{VALUE_LIST_ITEM_RESPONSE}]}}"#);
  let deleted_list = r#"{"id":"rsl_123","object":"radar.value_list","deleted":true}"#;
  let deleted_item = r#"{"id":"rsli_123","object":"radar.value_list_item","deleted":true}"#;
  let (state, captured, _responses) = setup(vec![
    (200, FRAUD_WARNING_RESPONSE),
    (200, &warning_list),
    (200, VALUE_LIST_RESPONSE),
    (200, VALUE_LIST_RESPONSE),
    (200, VALUE_LIST_RESPONSE),
    (200, &list_list),
    (200, deleted_list),
    (200, VALUE_LIST_ITEM_RESPONSE),
    (200, VALUE_LIST_ITEM_RESPONSE),
    (200, &item_list),
    (200, deleted_item),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let warning = client.retrieve_early_fraud_warning("issfr_123").await.unwrap();
  assert_eq!(warning.id, "issfr_123");
  assert!(warning.actionable);
  assert_eq!(warning.charge.as_deref(), Some("ch_123"));
  assert_eq!(warning.payment_intent.as_deref(), Some("pi_123"));
  assert_eq!(warning.fraud_type, "made_with_stolen_card");

  let warnings = client
    .list_early_fraud_warnings(Some("ch_123"), Some("pi_123"), Some(10))
    .await
    .unwrap();
  assert_eq!(warnings.data.len(), 1);

  let created = client
    .create_value_list(
      &serde_json::json!({
        "alias": "blocked_cards",
        "name": "Blocked cards",
        "item_type": "card_fingerprint",
        "metadata": {"owner": "risk"}
      }),
      Some("value-list-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "rsl_123");
  assert_eq!(created.alias, "blocked_cards");
  assert_eq!(created.name, "Blocked cards");
  assert_eq!(created.item_type, "card_fingerprint");
  assert_eq!(created.created_by.as_deref(), Some("merchant"));
  assert_eq!(created.metadata.get("owner").map(String::as_str), Some("risk"));

  let retrieved = client.retrieve_value_list("rsl_123").await.unwrap();
  assert_eq!(retrieved.id, "rsl_123");

  let updated = client
    .update_value_list("rsl_123", &serde_json::json!({"name": "Blocked cards v2"}))
    .await
    .unwrap();
  assert_eq!(updated.id, "rsl_123");

  let lists = client
    .list_value_lists(Some("blocked_cards"), Some(10))
    .await
    .unwrap();
  assert_eq!(lists.data.len(), 1);

  let deleted = client.delete_value_list("rsl_123").await.unwrap();
  assert_eq!(deleted.deleted, Some(true));

  let item = client
    .create_value_list_item(
      &serde_json::json!({"value": "fp_123", "value_list": "rsl_123"}),
      Some("value-item-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(item.id, "rsli_123");
  assert_eq!(item.value, "fp_123");
  assert_eq!(item.value_list.as_deref(), Some("rsl_123"));
  assert_eq!(item.created_by.as_deref(), Some("merchant"));

  let retrieved_item = client.retrieve_value_list_item("rsli_123").await.unwrap();
  assert_eq!(retrieved_item.id, "rsli_123");

  let items = client
    .list_value_list_items(Some("rsl_123"), Some("fp_123"), Some(10))
    .await
    .unwrap();
  assert_eq!(items.data.len(), 1);

  let deleted_item = client.delete_value_list_item("rsli_123").await.unwrap();
  assert_eq!(deleted_item.deleted, Some(true));

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("GET", "/v1/radar/early_fraud_warnings/issfr_123"),
      (
        "GET",
        "/v1/radar/early_fraud_warnings?charge=ch_123&payment_intent=pi_123&limit=10"
      ),
      ("POST", "/v1/radar/value_lists"),
      ("GET", "/v1/radar/value_lists/rsl_123"),
      ("POST", "/v1/radar/value_lists/rsl_123"),
      ("GET", "/v1/radar/value_lists?alias=blocked_cards&limit=10"),
      ("DELETE", "/v1/radar/value_lists/rsl_123"),
      ("POST", "/v1/radar/value_list_items"),
      ("GET", "/v1/radar/value_list_items/rsli_123"),
      (
        "GET",
        "/v1/radar/value_list_items?value_list=rsl_123&value=fp_123&limit=10"
      ),
      ("DELETE", "/v1/radar/value_list_items/rsli_123"),
    ]
  );
  assert_eq!(captured[2].idempotency_key.as_deref(), Some("value-list-key-1"));
  let fields = form_fields(&captured[2].body);
  assert_eq!(fields.get("alias").map(String::as_str), Some("blocked_cards"));
  assert_eq!(fields.get("name").map(String::as_str), Some("Blocked cards"));
  assert_eq!(
    fields.get("item_type").map(String::as_str),
    Some("card_fingerprint")
  );
  assert_eq!(fields.get("metadata[owner]").map(String::as_str), Some("risk"));
  let fields = form_fields(&captured[4].body);
  assert_eq!(fields.get("name").map(String::as_str), Some("Blocked cards v2"));
  assert_eq!(captured[7].idempotency_key.as_deref(), Some("value-item-key-1"));
  let fields = form_fields(&captured[7].body);
  assert_eq!(fields.get("value").map(String::as_str), Some("fp_123"));
  assert_eq!(fields.get("value_list").map(String::as_str), Some("rsl_123"));
}

#[tokio::test]
async fn mandate_retrieve() {
  let (state, captured, _responses) = setup(vec![(200, MANDATE_RESPONSE)]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let mandate = client.retrieve_mandate("mandate_123").await.unwrap();
  assert_eq!(mandate.id, "mandate_123");
  assert_eq!(mandate.status, "active");
  assert_eq!(mandate.mandate_type, "multi_use");
  assert_eq!(mandate.payment_method.as_deref(), Some("pm_123"));
  assert_eq!(
    mandate.payment_method_details.as_ref().unwrap()["sepa_debit"]["reference"],
    "REF123"
  );
  assert_eq!(mandate.customer_acceptance.as_ref().unwrap()["type"], "online");
  assert_eq!(mandate.multi_use.as_ref().unwrap()["reference"], "REF123");
  assert_eq!(mandate.on_behalf_of.as_deref(), Some("acct_123"));

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "GET");
  assert_eq!(captured[0].path, "/v1/mandates/mandate_123");
}

#[tokio::test]
async fn payment_method_configuration_lifecycle() {
  let inactive = PMC_RESPONSE.replace(r#""active": true"#, r#""active": false"#);
  let pmc_list = format!(r#"{{"object":"list","has_more":false,"data":[{PMC_RESPONSE}]}}"#);
  let (state, captured, _responses) = setup(vec![
    (200, PMC_RESPONSE),
    (200, PMC_RESPONSE),
    (200, &inactive),
    (200, &pmc_list),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_payment_method_configuration(
      &serde_json::json!({
        "name": "Default config",
        "card": {"display_preference": {"preference": "on"}},
        "alipay": {"display_preference": {"preference": "off"}},
        "wechat_pay": {"display_preference": {"preference": "on", "overridable": true}}
      }),
      Some("pmc-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "pmc_123");
  assert_eq!(created.name.as_deref(), Some("Default config"));
  assert!(created.active);
  assert!(!created.is_default);
  assert_eq!(created.application.as_deref(), Some("ca_123"));
  assert_eq!(created.methods["card"]["display_preference"]["preference"], "on");
  assert_eq!(
    created.methods["alipay"]["display_preference"]["preference"],
    "off"
  );
  assert_eq!(
    created.methods["wechat_pay"]["display_preference"]["overridable"],
    true
  );

  let retrieved = client
    .retrieve_payment_method_configuration("pmc_123")
    .await
    .unwrap();
  assert_eq!(retrieved.id, "pmc_123");
  assert_eq!(
    retrieved.methods["card"]["display_preference"]["preference"],
    "on"
  );

  let updated = client
    .update_payment_method_configuration(
      "pmc_123",
      &serde_json::json!({
        "active": false,
        "wechat_pay": {"display_preference": {"preference": "on"}}
      }),
    )
    .await
    .unwrap();
  assert!(!updated.active);

  let configs = client
    .list_payment_method_configurations(Some(true), Some("ca_123"), Some(10))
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
      ("POST", "/v1/payment_method_configurations"),
      ("GET", "/v1/payment_method_configurations/pmc_123"),
      ("POST", "/v1/payment_method_configurations/pmc_123"),
      (
        "GET",
        "/v1/payment_method_configurations?active=true&application=ca_123&limit=10"
      ),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("pmc-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("name").map(String::as_str), Some("Default config"));
  assert_eq!(
    fields
      .get("card[display_preference][preference]")
      .map(String::as_str),
    Some("on")
  );
  assert_eq!(
    fields
      .get("alipay[display_preference][preference]")
      .map(String::as_str),
    Some("off")
  );
  assert_eq!(
    fields
      .get("wechat_pay[display_preference][overridable]")
      .map(String::as_str),
    Some("true")
  );
  let fields = form_fields(&captured[2].body);
  assert_eq!(fields.get("active").map(String::as_str), Some("false"));
  assert_eq!(
    fields
      .get("wechat_pay[display_preference][preference]")
      .map(String::as_str),
    Some("on")
  );
}

#[tokio::test]
async fn radar_mandates_pmc_validation_rejects_missing_fields() {
  let (state, captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  for params in [
    serde_json::json!({"name": "List"}),
    serde_json::json!({"alias": "blocked_cards"}),
  ] {
    assert!(matches!(
      client.create_value_list(&params, None).await.unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  for params in [
    serde_json::json!({"value_list": "rsl_123"}),
    serde_json::json!({"value": "fp_123"}),
  ] {
    assert!(matches!(
      client.create_value_list_item(&params, None).await.unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  assert!(matches!(
    client.retrieve_early_fraud_warning("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_value_list(" ").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.delete_value_list("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_value_list_item("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.delete_value_list_item("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client.retrieve_mandate("").await.unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .retrieve_payment_method_configuration("")
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .update_payment_method_configuration("", &serde_json::json!({}))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));

  assert!(captured.lock().unwrap().is_empty());
}
