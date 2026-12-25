//! Cross-channel notification dispatch tests for Allinpay, Saobei, JD Pay and
//! Meituan through the same [`NotifyRouter`].

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_allinpay::{AllinpayClient, AllinpayConfig};
use rspay_core::crypto::{HashAlgorithm, RsaSigner};
use rspay_core::{Amount, NotifyEvent, NotifyRequest, PaymentChannel, TradeState};
use rspay_jdpay::crypto::decode_des_key;
use rspay_jdpay::sign;
use rspay_jdpay::{JdpayClient, JdpayConfig};
use rspay_meituan::{MeituanClient, MeituanConfig};
use rspay_notify::NotifyRouter;
use rspay_paypal::{PaypalClient, PaypalConfig};
use rspay_saobei::{SaobeiClient, SaobeiConfig};
use rspay_stripe::{StripeClient, StripeConfig, sign_payload};

const APP_PRIVATE: &str = include_str!("fixtures/app_private.pem");
const ALIPAY_PRIVATE: &str = include_str!("fixtures/alipay_private.pem");
const ALIPAY_PUBLIC: &str = include_str!("fixtures/alipay_public.pem");

const ALLINPAY_CUS_ID: &str = "1900000001";
const ALLINPAY_APP_ID: &str = "app_001";

const SAOBEI_INST_NO: &str = "INST_001";
const SAOBEI_MERCHANT_NO: &str = "MCH_001";
const SAOBEI_TERMINAL_ID: &str = "TERM_001";
const SAOBEI_ACCESS_TOKEN: &str = "TOKEN_ABC";

const JDPAY_MERCHANT: &str = "22294531";
const JDPAY_DES_KEY: &str = "ta4E/aspLA3lgFGKmNDNRYU92RkZ4w2t";
const JDPAY_MERCHANT_PRIVATE: &str = include_str!("fixtures/jdpay_merchant_private.pem");
const JDPAY_PLATFORM_PRIVATE: &str = include_str!("fixtures/jdpay_platform_private.pem");
const JDPAY_PLATFORM_PUBLIC: &str = include_str!("fixtures/jdpay_platform_public.pem");

const MEITUAN_APP_ID: &str = "mt_app";
const MEITUAN_APP_SECRET: &str = "mt_secret";
const MEITUAN_MERCHANT_ID: &str = "mt_mch";

fn allinpay_client() -> Arc<dyn PaymentChannel> {
  let config = AllinpayConfig::new(ALLINPAY_CUS_ID, ALLINPAY_APP_ID, APP_PRIVATE, ALIPAY_PUBLIC).unwrap();
  Arc::new(AllinpayClient::new(config).unwrap())
}

fn saobei_client() -> Arc<dyn PaymentChannel> {
  let config = SaobeiConfig::new(
    SAOBEI_INST_NO,
    "key",
    SAOBEI_MERCHANT_NO,
    SAOBEI_TERMINAL_ID,
    SAOBEI_ACCESS_TOKEN,
  )
  .unwrap();
  Arc::new(SaobeiClient::new(config).unwrap())
}

fn jdpay_client() -> Arc<dyn PaymentChannel> {
  let config = JdpayConfig::new(
    JDPAY_MERCHANT,
    JDPAY_DES_KEY,
    JDPAY_MERCHANT_PRIVATE,
    JDPAY_PLATFORM_PUBLIC,
  )
  .unwrap();
  Arc::new(JdpayClient::new(config).unwrap())
}

fn meituan_client() -> Arc<dyn PaymentChannel> {
  let config = MeituanConfig::new(MEITUAN_APP_ID, MEITUAN_APP_SECRET, MEITUAN_MERCHANT_ID).unwrap();
  Arc::new(MeituanClient::new(config).unwrap())
}

fn urlencode(input: &str) -> String {
  form_urlencoded::byte_serialize(input.as_bytes()).collect()
}

fn allinpay_notify(tamper: bool) -> NotifyRequest {
  let mut fields = BTreeMap::new();
  fields.insert("trxstatus".to_string(), "0000".to_string());
  fields.insert("reqsn".to_string(), "ORDER_ALLINPAY".to_string());
  fields.insert("trxid".to_string(), "TRX_ALLINPAY".to_string());
  fields.insert("chnltrxid".to_string(), "CHNL_ALLINPAY".to_string());
  fields.insert("trxamt".to_string(), "1234".to_string());
  fields.insert("trxcode".to_string(), "VSP001".to_string());
  let canonical = rspay_allinpay::canonicalize(&fields);
  let signer = RsaSigner::from_pem(ALIPAY_PRIVATE).unwrap();
  let signature = signer.sign(HashAlgorithm::Sha1, canonical.as_bytes()).unwrap();
  fields.insert("sign".to_string(), signature);
  let body = fields
    .iter()
    .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v)))
    .collect::<Vec<_>>()
    .join("&");
  let body = if tamper {
    body.replace("trxamt=1234", "trxamt=1")
  } else {
    body
  };
  NotifyRequest::new(std::collections::HashMap::new(), body.into_bytes())
}

fn saobei_notify(tamper: bool) -> NotifyRequest {
  let mut fields = BTreeMap::new();
  fields.insert("terminal_trace".to_string(), "ORDER_SAOBEI".to_string());
  fields.insert("out_trade_no".to_string(), "LC_SAOBEI".to_string());
  fields.insert("total_fee".to_string(), "321".to_string());
  fields.insert("trade_state".to_string(), "SUCCESS".to_string());
  fields.insert("pay_type".to_string(), "010".to_string());
  let signature = rspay_saobei::sign(&fields, SAOBEI_ACCESS_TOKEN);
  fields.insert("key_sign".to_string(), signature);
  if tamper {
    fields.insert("total_fee".to_string(), "1".to_string());
  }
  let body = serde_json::to_vec(&fields).unwrap();
  NotifyRequest::new(std::collections::HashMap::new(), body)
}

fn jdpay_notify(tamper: bool) -> NotifyRequest {
  let key = decode_des_key(JDPAY_DES_KEY).unwrap();
  let signer = RsaSigner::from_pem(JDPAY_PLATFORM_PRIVATE).unwrap();
  let inner = format!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?><jdpay><version>V2.0</version><merchant>{JDPAY_MERCHANT}</merchant><result><code>000000</code><desc>成功</desc></result><tradeNum>ORDER_JDPAY</tradeNum><orderId>JD_NOTIFY_1</orderId><tradeType>0</tradeType><amount>199</amount><currency>CNY</currency><tradeTime>20240101120000</tradeTime><status>2</status><payList><pay><payType>0</payType><amount>199</amount><currency>CNY</currency><tradeTime>20240101120000</tradeTime></pay></payList></jdpay>"
  );
  let signature = rspay_jdpay::crypto::sign(&signer, inner.as_bytes()).unwrap();
  let mut signed = sign::insert_sign(&inner, &signature).unwrap();
  if tamper {
    signed = signed.replace("<amount>199</amount>", "<amount>1</amount>");
  }
  let encrypt = rspay_jdpay::crypto::encrypt_envelope(&key, signed.as_bytes()).unwrap();
  let body = format!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?><jdpay><version>V2.0</version><merchant>{JDPAY_MERCHANT}</merchant><result><code>000000</code><desc>success</desc></result><encrypt>{encrypt}</encrypt></jdpay>"
  );
  NotifyRequest::new(std::collections::HashMap::new(), body.into_bytes())
}

fn meituan_notify(tamper: bool) -> NotifyRequest {
  let mut fields = BTreeMap::new();
  fields.insert("outTradeNo".to_string(), "ORDER_MEITUAN".to_string());
  fields.insert("transactionId".to_string(), "MT_NOTIFY_1".to_string());
  fields.insert("totalFee".to_string(), "199".to_string());
  fields.insert("orderStatus".to_string(), "ORDER_SUCCESS".to_string());
  fields.insert("channel".to_string(), "wx_scan_pay".to_string());
  fields.insert("notifyTime".to_string(), "20240101120000".to_string());
  let signature = rspay_meituan::sign(&fields, MEITUAN_APP_SECRET);
  fields.insert("sign".to_string(), signature);
  let body = fields
    .iter()
    .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v)))
    .collect::<Vec<_>>()
    .join("&");
  let body = if tamper {
    body.replace("totalFee=199", "totalFee=1")
  } else {
    body
  };
  NotifyRequest::new(std::collections::HashMap::new(), body.into_bytes())
}

#[tokio::test]
async fn allinpay_notify_dispatch_and_ack() {
  let seen: Arc<Mutex<Vec<NotifyEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let seen_clone = Arc::clone(&seen);
  let mut router = NotifyRouter::new();
  router.register("allinpay", allinpay_client(), move |event: NotifyEvent| {
    let seen = Arc::clone(&seen_clone);
    async move {
      seen.lock().unwrap().push(event);
      Ok(())
    }
  });

  let ack = router.handle("allinpay", &allinpay_notify(false)).await;
  assert_eq!(ack.status, 200);
  assert_eq!(ack.body, b"success");
  {
    let events = seen.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].channel, "allinpay");
    assert_eq!(events[0].out_trade_no, "ORDER_ALLINPAY");
    assert_eq!(events[0].trade_no.as_deref(), Some("TRX_ALLINPAY"));
    assert_eq!(events[0].state, TradeState::Paid);
    assert_eq!(events[0].total_amount, Some(Amount::from_cents(1234)));
  }

  let ack = router.handle("allinpay", &allinpay_notify(true)).await;
  assert_eq!(ack.body, b"fail");
  assert_eq!(seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn saobei_notify_dispatch_and_ack() {
  let seen: Arc<Mutex<Vec<NotifyEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let seen_clone = Arc::clone(&seen);
  let mut router = NotifyRouter::new();
  router.register("saobei", saobei_client(), move |event: NotifyEvent| {
    let seen = Arc::clone(&seen_clone);
    async move {
      seen.lock().unwrap().push(event);
      Ok(())
    }
  });

  let ack = router.handle("saobei", &saobei_notify(false)).await;
  assert_eq!(ack.status, 200);
  assert_eq!(ack.body, b"success");
  {
    let events = seen.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].channel, "saobei");
    assert_eq!(events[0].out_trade_no, "ORDER_SAOBEI");
    assert_eq!(events[0].trade_no.as_deref(), Some("LC_SAOBEI"));
    assert_eq!(events[0].state, TradeState::Paid);
    assert_eq!(events[0].total_amount, Some(Amount::from_cents(321)));
  }

  let ack = router.handle("saobei", &saobei_notify(true)).await;
  assert_eq!(ack.body, b"fail");
  assert_eq!(seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn jdpay_notify_dispatch_and_ack() {
  let seen: Arc<Mutex<Vec<NotifyEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let seen_clone = Arc::clone(&seen);
  let mut router = NotifyRouter::new();
  router.register("jdpay", jdpay_client(), move |event: NotifyEvent| {
    let seen = Arc::clone(&seen_clone);
    async move {
      seen.lock().unwrap().push(event);
      Ok(())
    }
  });

  let ack = router.handle("jdpay", &jdpay_notify(false)).await;
  assert_eq!(ack.status, 200);
  assert_eq!(ack.body, b"success");
  {
    let events = seen.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].channel, "jdpay");
    assert_eq!(events[0].out_trade_no, "ORDER_JDPAY");
    assert_eq!(events[0].trade_no.as_deref(), Some("JD_NOTIFY_1"));
    assert_eq!(events[0].state, TradeState::Paid);
    assert_eq!(events[0].total_amount, Some(Amount::from_cents(199)));
  }

  let ack = router.handle("jdpay", &jdpay_notify(true)).await;
  assert_eq!(ack.body, b"fail");
  assert_eq!(seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn meituan_notify_dispatch_and_ack() {
  let seen: Arc<Mutex<Vec<NotifyEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let seen_clone = Arc::clone(&seen);
  let mut router = NotifyRouter::new();
  router.register("meituan", meituan_client(), move |event: NotifyEvent| {
    let seen = Arc::clone(&seen_clone);
    async move {
      seen.lock().unwrap().push(event);
      Ok(())
    }
  });

  let ack = router.handle("meituan", &meituan_notify(false)).await;
  assert_eq!(ack.status, 200);
  assert_eq!(ack.body, br#"{"status":"SUCCESS"}"#);
  {
    let events = seen.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].channel, "meituan");
    assert_eq!(events[0].out_trade_no, "ORDER_MEITUAN");
    assert_eq!(events[0].trade_no.as_deref(), Some("MT_NOTIFY_1"));
    assert_eq!(events[0].state, TradeState::Paid);
    assert_eq!(events[0].total_amount, Some(Amount::from_cents(199)));
  }

  let ack = router.handle("meituan", &meituan_notify(true)).await;
  assert_eq!(ack.body, br#"{"status":"FAIL"}"#);
  assert_eq!(seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn handle_any_routes_across_more_channels() {
  let calls = Arc::new(AtomicUsize::new(0));
  let mut router = NotifyRouter::new();
  for (name, channel) in [
    ("allinpay", allinpay_client()),
    ("saobei", saobei_client()),
    ("jdpay", jdpay_client()),
    ("meituan", meituan_client()),
  ] {
    let calls = Arc::clone(&calls);
    router.register(name, channel, move |_event: NotifyEvent| {
      let calls = Arc::clone(&calls);
      async move {
        calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
      }
    });
  }

  let cases: [(&str, NotifyRequest); 4] = [
    ("allinpay", allinpay_notify(false)),
    ("saobei", saobei_notify(false)),
    ("jdpay", jdpay_notify(false)),
    ("meituan", meituan_notify(false)),
  ];
  for (expected, request) in cases {
    let (name, ack) = router.handle_any(&request).await;
    assert_eq!(name.as_deref(), Some(expected), "expected {expected} to verify");
    assert!(ack.is_success(), "{expected} ack status = {}", ack.status);
  }
  assert_eq!(calls.load(Ordering::SeqCst), 4);

  let (name, _ack) = router
    .handle_any(&NotifyRequest::new(
      std::collections::HashMap::new(),
      b"garbage".to_vec(),
    ))
    .await;
  assert_eq!(name, None);
  assert_eq!(calls.load(Ordering::SeqCst), 4);
}

#[tokio::test]
async fn typed_handlers_for_more_channels() {
  let allinpay_seen = Arc::new(Mutex::new(Vec::new()));
  let saobei_seen = Arc::new(Mutex::new(Vec::new()));
  let meituan_seen = Arc::new(Mutex::new(Vec::new()));

  let allinpay_typed = AllinpayClient::new(
    AllinpayConfig::new(ALLINPAY_CUS_ID, ALLINPAY_APP_ID, APP_PRIVATE, ALIPAY_PUBLIC).unwrap(),
  )
  .unwrap();
  let allinpay_for_handler = allinpay_typed.clone();
  let saobei_typed = SaobeiClient::new(
    SaobeiConfig::new(
      SAOBEI_INST_NO,
      "key",
      SAOBEI_MERCHANT_NO,
      SAOBEI_TERMINAL_ID,
      SAOBEI_ACCESS_TOKEN,
    )
    .unwrap(),
  )
  .unwrap();
  let saobei_for_handler = saobei_typed.clone();
  let meituan_typed =
    MeituanClient::new(MeituanConfig::new(MEITUAN_APP_ID, MEITUAN_APP_SECRET, MEITUAN_MERCHANT_ID).unwrap())
      .unwrap();
  let meituan_for_handler = meituan_typed.clone();

  let allinpay_seen_clone = Arc::clone(&allinpay_seen);
  let saobei_seen_clone = Arc::clone(&saobei_seen);
  let meituan_seen_clone = Arc::clone(&meituan_seen);
  let router = NotifyRouter::new()
    .with_typed_channel("allinpay", Arc::new(allinpay_typed), move |request, _event| {
      let seen = Arc::clone(&allinpay_seen_clone);
      let client = allinpay_for_handler.clone();
      async move {
        let data = client.parse_notify_data(&request.body)?;
        seen.lock().unwrap().push((data.reqsn, data.trxamt));
        Ok(())
      }
    })
    .with_typed_channel("saobei", Arc::new(saobei_typed), move |request, _event| {
      let seen = Arc::clone(&saobei_seen_clone);
      let client = saobei_for_handler.clone();
      async move {
        let data = client.parse_notify_data(&request.body)?;
        seen.lock().unwrap().push((data.terminal_trace, data.total_fee));
        Ok(())
      }
    })
    .with_typed_channel("meituan", Arc::new(meituan_typed), move |request, _event| {
      let seen = Arc::clone(&meituan_seen_clone);
      let client = meituan_for_handler.clone();
      async move {
        let data = client.parse_notify(&request.body)?;
        seen.lock().unwrap().push((data.out_trade_no, data.total_fee));
        Ok(())
      }
    });

  assert!(
    router
      .handle("allinpay", &allinpay_notify(false))
      .await
      .is_success()
  );
  assert!(router.handle("saobei", &saobei_notify(false)).await.is_success());
  assert!(
    router
      .handle("meituan", &meituan_notify(false))
      .await
      .is_success()
  );

  // Tampered notifications never reach the typed handlers.
  assert_eq!(
    router.handle("allinpay", &allinpay_notify(true)).await.body,
    b"fail"
  );
  assert_eq!(router.handle("saobei", &saobei_notify(true)).await.body, b"fail");
  assert_eq!(
    router.handle("meituan", &meituan_notify(true)).await.body,
    br#"{"status":"FAIL"}"#
  );

  assert_eq!(
    *allinpay_seen.lock().unwrap(),
    vec![("ORDER_ALLINPAY".to_string(), "1234".to_string())]
  );
  assert_eq!(
    *saobei_seen.lock().unwrap(),
    vec![("ORDER_SAOBEI".to_string(), "321".to_string())]
  );
  assert_eq!(
    *meituan_seen.lock().unwrap(),
    vec![("ORDER_MEITUAN".to_string(), "199".to_string())]
  );
}

const PAYPAL_CLIENT_ID: &str = "client-id-123";
const PAYPAL_CLIENT_SECRET: &str = "client-secret-456";
const PAYPAL_WEBHOOK_ID: &str = "WH-123456789";
const PAYPAL_TOKEN_RESPONSE: &str = r#"{"scope":"https://uri.paypal.com/services/payments/payment","access_token":"A21AA-token","token_type":"Bearer","app_id":"APP-80W284485P519543T","expires_in":32400,"nonce":"nonce"}"#;

#[derive(Clone)]
struct PaypalMockState {
  captured: Arc<Mutex<Vec<(String, String)>>>,
  responses: Arc<Mutex<Vec<(u16, String)>>>,
}

async fn paypal_mock(mut req: Request) -> Response {
  let state = req.require_state::<PaypalMockState>().unwrap();
  let path = req.uri().path().to_string();
  let body = req.bytes().await.unwrap();
  state
    .captured
    .lock()
    .unwrap()
    .push((path, String::from_utf8_lossy(&body).into_owned()));
  let (status, response) = {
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
    .body(desirable::Body::from(response))
    .unwrap()
}

fn paypal_notify(event_id: &str) -> NotifyRequest {
  let event = serde_json::json!({
    "id": event_id,
    "create_time": "2024-01-01T12:00:00Z",
    "resource_type": "capture",
    "event_type": "PAYMENT.CAPTURE.COMPLETED",
    "resource": {
      "id": "CAPTURE-1",
      "status": "COMPLETED",
      "invoice_id": "ORDER_PAYPAL",
      "amount": { "currency_code": "USD", "value": "8.00" }
    }
  });
  let mut headers = std::collections::HashMap::new();
  headers.insert("PAYPAL-AUTH-ALGO".to_string(), "SHA256withRSA".to_string());
  headers.insert(
    "PAYPAL-CERT-URL".to_string(),
    "https://api.paypal.com/cert".to_string(),
  );
  headers.insert("PAYPAL-TRANSMISSION-ID".to_string(), "tx-1".to_string());
  headers.insert("PAYPAL-TRANSMISSION-SIG".to_string(), "sig".to_string());
  headers.insert(
    "PAYPAL-TRANSMISSION-TIME".to_string(),
    "2024-01-01T12:00:00Z".to_string(),
  );
  NotifyRequest::new(headers, serde_json::to_vec(&event).unwrap())
}

#[tokio::test]
async fn paypal_webhook_dispatch_via_router() {
  let captured = Arc::new(Mutex::new(Vec::new()));
  let responses = Arc::new(Mutex::new(vec![
    (200, PAYPAL_TOKEN_RESPONSE.to_string()),
    (200, r#"{"verification_status":"SUCCESS"}"#.to_string()),
    (200, r#"{"verification_status":"FAILURE"}"#.to_string()),
  ]));
  let state = PaypalMockState {
    captured: Arc::clone(&captured),
    responses,
  };
  let mut app = Router::new().with_state(state);
  app.fallback(paypal_mock);
  let server = TestServer::spawn(app).await;
  let base = format!("http://{}", server.addr());

  let config = PaypalConfig::new(PAYPAL_CLIENT_ID, PAYPAL_CLIENT_SECRET)
    .unwrap()
    .base_url(&base)
    .webhook_id(PAYPAL_WEBHOOK_ID)
    .auto_refresh_token(false);
  let client = PaypalClient::new(config).await.unwrap();

  let seen: Arc<Mutex<Vec<NotifyEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let seen_clone = Arc::clone(&seen);
  let mut router = NotifyRouter::new();
  router.register("paypal", Arc::new(client), move |event: NotifyEvent| {
    let seen = Arc::clone(&seen_clone);
    async move {
      seen.lock().unwrap().push(event);
      Ok(())
    }
  });

  // Successful verification: handler runs and PayPal's "OK" ack is returned.
  let ack = router.handle("paypal", &paypal_notify("WH-EVT-1")).await;
  assert_eq!(ack.status, 200);
  assert_eq!(ack.body, b"OK");
  {
    let events = seen.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].channel, "paypal");
    assert_eq!(events[0].event_type, "PAYMENT.CAPTURE.COMPLETED");
    assert_eq!(events[0].out_trade_no, "ORDER_PAYPAL");
    assert_eq!(events[0].trade_no.as_deref(), Some("CAPTURE-1"));
    assert_eq!(events[0].state, TradeState::Paid);
    assert_eq!(events[0].total_amount, Some(Amount::from_cents(800)));
    assert_eq!(events[0].notify_id.as_deref(), Some("WH-EVT-1"));
  }

  // Failed verification: failure ack ("FAIL", HTTP 400) and no handler call.
  let ack = router.handle("paypal", &paypal_notify("WH-EVT-2")).await;
  assert_eq!(ack.status, 400);
  assert_eq!(ack.body, b"FAIL");
  assert_eq!(seen.lock().unwrap().len(), 1);

  // `dispatch` surfaces the signature error.
  let err = router
    .dispatch("paypal", &paypal_notify("WH-EVT-3"))
    .await
    .unwrap_err();
  assert!(matches!(err, rspay_core::Error::Signature(_)), "got {err:?}");

  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[0].0, "/v1/oauth2/token");
    assert_eq!(captured[1].0, "/v1/notifications/verify-webhook-signature");
    let body: serde_json::Value = serde_json::from_str(&captured[1].1).unwrap();
    assert_eq!(body["webhook_id"], PAYPAL_WEBHOOK_ID);
    assert_eq!(body["webhook_event"]["event_type"], "PAYMENT.CAPTURE.COMPLETED");
    assert_eq!(captured[2].0, "/v1/notifications/verify-webhook-signature");
  }

  server.shutdown().await.unwrap();
}

const STRIPE_WEBHOOK_SECRET: &str = "whsec_test_secret";

fn stripe_notify(event_id: &str, out_trade_no: &str, tamper: bool) -> NotifyRequest {
  let event = serde_json::json!({
    "id": event_id,
    "object": "event",
    "api_version": "2026-09-30.endive",
    "created": 1_735_689_900,
    "type": "payment_intent.succeeded",
    "livemode": false,
    "pending_webhooks": 1,
    "data": {
      "object": {
        "id": "pi_3Notify",
        "object": "payment_intent",
        "amount": 800,
        "amount_received": 800,
        "currency": "usd",
        "status": "succeeded",
        "metadata": { "out_trade_no": out_trade_no },
        "created": 1_735_689_600
      }
    }
  });
  let body = serde_json::to_vec(&event).unwrap();
  let header = sign_payload(chrono::Utc::now().timestamp(), &body, STRIPE_WEBHOOK_SECRET);
  let body = if tamper {
    let mut forged = event.clone();
    forged["data"]["object"]["amount"] = serde_json::json!(1);
    serde_json::to_vec(&forged).unwrap()
  } else {
    body
  };
  let mut headers = std::collections::HashMap::new();
  headers.insert("Stripe-Signature".to_string(), header);
  NotifyRequest::new(headers, body)
}

#[tokio::test]
async fn stripe_webhook_dispatch_via_router() {
  let config = StripeConfig::new("sk_test_123")
    .unwrap()
    .webhook_secret(STRIPE_WEBHOOK_SECRET);
  let client = StripeClient::new(config).unwrap();

  let seen: Arc<Mutex<Vec<NotifyEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let seen_clone = Arc::clone(&seen);
  let mut router = NotifyRouter::new();
  router.register("stripe", Arc::new(client), move |event: NotifyEvent| {
    let seen = Arc::clone(&seen_clone);
    async move {
      seen.lock().unwrap().push(event);
      Ok(())
    }
  });

  // Valid signature: handler runs, Stripe receives HTTP 200 "OK".
  let ack = router
    .handle("stripe", &stripe_notify("evt_stripe_1", "ORDER_STRIPE", false))
    .await;
  assert_eq!(ack.status, 200);
  assert_eq!(ack.body, b"OK");
  {
    let events = seen.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].channel, "stripe");
    assert_eq!(events[0].event_type, "payment_intent.succeeded");
    assert_eq!(events[0].out_trade_no, "ORDER_STRIPE");
    assert_eq!(events[0].trade_no.as_deref(), Some("pi_3Notify"));
    assert_eq!(events[0].state, TradeState::Paid);
    assert_eq!(events[0].total_amount, Some(Amount::from_cents(800)));
    assert_eq!(events[0].notify_id.as_deref(), Some("evt_stripe_1"));
  }

  // Tampered body: rejected with HTTP 400 "FAIL" and the handler is not called.
  let ack = router
    .handle("stripe", &stripe_notify("evt_stripe_2", "ORDER_STRIPE", true))
    .await;
  assert_eq!(ack.status, 400);
  assert_eq!(ack.body, b"FAIL");
  assert_eq!(seen.lock().unwrap().len(), 1);

  // `dispatch` surfaces the signature error.
  let err = router
    .dispatch("stripe", &stripe_notify("evt_stripe_3", "ORDER_STRIPE", true))
    .await
    .unwrap_err();
  assert!(matches!(err, rspay_core::Error::Signature(_)), "got {err:?}");
}
