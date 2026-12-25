//! End-to-end tests for `rspay-apple`: JWT generation, App Store Server API
//! calls and JWS verification.

use std::sync::{Arc, Mutex};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use rspay_apple::jwt::{decode_jws, parse_ec_private_key, verify_jws_with_key};
use rspay_apple::{
  AppleClient, AppleConfig, AppleEnvironment, ConsumptionRequest, decode_signed_transaction,
};
use rspay_core::Error;

const KEY_SEC1: &str = include_str!("fixtures/apple_key_sec1.pem");
const ISSUER_ID: &str = "57246542-96fe-1a63-e053-0824d011072a";
const BUNDLE_ID: &str = "com.example.testbundleid2021";
const KEY_ID: &str = "2X9R4HXF34";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  method: String,
  path: String,
  authorization: String,
  body: String,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  response_status: u16,
  response_body: Arc<Mutex<String>>,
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
    authorization: headers
      .get("authorization")
      .and_then(|v| v.to_str().ok())
      .unwrap_or_default()
      .to_string(),
    body: String::from_utf8_lossy(&body).into_owned(),
  });
  let body = state.response_body.lock().unwrap().clone();
  Response::builder()
    .status(StatusCode::from_u16(state.response_status).unwrap())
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

fn setup(status: u16, body: &str) -> (MockState, Captured, Arc<Mutex<String>>) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let response_body = Arc::new(Mutex::new(body.to_string()));
  let state = MockState {
    captured: captured.clone(),
    response_status: status,
    response_body: response_body.clone(),
  };
  (state, captured, response_body)
}

fn client_for(base_url: &str) -> AppleClient {
  let config = AppleConfig::new(ISSUER_ID, BUNDLE_ID, KEY_ID, KEY_SEC1)
    .unwrap()
    .base_url(base_url);
  AppleClient::new(config).unwrap()
}

/// Build a fake JWS compact serialization signed by `key` with a header.
fn fake_jws(key: &SigningKey, header: &serde_json::Value, payload: &serde_json::Value) -> String {
  let header_b64 = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&header).unwrap());
  let payload_b64 = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&payload).unwrap());
  let signing_input = format!("{header_b64}.{payload_b64}");
  let signature: Signature = key.sign(signing_input.as_bytes());
  format!("{signing_input}.{}", URL_SAFE_NO_PAD.encode(signature.to_bytes()))
}

#[test]
fn jwt_header_and_claims_are_correct() {
  let key = parse_ec_private_key(KEY_SEC1).unwrap();
  let config = AppleConfig::new(ISSUER_ID, BUNDLE_ID, KEY_ID, KEY_SEC1).unwrap();
  let client = AppleClient::new(config).unwrap();
  let token = client.bearer_token().unwrap();
  let (header, payload, signature) = decode_jws(&token).unwrap();
  assert_eq!(header["alg"], "ES256");
  assert_eq!(header["kid"], KEY_ID);
  assert_eq!(header["typ"], "JWT");
  assert_eq!(payload["iss"], ISSUER_ID);
  assert_eq!(payload["bid"], BUNDLE_ID);
  assert_eq!(payload["aud"], "appstoreconnect-v1");
  assert_eq!(
    payload["exp"].as_i64().unwrap() - payload["iat"].as_i64().unwrap(),
    300
  );
  assert_eq!(signature.len(), 64);
  verify_jws_with_key(&token, key.verifying_key()).unwrap();
}

#[tokio::test]
async fn get_transaction_info_sends_bearer_token_and_decodes_jws() {
  // Build a transaction JWS signed by the test key.
  let key = parse_ec_private_key(KEY_SEC1).unwrap();
  let transaction = fake_jws(
    &key,
    &serde_json::json!({"alg":"ES256","x5c":[]}),
    &serde_json::json!({
      "transactionId":"2000000004047119",
      "originalTransactionId":"2000000000842607",
      "bundleId":BUNDLE_ID,
      "productId":"com.example.vip.monthly",
      "purchaseDate":1_646_387_016_000_i64,
      "expiresDate":1_646_387_196_000_i64,
      "quantity":1,
      "type":"Auto-Renewable Subscription",
      "transactionReason":"PURCHASE",
      "currency":"USD",
      "price":999
    }),
  );
  let response = serde_json::json!({ "signedTransactionInfo": transaction }).to_string();
  let (state, captured, _body) = setup(200, &response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let resp = client.get_transaction_info("2000000004047119").await.unwrap();
  assert_eq!(resp.signed_transaction_info, transaction);

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "GET");
  assert_eq!(captured[0].path, "/inApps/v1/transactions/2000000004047119");
  assert!(captured[0].authorization.starts_with("Bearer "));
  let token = captured[0].authorization.trim_start_matches("Bearer ");
  let (_, payload, _) = decode_jws(token).unwrap();
  assert_eq!(payload["bid"], BUNDLE_ID);
}

#[tokio::test]
async fn transaction_history_and_subscription_statuses_and_order_lookup() {
  let (state, captured, body) = setup(
    200,
    r#"{"appAppleId":123456,"bundleId":"com.example.testbundleid2021","environment":"Sandbox","hasMore":false,"revision":"5","signedTransactions":["jws1","jws2"]}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let mut query = std::collections::BTreeMap::new();
  query.insert("revision".to_string(), "5".to_string());
  let history = client
    .get_transaction_history("2000000000842607", &query)
    .await
    .unwrap();
  assert_eq!(history.revision, "5");
  assert_eq!(history.signed_transactions.len(), 2);

  let history_v2 = client
    .get_transaction_history_v2("2000000000842607", &std::collections::BTreeMap::new())
    .await
    .unwrap();
  assert_eq!(history_v2.bundle_id, BUNDLE_ID);

  *body.lock().unwrap() = r#"{"appAppleId":123456,"bundleId":"com.example.testbundleid2021","environment":"Sandbox","data":[{"subscriptionGroupIdentifier":"20929536","lastTransactions":[{"originalTransactionId":"2000000000842607","status":1,"signedRenewalInfo":"jwsR","signedTransactionInfo":"jwsT"}]}]}"#.to_string();
  let statuses = client
    .get_all_subscription_statuses("2000000000842607")
    .await
    .unwrap();
  assert_eq!(statuses.data.len(), 1);
  assert_eq!(statuses.data[0].last_transactions[0].status, 1);

  *body.lock().unwrap() = r#"{"status":0,"signedTransactions":["jws1"]}"#.to_string();
  let lookup = client.look_up_order_id("2000000184445477").await.unwrap();
  assert_eq!(lookup.status, 0);
  assert_eq!(lookup.signed_transactions.len(), 1);

  *body.lock().unwrap() = r#"{"hasMore":false,"revision":"7","signedTransactions":["jws1"]}"#.to_string();
  let refunds = client.get_refund_history("2000000004047119", None).await.unwrap();
  assert_eq!(refunds.revision, "7");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/inApps/v1/history/2000000000842607?revision=5");
  assert_eq!(captured[1].path, "/inApps/v2/history/2000000000842607");
  assert_eq!(captured[2].path, "/inApps/v1/subscriptions/2000000000842607");
  assert_eq!(captured[3].path, "/inApps/v1/lookup/2000000184445477");
  assert_eq!(captured[4].path, "/inApps/v2/refund/lookup/2000000004047119");
}

#[tokio::test]
async fn consumption_information_put_accepts_202() {
  let (state, captured, _body) = setup(202, "");
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  client
    .send_consumption_information(
      "2000000004047119",
      &ConsumptionRequest {
        customer_consented: true,
        consumption_status: 1,
        platform: 1,
        delivery_status: 0,
        lifetime_dollars_purchased: 0,
        lifetime_dollars_refunded: 0,
        user_status: 1,
        account_tenure: 1,
        play_time: 1,
        sample_content_provided: 0,
      },
    )
    .await
    .unwrap();
  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "PUT");
  assert_eq!(
    captured[0].path,
    "/inApps/v2/transactions/consumption/2000000004047119"
  );
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["customerConsented"], true);
  assert_eq!(sent["consumptionStatus"], 1);
}

#[tokio::test]
async fn notification_history_and_error_mapping() {
  let (state, captured, body) = setup(
    200,
    r#"{"hasMore":true,"paginationToken":"next","notificationHistory":[{"signedPayload":"jws1","sendAttempts":[{"attemptDate":1646387016000,"sendAttemptResult":"SUCCESS"}]}]}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let history = client.get_notification_history(None, None).await.unwrap();
  assert!(history.has_more);
  assert_eq!(history.pagination_token, "next");
  assert_eq!(
    history.notification_history[0].send_attempts[0].send_attempt_result,
    "SUCCESS"
  );

  let history2 = client.get_notification_history(Some("next"), None).await.unwrap();
  assert_eq!(history2.pagination_token, "next");

  // Apple API error payload -> ChannelError
  *body.lock().unwrap() = r#"{"errorCode":4040010,"errorMessage":"Transaction id not found"}"#.to_string();
  let err = client.get_transaction_info("bad").await.unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "4040010");
  assert_eq!(channel.message, "Transaction id not found");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/inApps/v1/notifications/history");
  assert_eq!(
    captured[1].path,
    "/inApps/v1/notifications/history?paginationToken=next"
  );
}

#[test]
fn environment_urls() {
  assert_eq!(
    AppleEnvironment::Production.server_api_base_url(),
    "https://api.storekit.itunes.apple.com"
  );
  assert_eq!(
    AppleEnvironment::Sandbox.server_api_base_url(),
    "https://api.storekit-sandbox.itunes.apple.com"
  );
  assert_eq!(
    AppleEnvironment::Production.verify_receipt_url(),
    "https://buy.itunes.apple.com/verifyReceipt"
  );
  assert_eq!(
    AppleEnvironment::Sandbox.verify_receipt_url(),
    "https://sandbox.itunes.apple.com/verifyReceipt"
  );
}

#[test]
fn signed_transaction_with_untrusted_chain_is_rejected() {
  // A JWS signed by a key whose x5c chain is not rooted in Apple Root CA G3
  // must be rejected.
  let key = parse_ec_private_key(KEY_SEC1).unwrap();
  let jws = fake_jws(
    &key,
    &serde_json::json!({"alg":"ES256","x5c":[]}),
    &serde_json::json!({"transactionId":"x"}),
  );
  let err = decode_signed_transaction(&jws).unwrap_err();
  assert!(matches!(err, Error::Signature(_)), "got {err:?}");
}

#[test]
fn decode_real_apple_notification_v2_vector() {
  let body = include_str!("fixtures/notification_v2.json");
  let value: serde_json::Value = serde_json::from_str(body).unwrap();
  let signed_payload = value["signedPayload"].as_str().unwrap();
  let payload = rspay_apple::decode_signed_payload(signed_payload).unwrap();
  assert_eq!(payload.notification_type, "DID_RENEW");
  assert_eq!(payload.notification_uuid, "469bf30e-7715-4f9f-aae3-a7bfc12aea77");
  let data = payload.data.as_ref().unwrap();
  assert_eq!(data.bundle_id, "com.audaos.audarecorder");
  assert_eq!(data.environment, "Sandbox");
  let tx = rspay_apple::decode_signed_transaction(&data.signed_transaction_info).unwrap();
  assert_eq!(tx.transaction_id, "2000000004047119");
  assert_eq!(tx.original_transaction_id, "2000000000842607");
  assert_eq!(tx.product_id, "com.audaos.audarecorder.vip.m2");
  assert_eq!(tx.purchase_date, 1_646_387_016_000);
  let renewal = rspay_apple::decode_signed_renewal_info(&data.signed_renewal_info).unwrap();
  assert_eq!(renewal.original_transaction_id, "2000000000842607");
  assert_eq!(renewal.auto_renew_product_id, "com.audaos.audarecorder.vip.m2");
  assert_eq!(renewal.auto_renew_status, 1);
}

#[test]
fn notification_v2_payload_helpers_and_constants() {
  let body = include_str!("fixtures/notification_v2.json");
  let req: rspay_apple::NotificationV2Request = serde_json::from_str(body).unwrap();
  assert_ne!(req.signed_payload, "");
  let payload = rspay_apple::decode_signed_payload(&req.signed_payload).unwrap();
  assert_eq!(
    payload.notification_type,
    rspay_apple::notification_types::DID_RENEW
  );
  assert_eq!(payload.subtype, "");
  assert!(payload.is_purchase_or_renewal());
  assert!(!payload.is_refund_or_revoke());

  let tx = payload.decode_transaction_info().unwrap();
  assert_eq!(tx.product_id, "com.audaos.audarecorder.vip.m2");
  let renewal = payload.decode_renewal_info().unwrap();
  assert_eq!(renewal.auto_renew_status, 1);

  // Missing data / signed fields are rejected with InvalidParam.
  let empty = rspay_apple::NotificationV2Payload::default();
  assert!(matches!(
    empty.decode_transaction_info(),
    Err(Error::InvalidParam(_))
  ));
  assert!(matches!(empty.decode_renewal_info(), Err(Error::InvalidParam(_))));

  // Refund / revoke classification and subtype constants.
  let refund = rspay_apple::NotificationV2Payload {
    notification_type: rspay_apple::notification_types::REFUND.into(),
    subtype: rspay_apple::notification_subtypes::VOLUNTARY.into(),
    ..Default::default()
  };
  assert!(refund.is_refund_or_revoke());
  assert!(!refund.is_purchase_or_renewal());
  let revoke = rspay_apple::NotificationV2Payload {
    notification_type: rspay_apple::notification_types::REVOKE.into(),
    ..Default::default()
  };
  assert!(revoke.is_refund_or_revoke());
  let subscribed = rspay_apple::NotificationV2Payload {
    notification_type: rspay_apple::notification_types::SUBSCRIBED.into(),
    subtype: rspay_apple::notification_subtypes::INITIAL_BUY.into(),
    ..Default::default()
  };
  assert!(subscribed.is_purchase_or_renewal());
  let one_time = rspay_apple::NotificationV2Payload {
    notification_type: rspay_apple::notification_types::ONE_TIME_CHARGE.into(),
    ..Default::default()
  };
  assert!(one_time.is_purchase_or_renewal());
}
