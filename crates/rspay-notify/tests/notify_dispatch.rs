//! Integration tests for `rspay-notify` using real channel clients and Axum.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::routing::post;
use rspay_alipay::{AlipayClient, AlipayConfig};
use rspay_core::crypto::{HashAlgorithm, RsaSigner};
use rspay_core::{Amount, Error, NotifyEvent, NotifyRequest, PaymentChannel, TradeState};
use rspay_notify::NotifyRouter;
use rspay_notify::axum_handler::{notify_handler, notify_router};
use rspay_wechat::v2::{SignType, WechatV2Client, WechatV2Config, sign_params, to_xml};

const APP_PRIVATE: &str = include_str!("../../rspay-alipay/tests/fixtures/app_private.pem");
const ALIPAY_PUBLIC: &str = include_str!("../../rspay-alipay/tests/fixtures/alipay_public.pem");
const ALIPAY_PRIVATE: &str = include_str!("../../rspay-alipay/tests/fixtures/alipay_private.pem");

const WX_APP_ID: &str = "wx1234567890abcdef";
const WX_MCH_ID: &str = "1900000001";
const WX_API_KEY: &str = "0123456789ABCDEF0123456789ABCDEF";

fn alipay_client() -> Arc<dyn PaymentChannel> {
  let config = AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC).unwrap();
  Arc::new(AlipayClient::new(config).unwrap())
}

fn wechat_v2_client() -> Arc<dyn PaymentChannel> {
  let config = WechatV2Config::new(WX_APP_ID, WX_MCH_ID, WX_API_KEY).unwrap();
  Arc::new(WechatV2Client::new(config).unwrap())
}

fn alipay_notify_body(tamper: bool) -> Vec<u8> {
  let mut params: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
  params.insert("notify_time".into(), "2024-01-01 12:00:00".into());
  params.insert("notify_type".into(), "trade_status_sync".into());
  params.insert("notify_id".into(), "2024010100000001".into());
  params.insert("app_id".into(), "2021000000000001".into());
  params.insert("charset".into(), "utf-8".into());
  params.insert("version".into(), "1.0".into());
  params.insert("sign_type".into(), "RSA2".into());
  params.insert("trade_no".into(), "2024010122001".into());
  params.insert("out_trade_no".into(), "ORDER_NOTIFY_1".into());
  params.insert("trade_status".into(), "TRADE_SUCCESS".into());
  params.insert("total_amount".into(), "99.90".into());

  let signer = RsaSigner::from_pem(ALIPAY_PRIVATE).unwrap();
  let mut sign_content = params.clone();
  sign_content.remove("sign_type");
  let sign = signer
    .sign(
      HashAlgorithm::Sha256,
      rspay_alipay::canonicalize(&sign_content).as_bytes(),
    )
    .unwrap();
  params.insert("sign".into(), sign);

  let body = params
    .iter()
    .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v)))
    .collect::<Vec<_>>()
    .join("&");
  if tamper {
    body.replace("99.90", "0.01").into_bytes()
  } else {
    body.into_bytes()
  }
}

fn wechat_v2_notify_body(tamper: bool) -> Vec<u8> {
  let mut fields = std::collections::BTreeMap::new();
  fields.insert("return_code".into(), "SUCCESS".into());
  fields.insert("result_code".into(), "SUCCESS".into());
  fields.insert("appid".into(), WX_APP_ID.into());
  fields.insert("mch_id".into(), WX_MCH_ID.into());
  fields.insert("nonce_str".into(), "nonce123".into());
  fields.insert("openid".into(), "openid_1".into());
  fields.insert("trade_type".into(), "JSAPI".into());
  fields.insert("bank_type".into(), "OTHERS".into());
  fields.insert("total_fee".into(), "1".into());
  fields.insert("cash_fee".into(), "1".into());
  fields.insert("transaction_id".into(), "4200000001".into());
  fields.insert("out_trade_no".into(), "ORDER_NOTIFY_2".into());
  fields.insert("time_end".into(), "20240101120000".into());
  let sign = sign_params(&fields, SignType::Md5, WX_API_KEY).unwrap();
  fields.insert("sign".into(), sign);
  let xml = to_xml(&fields);
  if tamper {
    xml
      .replace("<total_fee>1</total_fee>", "<total_fee>2</total_fee>")
      .into_bytes()
  } else {
    xml.into_bytes()
  }
}

fn urlencode(input: &str) -> String {
  form_urlencoded::byte_serialize(input.as_bytes()).collect()
}

fn request(body: Vec<u8>) -> NotifyRequest {
  NotifyRequest::new(std::collections::HashMap::default(), body)
}

#[tokio::test]
async fn dispatch_alipay_returns_success_ack_and_calls_handler() {
  let seen: Arc<Mutex<Vec<NotifyEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let seen_clone = Arc::clone(&seen);
  let mut router = NotifyRouter::new();
  router.register("alipay", alipay_client(), move |event: NotifyEvent| {
    let seen = Arc::clone(&seen_clone);
    async move {
      seen.lock().unwrap().push(event);
      Ok(())
    }
  });

  let ack = router.handle("alipay", &request(alipay_notify_body(false))).await;
  assert_eq!(ack.status, 200);
  assert_eq!(ack.body, b"success");
  assert!(ack.content_type.starts_with("text/plain"));

  let events = seen.lock().unwrap();
  assert_eq!(events.len(), 1);
  assert_eq!(events[0].channel, "alipay");
  assert_eq!(events[0].out_trade_no, "ORDER_NOTIFY_1");
  assert_eq!(events[0].trade_no.as_deref(), Some("2024010122001"));
  assert_eq!(events[0].state, TradeState::Paid);
  assert_eq!(events[0].total_amount, Some(Amount::from_cents(9990)));
}

#[tokio::test]
async fn dispatch_alipay_tampered_returns_failure_ack_and_skips_handler() {
  let calls = Arc::new(AtomicUsize::new(0));
  let calls_clone = Arc::clone(&calls);
  let mut router = NotifyRouter::new();
  router.register("alipay", alipay_client(), move |_event: NotifyEvent| {
    let calls = Arc::clone(&calls_clone);
    async move {
      calls.fetch_add(1, Ordering::SeqCst);
      Ok(())
    }
  });

  let ack = router.handle("alipay", &request(alipay_notify_body(true))).await;
  assert_eq!(ack.status, 200);
  assert_eq!(ack.body, b"failure");
  assert_eq!(calls.load(Ordering::SeqCst), 0);

  // `dispatch` exposes the verification error instead of an ack.
  let err = router
    .dispatch("alipay", &request(alipay_notify_body(true)))
    .await
    .unwrap_err();
  assert!(matches!(err, Error::Signature(_)), "got {err:?}");
}

#[tokio::test]
async fn handler_error_returns_failure_ack() {
  let mut router = NotifyRouter::new();
  router.register("alipay", alipay_client(), |_event: NotifyEvent| async {
    Err(Error::invalid_param("order not found"))
  });

  let ack = router.handle("alipay", &request(alipay_notify_body(false))).await;
  assert_eq!(ack.body, b"failure");
}

#[tokio::test]
async fn dispatch_wechat_v2_returns_xml_ack() {
  let mut router = NotifyRouter::new();
  router.register("wechat", wechat_v2_client(), |event: NotifyEvent| async move {
    assert_eq!(event.channel, "wechat");
    assert_eq!(event.out_trade_no, "ORDER_NOTIFY_2");
    assert_eq!(event.state, TradeState::Paid);
    assert_eq!(event.total_amount, Some(Amount::from_cents(1)));
    Ok(())
  });

  let ack = router
    .handle("wechat", &request(wechat_v2_notify_body(false)))
    .await;
  assert_eq!(ack.status, 200);
  assert!(ack.content_type.starts_with("text/xml"));
  let body = String::from_utf8(ack.body).unwrap();
  assert_eq!(
    body,
    "<xml><return_code><![CDATA[SUCCESS]]></return_code><return_msg><![CDATA[OK]]></return_msg></xml>"
  );

  let failure = router
    .handle("wechat", &request(wechat_v2_notify_body(true)))
    .await;
  let failure_body = String::from_utf8(failure.body).unwrap();
  assert!(failure_body.contains("<return_code><![CDATA[FAIL]]></return_code>"));
}

#[tokio::test]
async fn unknown_channel_returns_404() {
  let router = NotifyRouter::new();
  let ack = router.handle("nope", &request(b"x".to_vec())).await;
  assert_eq!(ack.status, 404);
  let err = router
    .dispatch("nope", &request(b"x".to_vec()))
    .await
    .unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)), "got {err:?}");
}

#[tokio::test]
async fn handle_any_tries_registered_channels() {
  let mut router = NotifyRouter::new();
  router.register_channel("alipay", alipay_client());
  router.register_channel("wechat", wechat_v2_client());

  let (name, ack) = router.handle_any(&request(alipay_notify_body(false))).await;
  assert_eq!(name.as_deref(), Some("alipay"));
  assert_eq!(ack.body, b"success");

  let (name, ack) = router.handle_any(&request(wechat_v2_notify_body(false))).await;
  assert_eq!(name.as_deref(), Some("wechat"));
  assert!(String::from_utf8_lossy(&ack.body).contains("SUCCESS"));

  let (name, ack) = router.handle_any(&request(b"garbage".to_vec())).await;
  assert_eq!(name, None);
  assert_ne!(ack.body, b"success");
  assert!(!String::from_utf8_lossy(&ack.body).contains("SUCCESS"));
}

#[tokio::test]
async fn router_register_and_remove() {
  let mut router = NotifyRouter::new();
  router.register_channel("alipay", alipay_client());
  assert!(router.contains("alipay"));
  assert_eq!(router.channel_names(), vec!["alipay"]);
  assert!(router.channel("alipay").is_some());
  assert!(router.remove("alipay").is_some());
  assert!(!router.contains("alipay"));
  assert!(router.remove("alipay").is_none());
}

#[tokio::test]
async fn axum_router_dispatches_by_path_and_fixed_handler() {
  let mut notify = NotifyRouter::new();
  notify.register("alipay", alipay_client(), |_event: NotifyEvent| async { Ok(()) });
  notify.register("wechat", wechat_v2_client(), |_event: NotifyEvent| async {
    Ok(())
  });
  let notify = Arc::new(notify);

  let app = Router::new()
    .merge(notify_router("/notify", Arc::clone(&notify)))
    .route(
      "/fixed/alipay",
      post(notify_handler("alipay", Arc::clone(&notify))),
    );

  let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
  let addr = listener.local_addr().unwrap();
  tokio::spawn(async move {
    axum::serve(listener, app).await.unwrap();
  });
  let base = format!("http://{addr}");
  let client = reqwest::Client::new();

  // Dynamic path dispatch: /notify/alipay
  let resp = client
    .post(format!("{base}/notify/alipay"))
    .header("content-type", "application/x-www-form-urlencoded")
    .body(alipay_notify_body(false))
    .send()
    .await
    .unwrap();
  assert_eq!(resp.status(), 200);
  assert_eq!(resp.text().await.unwrap(), "success");

  // Dynamic path dispatch: /notify/wechat
  let resp = client
    .post(format!("{base}/notify/wechat"))
    .header("content-type", "text/xml")
    .body(wechat_v2_notify_body(false))
    .send()
    .await
    .unwrap();
  assert_eq!(resp.status(), 200);
  let body = resp.text().await.unwrap();
  assert!(body.contains("<return_code><![CDATA[SUCCESS]]></return_code>"));

  // Tampered body: failure acknowledgement, still HTTP 200 for alipay.
  let resp = client
    .post(format!("{base}/notify/alipay"))
    .body(alipay_notify_body(true))
    .send()
    .await
    .unwrap();
  assert_eq!(resp.status(), 200);
  assert_eq!(resp.text().await.unwrap(), "failure");

  // Fixed-channel handler.
  let resp = client
    .post(format!("{base}/fixed/alipay"))
    .body(alipay_notify_body(false))
    .send()
    .await
    .unwrap();
  assert_eq!(resp.status(), 200);
  assert_eq!(resp.text().await.unwrap(), "success");

  // Unknown channel -> 404.
  let resp = client
    .post(format!("{base}/notify/unknown"))
    .body("x")
    .send()
    .await
    .unwrap();
  assert_eq!(resp.status(), 404);
}
