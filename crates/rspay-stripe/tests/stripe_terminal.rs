//! End-to-end tests for Stripe Terminal (locations, configurations,
//! connection tokens, onboarding links, readers and reader actions) against a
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

const LOCATION_RESPONSE: &str = r#"{
  "id": "tml_123",
  "object": "terminal.location",
  "display_name": "HQ",
  "address": {
    "line1": "123 Market St",
    "city": "San Francisco",
    "state": "CA",
    "postal_code": "94103",
    "country": "US"
  },
  "configuration_overrides": "tmc_123",
  "phone": "+15555550100",
  "metadata": {"store": "hq"},
  "livemode": false
}"#;

const CONFIGURATION_RESPONSE: &str = r#"{
  "id": "tmc_123",
  "object": "terminal.configuration",
  "name": "HQ config",
  "is_account_default": false,
  "tipping": {"usd": {"percentages": [10, 15, 20]}},
  "offline": {"enabled": true},
  "reboot_window": {"end_hour": 4},
  "stripe_s700": {"skip_tipping": false},
  "livemode": false
}"#;

const CONNECTION_TOKEN_RESPONSE: &str = r#"{
  "object": "terminal.connection_token",
  "secret": "pst_test_secret_123",
  "location": "tml_123"
}"#;

const ONBOARDING_LINK_RESPONSE: &str = r#"{
  "object": "terminal.onboarding_link",
  "link_type": "apple_terms_and_conditions",
  "link_options": {"apple_terms_and_conditions": {"url": "https://example.com/terms"}},
  "on_behalf_of": "acct_123",
  "redirect_url": "https://connect.stripe.com/terminal/onboarding/abc"
}"#;

const READER_RESPONSE: &str = r#"{
  "id": "tmr_123",
  "object": "terminal.reader",
  "device_type": "bbpos_wisepos_e",
  "label": "Front counter",
  "location": "tml_123",
  "serial_number": "WPE-0001",
  "status": "online",
  "device_sw_version": "2.5.0",
  "ip_address": "192.0.2.1",
  "last_seen_at": 1735689600,
  "action": {"type": "process_payment_intent", "status": "in_progress", "process_payment_intent": {"payment_intent": "pi_123"}},
  "metadata": {"pos": "1"},
  "livemode": false
}"#;

#[tokio::test]
async fn terminal_location_lifecycle() {
  let list = format!(r#"{{"object":"list","has_more":false,"data":[{LOCATION_RESPONSE}]}}"#);
  let deleted = r#"{"id":"tml_123","object":"terminal.location","deleted":true}"#;
  let (state, captured, _responses) = setup(vec![
    (200, LOCATION_RESPONSE),
    (200, LOCATION_RESPONSE),
    (200, LOCATION_RESPONSE),
    (200, &list),
    (200, deleted),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_terminal_location(
      &serde_json::json!({
        "display_name": "HQ",
        "address": {
          "line1": "123 Market St",
          "city": "San Francisco",
          "state": "CA",
          "postal_code": "94103",
          "country": "US"
        },
        "configuration_overrides": "tmc_123",
        "phone": "+15555550100",
        "metadata": {"store": "hq"}
      }),
      Some("location-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "tml_123");
  assert_eq!(created.display_name.as_deref(), Some("HQ"));
  assert_eq!(created.address.as_ref().unwrap()["city"], "San Francisco");
  assert_eq!(created.configuration_overrides.as_deref(), Some("tmc_123"));
  assert_eq!(created.phone.as_deref(), Some("+15555550100"));
  assert_eq!(created.metadata.get("store").map(String::as_str), Some("hq"));

  let retrieved = client.retrieve_terminal_location("tml_123").await.unwrap();
  assert_eq!(retrieved.id, "tml_123");

  let updated = client
    .update_terminal_location("tml_123", &serde_json::json!({"display_name": "HQ 2"}))
    .await
    .unwrap();
  assert_eq!(updated.id, "tml_123");

  let locations = client.list_terminal_locations(Some(10)).await.unwrap();
  assert_eq!(locations.data.len(), 1);

  let deleted = client.delete_terminal_location("tml_123").await.unwrap();
  assert_eq!(deleted.deleted, Some(true));

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/terminal/locations"),
      ("GET", "/v1/terminal/locations/tml_123"),
      ("POST", "/v1/terminal/locations/tml_123"),
      ("GET", "/v1/terminal/locations?limit=10"),
      ("DELETE", "/v1/terminal/locations/tml_123"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("location-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("display_name").map(String::as_str), Some("HQ"));
  assert_eq!(
    fields.get("address[city]").map(String::as_str),
    Some("San Francisco")
  );
  assert_eq!(fields.get("address[country]").map(String::as_str), Some("US"));
  assert_eq!(
    fields.get("configuration_overrides").map(String::as_str),
    Some("tmc_123")
  );
  assert_eq!(fields.get("metadata[store]").map(String::as_str), Some("hq"));
  let fields = form_fields(&captured[2].body);
  assert_eq!(fields.get("display_name").map(String::as_str), Some("HQ 2"));
}

#[tokio::test]
async fn terminal_configuration_lifecycle() {
  let list = format!(r#"{{"object":"list","has_more":false,"data":[{CONFIGURATION_RESPONSE}]}}"#);
  let deleted = r#"{"id":"tmc_123","object":"terminal.configuration","deleted":true}"#;
  let (state, captured, _responses) = setup(vec![
    (200, CONFIGURATION_RESPONSE),
    (200, CONFIGURATION_RESPONSE),
    (200, CONFIGURATION_RESPONSE),
    (200, &list),
    (200, deleted),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_terminal_configuration(
      &serde_json::json!({
        "name": "HQ config",
        "tipping": {"usd": {"percentages": [10, 15, 20]}},
        "offline": {"enabled": true},
        "reboot_window": {"end_hour": 4},
        "stripe_s700": {"skip_tipping": false}
      }),
      Some("config-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "tmc_123");
  assert_eq!(created.name.as_deref(), Some("HQ config"));
  assert!(!created.is_account_default);
  assert_eq!(created.tipping.as_ref().unwrap()["usd"]["percentages"][1], 15);
  assert_eq!(created.offline.as_ref().unwrap()["enabled"], true);
  assert_eq!(created.reboot_window.as_ref().unwrap()["end_hour"], 4);
  assert_eq!(created.stripe_s700.as_ref().unwrap()["skip_tipping"], false);

  let retrieved = client.retrieve_terminal_configuration("tmc_123").await.unwrap();
  assert_eq!(retrieved.id, "tmc_123");

  let updated = client
    .update_terminal_configuration("tmc_123", &serde_json::json!({"name": "HQ config v2"}))
    .await
    .unwrap();
  assert_eq!(updated.id, "tmc_123");

  let configs = client
    .list_terminal_configurations(Some(true), Some(5))
    .await
    .unwrap();
  assert_eq!(configs.data.len(), 1);

  let deleted = client.delete_terminal_configuration("tmc_123").await.unwrap();
  assert_eq!(deleted.deleted, Some(true));

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/terminal/configurations"),
      ("GET", "/v1/terminal/configurations/tmc_123"),
      ("POST", "/v1/terminal/configurations/tmc_123"),
      (
        "GET",
        "/v1/terminal/configurations?is_account_default=true&limit=5"
      ),
      ("DELETE", "/v1/terminal/configurations/tmc_123"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("config-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("name").map(String::as_str), Some("HQ config"));
  assert_eq!(
    fields.get("tipping[usd][percentages][0]").map(String::as_str),
    Some("10")
  );
  assert_eq!(
    fields.get("tipping[usd][percentages][1]").map(String::as_str),
    Some("15")
  );
  assert_eq!(fields.get("offline[enabled]").map(String::as_str), Some("true"));
  assert_eq!(
    fields.get("reboot_window[end_hour]").map(String::as_str),
    Some("4")
  );
  assert_eq!(
    fields.get("stripe_s700[skip_tipping]").map(String::as_str),
    Some("false")
  );
}

#[tokio::test]
async fn terminal_connection_token_and_onboarding_link() {
  let (state, captured, _responses) = setup(vec![
    (200, CONNECTION_TOKEN_RESPONSE),
    (200, CONNECTION_TOKEN_RESPONSE),
    (200, ONBOARDING_LINK_RESPONSE),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let token = client
    .create_terminal_connection_token(Some("tml_123"))
    .await
    .unwrap();
  assert_eq!(token.object, "terminal.connection_token");
  assert_eq!(token.secret, "pst_test_secret_123");
  assert_eq!(token.location.as_deref(), Some("tml_123"));

  let unscoped = client.create_terminal_connection_token(None).await.unwrap();
  assert_eq!(unscoped.secret, "pst_test_secret_123");

  let link = client
    .create_terminal_onboarding_link(&serde_json::json!({
      "link_type": "apple_terms_and_conditions",
      "link_options": {"apple_terms_and_conditions": {"url": "https://example.com/terms"}},
      "on_behalf_of": "acct_123"
    }))
    .await
    .unwrap();
  assert_eq!(link.link_type, "apple_terms_and_conditions");
  assert_eq!(
    link.link_options.as_ref().unwrap()["apple_terms_and_conditions"]["url"],
    "https://example.com/terms"
  );
  assert_eq!(link.on_behalf_of.as_deref(), Some("acct_123"));
  assert_eq!(
    link.redirect_url,
    "https://connect.stripe.com/terminal/onboarding/abc"
  );

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/terminal/connection_tokens"),
      ("POST", "/v1/terminal/connection_tokens"),
      ("POST", "/v1/terminal/onboarding_links"),
    ]
  );
  let fields = form_fields(&captured[0].body);
  assert_eq!(fields.get("location").map(String::as_str), Some("tml_123"));
  assert_eq!(captured[1].body, "");
  let fields = form_fields(&captured[2].body);
  assert_eq!(
    fields.get("link_type").map(String::as_str),
    Some("apple_terms_and_conditions")
  );
  assert_eq!(
    fields
      .get("link_options[apple_terms_and_conditions][url]")
      .map(String::as_str),
    Some("https://example.com/terms")
  );
  assert_eq!(fields.get("on_behalf_of").map(String::as_str), Some("acct_123"));
}

#[tokio::test]
async fn terminal_reader_lifecycle_and_actions() {
  let list = format!(r#"{{"object":"list","has_more":false,"data":[{READER_RESPONSE}]}}"#);
  let deleted = r#"{"id":"tmr_123","object":"terminal.reader","deleted":true,"device_type":"bbpos_wisepos_e","serial_number":"WPE-0001"}"#;
  let (state, captured, _responses) = setup(vec![
    (200, READER_RESPONSE),
    (200, READER_RESPONSE),
    (200, READER_RESPONSE),
    (200, &list),
    (200, READER_RESPONSE),
    (200, READER_RESPONSE),
    (200, READER_RESPONSE),
    (200, READER_RESPONSE),
    (200, READER_RESPONSE),
    (200, READER_RESPONSE),
    (200, READER_RESPONSE),
    (200, READER_RESPONSE),
    (200, deleted),
  ]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let created = client
    .create_terminal_reader(
      &serde_json::json!({
        "registration_code": "simulated-wpe",
        "location": "tml_123",
        "label": "Front counter",
        "metadata": {"pos": "1"}
      }),
      Some("reader-key-1"),
    )
    .await
    .unwrap();
  assert_eq!(created.id, "tmr_123");
  assert_eq!(created.device_type, "bbpos_wisepos_e");
  assert_eq!(created.serial_number, "WPE-0001");
  assert_eq!(created.status.as_deref(), Some("online"));
  assert_eq!(created.location.as_deref(), Some("tml_123"));
  assert_eq!(created.label.as_deref(), Some("Front counter"));
  assert_eq!(created.device_sw_version.as_deref(), Some("2.5.0"));
  assert_eq!(created.last_seen_at, Some(1_735_689_600));
  assert_eq!(created.action.as_ref().unwrap()["type"], "process_payment_intent");
  assert_eq!(created.metadata.get("pos").map(String::as_str), Some("1"));

  let retrieved = client.retrieve_terminal_reader("tmr_123").await.unwrap();
  assert_eq!(retrieved.id, "tmr_123");

  let updated = client
    .update_terminal_reader("tmr_123", &serde_json::json!({"label": "Back counter"}))
    .await
    .unwrap();
  assert_eq!(updated.id, "tmr_123");

  let readers = client
    .list_terminal_readers(Some("tml_123"), Some("online"), Some("bbpos_wisepos_e"), Some(10))
    .await
    .unwrap();
  assert_eq!(readers.data.len(), 1);

  client.cancel_terminal_reader_action("tmr_123").await.unwrap();
  client
    .collect_terminal_reader_inputs(
      "tmr_123",
      &serde_json::json!({
        "inputs": [{
          "type": "selection",
          "selection": {"choices": [{"value": "yes", "style": "primary", "text": "Yes"}]}
        }]
      }),
    )
    .await
    .unwrap();
  client
    .collect_terminal_reader_payment_method(
      "tmr_123",
      &serde_json::json!({"payment_intent": "pi_123", "collect_config": {"enable_customer_cancellation": true}}),
    )
    .await
    .unwrap();
  client
    .confirm_terminal_reader_payment_intent("tmr_123", &serde_json::json!({"payment_intent": "pi_123"}))
    .await
    .unwrap();
  client
    .process_terminal_reader_payment_intent(
      "tmr_123",
      &serde_json::json!({"payment_intent": "pi_123", "process_config": {"enable_customer_cancellation": true}}),
    )
    .await
    .unwrap();
  client
    .process_terminal_reader_setup_intent(
      "tmr_123",
      &serde_json::json!({"setup_intent": "seti_123", "allow_redisplay": "always"}),
    )
    .await
    .unwrap();
  client
    .refund_terminal_reader_payment(
      "tmr_123",
      &serde_json::json!({"payment_intent": "pi_123", "amount": 1000, "metadata": {"reason": "return"}}),
    )
    .await
    .unwrap();
  client
    .set_terminal_reader_display(
      "tmr_123",
      &serde_json::json!({
        "type": "cart",
        "cart": {
          "line_items": [{"description": "Pro plan", "amount": 2000, "quantity": 1}],
          "total": 2000,
          "currency": "usd"
        }
      }),
    )
    .await
    .unwrap();
  let deleted = client.delete_terminal_reader("tmr_123").await.unwrap();
  assert_eq!(deleted.deleted, Some(true));

  let captured = captured.lock().unwrap();
  let summary: Vec<(&str, &str)> = captured
    .iter()
    .map(|sent| (sent.method.as_str(), sent.path.as_str()))
    .collect();
  assert_eq!(
    summary,
    vec![
      ("POST", "/v1/terminal/readers"),
      ("GET", "/v1/terminal/readers/tmr_123"),
      ("POST", "/v1/terminal/readers/tmr_123"),
      (
        "GET",
        "/v1/terminal/readers?location=tml_123&status=online&device_type=bbpos_wisepos_e&limit=10"
      ),
      ("POST", "/v1/terminal/readers/tmr_123/cancel_action"),
      ("POST", "/v1/terminal/readers/tmr_123/collect_inputs"),
      ("POST", "/v1/terminal/readers/tmr_123/collect_payment_method"),
      ("POST", "/v1/terminal/readers/tmr_123/confirm_payment_intent"),
      ("POST", "/v1/terminal/readers/tmr_123/process_payment_intent"),
      ("POST", "/v1/terminal/readers/tmr_123/process_setup_intent"),
      ("POST", "/v1/terminal/readers/tmr_123/refund_payment"),
      ("POST", "/v1/terminal/readers/tmr_123/set_reader_display"),
      ("DELETE", "/v1/terminal/readers/tmr_123"),
    ]
  );
  assert_eq!(captured[0].idempotency_key.as_deref(), Some("reader-key-1"));
  let fields = form_fields(&captured[0].body);
  assert_eq!(
    fields.get("registration_code").map(String::as_str),
    Some("simulated-wpe")
  );
  assert_eq!(fields.get("location").map(String::as_str), Some("tml_123"));
  assert_eq!(fields.get("label").map(String::as_str), Some("Front counter"));
  assert_eq!(fields.get("metadata[pos]").map(String::as_str), Some("1"));
  let fields = form_fields(&captured[2].body);
  assert_eq!(fields.get("label").map(String::as_str), Some("Back counter"));
  let fields = form_fields(&captured[5].body);
  assert_eq!(
    fields.get("inputs[0][type]").map(String::as_str),
    Some("selection")
  );
  assert_eq!(
    fields
      .get("inputs[0][selection][choices][0][text]")
      .map(String::as_str),
    Some("Yes")
  );
  let fields = form_fields(&captured[6].body);
  assert_eq!(fields.get("payment_intent").map(String::as_str), Some("pi_123"));
  assert_eq!(
    fields
      .get("collect_config[enable_customer_cancellation]")
      .map(String::as_str),
    Some("true")
  );
  let fields = form_fields(&captured[9].body);
  assert_eq!(fields.get("setup_intent").map(String::as_str), Some("seti_123"));
  assert_eq!(fields.get("allow_redisplay").map(String::as_str), Some("always"));
  let fields = form_fields(&captured[10].body);
  assert_eq!(fields.get("amount").map(String::as_str), Some("1000"));
  assert_eq!(fields.get("metadata[reason]").map(String::as_str), Some("return"));
  let fields = form_fields(&captured[11].body);
  assert_eq!(fields.get("type").map(String::as_str), Some("cart"));
  assert_eq!(
    fields.get("cart[line_items][0][description]").map(String::as_str),
    Some("Pro plan")
  );
  assert_eq!(fields.get("cart[total]").map(String::as_str), Some("2000"));
  assert_eq!(fields.get("cart[currency]").map(String::as_str), Some("usd"));
}

#[tokio::test]
async fn terminal_validation_rejects_missing_fields() {
  let (state, captured, _responses) = setup(vec![]);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  // location requires display_name and address.
  assert!(matches!(
    client
      .create_terminal_location(&serde_json::json!({"address": {"country": "US"}}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  assert!(matches!(
    client
      .create_terminal_location(&serde_json::json!({"display_name": "HQ"}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));

  // onboarding link requires link_options and link_type.
  for params in [
    serde_json::json!({"link_type": "apple_terms_and_conditions"}),
    serde_json::json!({"link_options": {"apple_terms_and_conditions": {"url": "https://example.com"}}}),
  ] {
    assert!(matches!(
      client.create_terminal_onboarding_link(&params).await.unwrap_err(),
      Error::InvalidParam(_)
    ));
  }

  // reader requires registration_code.
  assert!(matches!(
    client
      .create_terminal_reader(&serde_json::json!({"location": "tml_123"}), None)
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));

  // reader action required fields.
  assert!(matches!(
    client
      .collect_terminal_reader_inputs("tmr_123", &serde_json::json!({}))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));
  for params in [
    serde_json::json!({}),
    serde_json::json!({"payment_intent": "pi_123"}),
  ] {
    assert!(matches!(
      client
        .process_terminal_reader_setup_intent("tmr_123", &params)
        .await
        .unwrap_err(),
      Error::InvalidParam(_)
    ));
  }
  for action in [
    "collect_payment_method",
    "confirm_payment_intent",
    "process_payment_intent",
  ] {
    let err = match action {
      "collect_payment_method" => client
        .collect_terminal_reader_payment_method("tmr_123", &serde_json::json!({}))
        .await
        .unwrap_err(),
      "confirm_payment_intent" => client
        .confirm_terminal_reader_payment_intent("tmr_123", &serde_json::json!({}))
        .await
        .unwrap_err(),
      _ => client
        .process_terminal_reader_payment_intent("tmr_123", &serde_json::json!({}))
        .await
        .unwrap_err(),
    };
    assert!(matches!(err, Error::InvalidParam(_)), "{action}: got {err:?}");
  }
  assert!(matches!(
    client
      .set_terminal_reader_display("tmr_123", &serde_json::json!({"cart": {}}))
      .await
      .unwrap_err(),
    Error::InvalidParam(_)
  ));

  // empty ids.
  for err in [
    client.retrieve_terminal_location("").await.unwrap_err(),
    client
      .update_terminal_location(" ", &serde_json::json!({}))
      .await
      .unwrap_err(),
    client.delete_terminal_location("").await.unwrap_err(),
    client.retrieve_terminal_configuration("").await.unwrap_err(),
    client
      .update_terminal_configuration("", &serde_json::json!({}))
      .await
      .unwrap_err(),
    client.delete_terminal_configuration("").await.unwrap_err(),
    client.retrieve_terminal_reader("").await.unwrap_err(),
    client
      .update_terminal_reader("", &serde_json::json!({}))
      .await
      .unwrap_err(),
    client.delete_terminal_reader("").await.unwrap_err(),
    client.cancel_terminal_reader_action("").await.unwrap_err(),
  ] {
    assert!(matches!(err, Error::InvalidParam(_)), "got {err:?}");
  }

  assert!(captured.lock().unwrap().is_empty());
}
