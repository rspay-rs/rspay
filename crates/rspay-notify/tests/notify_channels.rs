//! Cross-channel notification dispatch tests: WeChat Pay v3, Douyin, CMB,
//! Lakala, QQ and Alipay v3 wired through the same [`NotifyRouter`].

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use rspay_alipay::v3::AlipayV3Client;
use rspay_alipay::{AlipayClient, AlipayConfig};
use rspay_cmbpay::crypto::{build_sign_string, load_private_key_hex as load_cmb_private, sign_base64};
use rspay_cmbpay::{CmbpayClient, CmbpayConfig};
use rspay_core::crypto::{HashAlgorithm, RsaSigner, aes256_gcm_encrypt, aes256_gcm_encrypt_any_nonce};
use rspay_core::{Amount, NotifyEvent, NotifyRequest, PaymentChannel, TradeState};
use rspay_douyin::sign::NotifyResource as DouyinNotifyResource;
use rspay_douyin::{DouyinClient, DouyinConfig};
use rspay_lakala::{LakalaClient, LakalaConfig};
use rspay_notify::desirable_handler::{notify_any_handler, notify_any_router, notify_router};
use rspay_notify::{
  IdempotencyStore, MemoryIdempotencyStore, NotifyRouter, RetryPolicy, channel_from_path, idempotency_key,
};
use rspay_qq::sign::{SignType as QqSignType, sign_params as qq_sign_params};
use rspay_qq::xml::to_xml;
use rspay_qq::{QqClient, QqConfig};
use rspay_wechat::sign::NotifyResource as WechatNotifyResource;
use rspay_wechat::v2::{
  SignType as WechatV2SignType, WechatV2Client, WechatV2Config, sign_params as wechat_v2_sign_params,
  to_xml as wechat_v2_to_xml,
};
use rspay_wechat::{WechatClient, WechatConfig};

const APP_PRIVATE: &str = include_str!("fixtures/app_private.pem");
const ALIPAY_PUBLIC: &str = include_str!("fixtures/alipay_public.pem");
const ALIPAY_PRIVATE: &str = include_str!("fixtures/alipay_private.pem");

const WX_MCH_ID: &str = "1900000001";
const WX_APP_ID: &str = "wx1234567890abcdef";
const WX_SERIAL_NO: &str = "MERCHANT_SERIAL_001";
const WX_PLATFORM_SERIAL: &str = "PLATFORM_SERIAL_001";
const WX_API_V3_KEY: &str = "0123456789ABCDEF0123456789ABCDEF";
const WX_MERCHANT_PRIVATE: &str = include_str!("fixtures/wechat_merchant_private.pem");
const WX_PLATFORM_PRIVATE: &str = include_str!("fixtures/wechat_platform_private.pem");
const WX_PLATFORM_PUBLIC: &str = include_str!("fixtures/wechat_platform_public.pem");

const DY_MCH_ID: &str = "1900000001";
const DY_APP_ID: &str = "dy1234567890abcdef";
const DY_SERIAL_NO: &str = "MERCHANT_SERIAL_001";
const DY_PLATFORM_SERIAL: &str = "PLATFORM_SERIAL_001";
const DY_API_KEY: &str = "0123456789ABCDEF0123456789ABCDEF";
const DY_MERCHANT_PRIVATE: &str = include_str!("fixtures/douyin_merchant_private.pem");
const DY_PLATFORM_PRIVATE: &str = include_str!("fixtures/douyin_platform_private.pem");
const DY_PLATFORM_PUBLIC: &str = include_str!("fixtures/douyin_platform_public.pem");

const CMB_APP_ID: &str = "cmb_app";
const CMB_APP_SECRET: &str = "cmb_secret";
const CMB_MER_ID: &str = "MER_001";
const CMB_PRIVATE_HEX: &str = include_str!("fixtures/cmb_private.hex");
const CMB_PUBLIC_B64: &str = include_str!("fixtures/cmb_public.b64");
const CMB_MERCHANT_PRIVATE_HEX: &str = include_str!("fixtures/sm2_private.hex");

const LAKALA_PARTNER: &str = "PARTNER123";
const LAKALA_CREDENTIAL: &str = "cred123";

const QQ_MCH_ID: &str = "1368139502";
const QQ_API_KEY: &str = "GFDS8j98rewnmgl45wHTt980jg543abc";

const ALIPAY_APP_ID: &str = "2021000000000001";

const WX_V2_APP_ID: &str = "wx1234567890abcdef";
const WX_V2_MCH_ID: &str = "1900000001";
const WX_V2_API_KEY: &str = "0123456789abcdef0123456789abcdef";

fn wechat_v3_client() -> Arc<dyn PaymentChannel> {
  let config = WechatConfig::new(
    WX_MCH_ID,
    WX_APP_ID,
    WX_SERIAL_NO,
    WX_API_V3_KEY,
    WX_MERCHANT_PRIVATE,
  )
  .unwrap()
  .with_platform_key(WX_PLATFORM_SERIAL, WX_PLATFORM_PUBLIC)
  .unwrap();
  Arc::new(WechatClient::new(config).unwrap())
}

fn douyin_client() -> Arc<dyn PaymentChannel> {
  let config = DouyinConfig::new(DY_MCH_ID, DY_SERIAL_NO, DY_API_KEY, DY_MERCHANT_PRIVATE)
    .unwrap()
    .app_id(DY_APP_ID)
    .with_platform_key(DY_PLATFORM_SERIAL, DY_PLATFORM_PUBLIC)
    .unwrap();
  Arc::new(DouyinClient::new(config).unwrap())
}

fn cmbpay_client() -> Arc<dyn PaymentChannel> {
  let config = CmbpayConfig::new(
    CMB_APP_ID,
    CMB_APP_SECRET,
    CMB_MER_ID,
    CMB_MERCHANT_PRIVATE_HEX,
    CMB_PUBLIC_B64,
  )
  .unwrap();
  Arc::new(CmbpayClient::new(config).unwrap())
}

fn lakala_client() -> Arc<dyn PaymentChannel> {
  let config = LakalaConfig::new(LAKALA_PARTNER, LAKALA_CREDENTIAL).unwrap();
  Arc::new(LakalaClient::new(config).unwrap())
}

fn qq_client() -> Arc<dyn PaymentChannel> {
  let config = QqConfig::new(QQ_MCH_ID, QQ_API_KEY).unwrap();
  Arc::new(QqClient::new(config).unwrap())
}

fn alipay_client() -> Arc<dyn PaymentChannel> {
  let config = AlipayConfig::new(ALIPAY_APP_ID, APP_PRIVATE, ALIPAY_PUBLIC).unwrap();
  Arc::new(AlipayClient::new(config).unwrap())
}

fn alipay_v3_client() -> Arc<dyn PaymentChannel> {
  let config = AlipayConfig::new(ALIPAY_APP_ID, APP_PRIVATE, ALIPAY_PUBLIC).unwrap();
  Arc::new(AlipayV3Client::new(config).unwrap())
}

fn wechat_v2_client() -> Arc<dyn PaymentChannel> {
  let config = WechatV2Config::new(WX_V2_APP_ID, WX_V2_MCH_ID, WX_V2_API_KEY).unwrap();
  Arc::new(WechatV2Client::new(config).unwrap())
}

fn wechat_v3_notify(tamper: bool) -> NotifyRequest {
  let plaintext = r#"{"appid":"wx1234567890abcdef","mchid":"1900000001","out_trade_no":"ORDER_WX_V3","transaction_id":"4200000099","trade_type":"NATIVE","trade_state":"SUCCESS","trade_state_desc":"支付成功","success_time":"2024-01-01T12:00:00+08:00","payer":{"openid":"o1"},"amount":{"total":123,"payer_total":123,"currency":"CNY"}}"#;
  let nonce = "0123456789ab";
  let aad = "transaction";
  let ciphertext = aes256_gcm_encrypt(
    WX_API_V3_KEY.as_bytes(),
    nonce.as_bytes(),
    aad.as_bytes(),
    plaintext.as_bytes(),
  )
  .unwrap();
  let resource = WechatNotifyResource {
    algorithm: "AEAD_AES_256_GCM".into(),
    original_type: Some("transaction".into()),
    ciphertext: BASE64.encode(&ciphertext),
    associated_data: aad.into(),
    nonce: nonce.into(),
  };
  let body = serde_json::json!({
    "id": "EV-WX-001",
    "create_time": "2024-01-01T12:00:01+08:00",
    "resource_type": "encrypt-resource",
    "event_type": "TRANSACTION.SUCCESS",
    "summary": "支付成功",
    "resource": resource,
  })
  .to_string();
  let timestamp = chrono::Utc::now().timestamp().to_string();
  let notify_nonce = "notifynonce";
  let message = format!("{timestamp}\n{notify_nonce}\n{body}\n");
  let signature = RsaSigner::from_pem(WX_PLATFORM_PRIVATE)
    .unwrap()
    .sign(HashAlgorithm::Sha256, message.as_bytes())
    .unwrap();
  let mut headers = HashMap::new();
  headers.insert("wechatpay-timestamp".into(), timestamp);
  headers.insert("wechatpay-nonce".into(), notify_nonce.into());
  headers.insert("wechatpay-signature".into(), signature);
  headers.insert("wechatpay-serial".into(), WX_PLATFORM_SERIAL.into());
  headers.insert(
    "wechatpay-signature-type".into(),
    "WECHATPAY2-SHA256-RSA2048".into(),
  );
  let body = if tamper {
    body.replace("TRANSACTION.SUCCESS", "TRANSACTION.FAIL")
  } else {
    body
  };
  NotifyRequest::new(headers, body.into_bytes())
}

fn douyin_notify(tamper: bool) -> NotifyRequest {
  let plaintext = r#"{"mchid":"1900000001","appid":"dy1234567890abcdef","out_trade_no":"ORDER_DY","transaction_id":"dy_tx_099","trade_type":"NATIVE","trade_state":"SUCCESS","trade_state_desc":"支付成功","success_time":"2024-01-01T12:00:00+08:00","payer":{"openid":"o1"},"amount":{"total":456,"currency":"CNY"}}"#;
  let nonce = "0123456789abcdef";
  let aad = "transaction";
  let ciphertext = aes256_gcm_encrypt_any_nonce(
    DY_API_KEY.as_bytes(),
    nonce.as_bytes(),
    aad.as_bytes(),
    plaintext.as_bytes(),
  )
  .unwrap();
  let resource = DouyinNotifyResource {
    algorithm: "AEAD_AES_256_GCM".into(),
    original_type: Some("transaction".into()),
    ciphertext: BASE64.encode(&ciphertext),
    associated_data: aad.into(),
    nonce: nonce.into(),
    mchid: Some(DY_MCH_ID.into()),
  };
  let body = serde_json::json!({
    "id": "EV-DY-001",
    "create_time": "2024-01-01T12:00:01+08:00",
    "resource_type": "encrypt-resource",
    "event_type": "TRANSACTION.SUCCESS",
    "summary": "支付成功",
    "resource": resource,
  })
  .to_string();
  let timestamp = chrono::Utc::now().timestamp().to_string();
  let notify_nonce = "notifynonce";
  let message = format!("{timestamp}\n{notify_nonce}\n{body}\n");
  let signature = RsaSigner::from_pem(DY_PLATFORM_PRIVATE)
    .unwrap()
    .sign(HashAlgorithm::Sha256, message.as_bytes())
    .unwrap();
  let mut headers = HashMap::new();
  headers.insert("douyinpay-timestamp".into(), timestamp);
  headers.insert("douyinpay-nonce".into(), notify_nonce.into());
  headers.insert("douyinpay-signature".into(), signature);
  headers.insert("douyinpay-serial".into(), DY_PLATFORM_SERIAL.into());
  let body = if tamper {
    body.replace("TRANSACTION.SUCCESS", "TRANSACTION.FAIL")
  } else {
    body
  };
  NotifyRequest::new(headers, body.into_bytes())
}

fn cmbpay_notify(tamper: bool) -> NotifyRequest {
  let mut fields = BTreeMap::new();
  fields.insert("merId".to_string(), CMB_MER_ID.to_string());
  fields.insert("orderId".to_string(), "ORDER_CMB".to_string());
  fields.insert("cmbOrderId".to_string(), "CMB_ORDER_1".to_string());
  fields.insert("txnAmt".to_string(), "789".to_string());
  fields.insert("tradeState".to_string(), "S".to_string());
  fields.insert("currencyCode".to_string(), "156".to_string());
  let signer = load_cmb_private(CMB_PRIVATE_HEX.trim()).unwrap();
  let signature = sign_base64(&signer, &build_sign_string(&fields)).unwrap();
  fields.insert("sign".to_string(), signature);
  let mut serializer = form_urlencoded::Serializer::new(String::new());
  for (key, value) in &fields {
    serializer.append_pair(key, value);
  }
  let mut body = serializer.finish();
  if tamper {
    body = body.replace("789", "111");
  }
  NotifyRequest::new(HashMap::new(), body.into_bytes())
}

fn lakala_notify(tamper: bool) -> NotifyRequest {
  let time = "1700000000000";
  let nonce = "nonce123";
  let signature = rspay_lakala::sign(LAKALA_PARTNER, time, nonce, LAKALA_CREDENTIAL);
  let body = serde_json::json!({
    "time": time,
    "nonce_str": nonce,
    "partner_order_id": "ORDER_LK",
    "order_id": "LK_ORDER_1",
    "total_fee": 321,
    "pay_time": "2024-01-01 12:00:00",
    "payment_id": "PAY_1",
    "sign": signature,
  })
  .to_string();
  let body = if tamper {
    let value: serde_json::Value = serde_json::from_str(&body).unwrap();
    let mut map = value.as_object().unwrap().clone();
    map.insert("sign".into(), serde_json::json!("bad-signature"));
    serde_json::Value::Object(map).to_string()
  } else {
    body
  };
  NotifyRequest::new(HashMap::new(), body.into_bytes())
}

fn qq_notify(tamper: bool) -> NotifyRequest {
  let mut fields = BTreeMap::new();
  fields.insert("appid".to_string(), "1000001".to_string());
  fields.insert("mch_id".to_string(), QQ_MCH_ID.to_string());
  fields.insert("nonce_str".to_string(), "abc123".to_string());
  fields.insert("trade_state".to_string(), "SUCCESS".to_string());
  fields.insert("out_trade_no".to_string(), "ORDER_QQ".to_string());
  fields.insert("transaction_id".to_string(), "qq_tx_1".to_string());
  fields.insert("total_fee".to_string(), "654".to_string());
  let signature = qq_sign_params(&fields, QqSignType::HmacSha256, QQ_API_KEY).unwrap();
  fields.insert("sign".to_string(), signature);
  let mut xml = to_xml(&fields);
  if tamper {
    xml = xml.replace("<total_fee>654</total_fee>", "<total_fee>1</total_fee>");
  }
  NotifyRequest::new(HashMap::new(), xml.into_bytes())
}

fn wechat_v2_notify(tamper: bool) -> NotifyRequest {
  let mut fields = BTreeMap::new();
  fields.insert("return_code".into(), "SUCCESS".into());
  fields.insert("result_code".into(), "SUCCESS".into());
  fields.insert("appid".into(), WX_V2_APP_ID.into());
  fields.insert("mch_id".into(), WX_V2_MCH_ID.into());
  fields.insert("nonce_str".into(), "nonce123".into());
  fields.insert("openid".into(), "openid_1".into());
  fields.insert("trade_type".into(), "JSAPI".into());
  fields.insert("bank_type".into(), "OTHERS".into());
  fields.insert("total_fee".into(), "123".into());
  fields.insert("cash_fee".into(), "123".into());
  fields.insert("transaction_id".into(), "4200000099".into());
  fields.insert("out_trade_no".into(), "ORDER_WX_V2".into());
  fields.insert("time_end".into(), "20240101120000".into());
  let signature = wechat_v2_sign_params(&fields, WechatV2SignType::Md5, WX_V2_API_KEY).unwrap();
  fields.insert("sign".into(), signature);
  let mut xml = wechat_v2_to_xml(&fields);
  if tamper {
    xml = xml.replace("<total_fee>123</total_fee>", "<total_fee>1</total_fee>");
  }
  NotifyRequest::new(HashMap::new(), xml.into_bytes())
}

fn alipay_notify(tamper: bool) -> NotifyRequest {
  let mut params: BTreeMap<String, String> = BTreeMap::new();
  params.insert("notify_time".into(), "2024-01-01 12:00:00".into());
  params.insert("notify_type".into(), "trade_status_sync".into());
  params.insert("notify_id".into(), "2024010100000009".into());
  params.insert("app_id".into(), ALIPAY_APP_ID.into());
  params.insert("charset".into(), "utf-8".into());
  params.insert("version".into(), "1.0".into());
  params.insert("sign_type".into(), "RSA2".into());
  params.insert("trade_no".into(), "2024010122009".into());
  params.insert("out_trade_no".into(), "ORDER_ALI".into());
  params.insert("trade_status".into(), "TRADE_SUCCESS".into());
  params.insert("total_amount".into(), "12.34".into());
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
  let mut body = params
    .iter()
    .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v)))
    .collect::<Vec<_>>()
    .join("&");
  if tamper {
    body = body.replace("12.34", "0.01");
  }
  NotifyRequest::new(HashMap::new(), body.into_bytes())
}

fn urlencode(input: &str) -> String {
  form_urlencoded::byte_serialize(input.as_bytes()).collect()
}

#[tokio::test]
async fn wechat_v3_notify_dispatch_and_ack() {
  let seen: Arc<Mutex<Vec<NotifyEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let seen_clone = Arc::clone(&seen);
  let mut router = NotifyRouter::new();
  router.register("wechat", wechat_v3_client(), move |event: NotifyEvent| {
    let seen = Arc::clone(&seen_clone);
    async move {
      seen.lock().unwrap().push(event);
      Ok(())
    }
  });

  let ack = router.handle("wechat", &wechat_v3_notify(false)).await;
  assert_eq!(ack.status, 200);
  assert_eq!(ack.content_type, "application/json");
  let ack_json: serde_json::Value = serde_json::from_slice(&ack.body).unwrap();
  assert_eq!(ack_json["code"], "SUCCESS");
  {
    let events = seen.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].channel, "wechat");
    assert_eq!(events[0].out_trade_no, "ORDER_WX_V3");
    assert_eq!(events[0].trade_no.as_deref(), Some("4200000099"));
    assert_eq!(events[0].state, TradeState::Paid);
    assert_eq!(events[0].total_amount, Some(Amount::from_cents(123)));
  }

  // Tampered body fails signature verification and returns HTTP 500 ack.
  let ack = router.handle("wechat", &wechat_v3_notify(true)).await;
  assert_eq!(ack.status, 500);
  let ack_json: serde_json::Value = serde_json::from_slice(&ack.body).unwrap();
  assert_eq!(ack_json["code"], "FAIL");
  assert_eq!(seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn douyin_notify_dispatch_and_ack() {
  let seen: Arc<Mutex<Vec<NotifyEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let seen_clone = Arc::clone(&seen);
  let mut router = NotifyRouter::new();
  router.register("douyin", douyin_client(), move |event: NotifyEvent| {
    let seen = Arc::clone(&seen_clone);
    async move {
      seen.lock().unwrap().push(event);
      Ok(())
    }
  });

  let ack = router.handle("douyin", &douyin_notify(false)).await;
  assert_eq!(ack.status, 200);
  let ack_json: serde_json::Value = serde_json::from_slice(&ack.body).unwrap();
  assert_eq!(ack_json["code"], "SUCCESS");
  {
    let events = seen.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].channel, "douyin");
    assert_eq!(events[0].out_trade_no, "ORDER_DY");
    assert_eq!(events[0].state, TradeState::Paid);
    assert_eq!(events[0].total_amount, Some(Amount::from_cents(456)));
  }

  let ack = router.handle("douyin", &douyin_notify(true)).await;
  assert_eq!(ack.status, 200);
  let ack_json: serde_json::Value = serde_json::from_slice(&ack.body).unwrap();
  assert_eq!(ack_json["code"], "FAIL");
  assert_eq!(seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn cmbpay_notify_dispatch_and_signed_ack() {
  let seen: Arc<Mutex<Vec<NotifyEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let seen_clone = Arc::clone(&seen);
  let mut router = NotifyRouter::new();
  router.register("cmbpay", cmbpay_client(), move |event: NotifyEvent| {
    let seen = Arc::clone(&seen_clone);
    async move {
      seen.lock().unwrap().push(event);
      Ok(())
    }
  });

  let ack = router.handle("cmbpay", &cmbpay_notify(false)).await;
  assert_eq!(ack.status, 200);
  assert_eq!(ack.content_type, "application/json");
  let ack_json: serde_json::Value = serde_json::from_slice(&ack.body).unwrap();
  assert_eq!(ack_json["returnCode"], "SUCCESS");
  assert_eq!(ack_json["respCode"], "SUCCESS");
  assert_eq!(ack_json["version"], "0.0.1");
  assert_eq!(ack_json["encoding"], "UTF-8");
  assert_eq!(ack_json["signMethod"], "02");
  // The ack signature verifies with the merchant public key.
  let mut sign_params = BTreeMap::new();
  for (key, value) in ack_json.as_object().unwrap() {
    if key == "sign" {
      continue;
    }
    sign_params.insert(key.clone(), value.as_str().unwrap_or_default().to_string());
  }
  let merchant_verifier =
    rspay_cmbpay::load_public_key_base64(include_str!("fixtures/sm2_public.b64").trim()).unwrap();
  rspay_cmbpay::verify_base64(
    &merchant_verifier,
    &build_sign_string(&sign_params),
    ack_json["sign"].as_str().unwrap(),
  )
  .unwrap();

  {
    let events = seen.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].channel, "cmbpay");
    assert_eq!(events[0].out_trade_no, "ORDER_CMB");
    assert_eq!(events[0].trade_no.as_deref(), Some("CMB_ORDER_1"));
    assert_eq!(events[0].state, TradeState::Paid);
    assert_eq!(events[0].total_amount, Some(Amount::from_cents(789)));
  }

  let ack = router.handle("cmbpay", &cmbpay_notify(true)).await;
  assert_eq!(ack.status, 200);
  let ack_json: serde_json::Value = serde_json::from_slice(&ack.body).unwrap();
  assert_eq!(ack_json["respCode"], "FAIL");
  assert_eq!(seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn lakala_notify_dispatch_and_ack() {
  let seen: Arc<Mutex<Vec<NotifyEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let seen_clone = Arc::clone(&seen);
  let mut router = NotifyRouter::new();
  router.register("lakala", lakala_client(), move |event: NotifyEvent| {
    let seen = Arc::clone(&seen_clone);
    async move {
      seen.lock().unwrap().push(event);
      Ok(())
    }
  });

  let ack = router.handle("lakala", &lakala_notify(false)).await;
  assert_eq!(ack.status, 200);
  assert_eq!(ack.body, b"success");
  {
    let events = seen.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].channel, "lakala");
    assert_eq!(events[0].out_trade_no, "ORDER_LK");
    assert_eq!(events[0].state, TradeState::Paid);
    assert_eq!(events[0].total_amount, Some(Amount::from_cents(321)));
  }

  let ack = router.handle("lakala", &lakala_notify(true)).await;
  assert_eq!(ack.body, b"fail");
  assert_eq!(seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn qq_notify_dispatch_and_xml_ack() {
  let seen: Arc<Mutex<Vec<NotifyEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let seen_clone = Arc::clone(&seen);
  let mut router = NotifyRouter::new();
  router.register("qq", qq_client(), move |event: NotifyEvent| {
    let seen = Arc::clone(&seen_clone);
    async move {
      seen.lock().unwrap().push(event);
      Ok(())
    }
  });

  let ack = router.handle("qq", &qq_notify(false)).await;
  assert_eq!(ack.status, 200);
  assert!(ack.content_type.starts_with("text/xml"));
  let body = String::from_utf8(ack.body).unwrap();
  assert!(body.contains("<return_code><![CDATA[SUCCESS]]></return_code>"));
  {
    let events = seen.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].channel, "qq");
    assert_eq!(events[0].out_trade_no, "ORDER_QQ");
    assert_eq!(events[0].state, TradeState::Paid);
    assert_eq!(events[0].total_amount, Some(Amount::from_cents(654)));
  }

  let ack = router.handle("qq", &qq_notify(true)).await;
  let body = String::from_utf8(ack.body).unwrap();
  assert!(body.contains("<return_code><![CDATA[FAIL]]></return_code>"));
  assert_eq!(seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn wechat_v2_notify_dispatch_and_ack() {
  let seen: Arc<Mutex<Vec<NotifyEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let seen_clone = Arc::clone(&seen);
  let mut router = NotifyRouter::new();
  router.register("wechat_v2", wechat_v2_client(), move |event: NotifyEvent| {
    let seen = Arc::clone(&seen_clone);
    async move {
      seen.lock().unwrap().push(event);
      Ok(())
    }
  });

  let ack = router.handle("wechat_v2", &wechat_v2_notify(false)).await;
  assert_eq!(ack.status, 200);
  let body = String::from_utf8(ack.body).unwrap();
  assert!(body.contains("<return_code><![CDATA[SUCCESS]]></return_code>"));
  {
    let events = seen.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].channel, "wechat");
    assert_eq!(events[0].out_trade_no, "ORDER_WX_V2");
    assert_eq!(events[0].trade_no.as_deref(), Some("4200000099"));
    assert_eq!(events[0].state, TradeState::Paid);
    assert_eq!(events[0].total_amount, Some(Amount::from_cents(123)));
  }

  let ack = router.handle("wechat_v2", &wechat_v2_notify(true)).await;
  let body = String::from_utf8(ack.body).unwrap();
  assert!(body.contains("<return_code><![CDATA[FAIL]]></return_code>"));
  assert_eq!(seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn alipay_v3_notify_dispatch_and_ack() {
  let seen: Arc<Mutex<Vec<NotifyEvent>>> = Arc::new(Mutex::new(Vec::new()));
  let seen_clone = Arc::clone(&seen);
  let mut router = NotifyRouter::new();
  router.register("alipay", alipay_v3_client(), move |event: NotifyEvent| {
    let seen = Arc::clone(&seen_clone);
    async move {
      seen.lock().unwrap().push(event);
      Ok(())
    }
  });

  let ack = router.handle("alipay", &alipay_notify(false)).await;
  assert_eq!(ack.status, 200);
  assert_eq!(ack.body, b"success");
  {
    let events = seen.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].channel, "alipay");
    assert_eq!(events[0].out_trade_no, "ORDER_ALI");
    assert_eq!(events[0].state, TradeState::Paid);
    assert_eq!(events[0].total_amount, Some(Amount::from_cents(1234)));
  }

  let ack = router.handle("alipay", &alipay_notify(true)).await;
  assert_eq!(ack.body, b"failure");
  assert_eq!(seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn handle_any_routes_across_channels() {
  let calls = Arc::new(AtomicUsize::new(0));
  let mut router = NotifyRouter::new();
  for (name, channel) in [
    ("alipay", alipay_client()),
    ("wechat", wechat_v3_client()),
    ("wechat_v2", wechat_v2_client()),
    ("douyin", douyin_client()),
    ("cmbpay", cmbpay_client()),
    ("lakala", lakala_client()),
    ("qq", qq_client()),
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

  let cases: [(&str, NotifyRequest); 7] = [
    ("alipay", alipay_notify(false)),
    ("wechat", wechat_v3_notify(false)),
    ("wechat_v2", wechat_v2_notify(false)),
    ("douyin", douyin_notify(false)),
    ("cmbpay", cmbpay_notify(false)),
    ("lakala", lakala_notify(false)),
    ("qq", qq_notify(false)),
  ];
  for (expected, request) in cases {
    let (name, ack) = router.handle_any(&request).await;
    assert_eq!(name.as_deref(), Some(expected), "expected {expected} to verify");
    assert!(ack.is_success(), "{expected} ack status = {}", ack.status);
  }
  assert_eq!(calls.load(Ordering::SeqCst), 7);

  let (name, _ack) = router
    .handle_any(&NotifyRequest::new(HashMap::new(), b"garbage".to_vec()))
    .await;
  assert_eq!(name, None);
  assert_eq!(calls.load(Ordering::SeqCst), 7);
}

#[tokio::test]
async fn desirable_router_dispatches_signed_header_notifications() {
  let mut notify = NotifyRouter::new();
  notify.register_channel("wechat", wechat_v3_client());
  notify.register_channel("cmbpay", cmbpay_client());
  let notify = Arc::new(notify);

  let mut app = desirable::Router::new();
  app.merge(notify_router("/notify", Arc::clone(&notify)));
  let server = desirable::test::TestServer::spawn(app).await;
  let base = format!("http://{}", server.addr());
  let client = reqwest::Client::builder().no_proxy().build().unwrap();

  // WeChat v3 requires signature headers to be forwarded to the channel.
  let request = wechat_v3_notify(false);
  let mut builder = client.post(format!("{base}/notify/wechat"));
  for (name, value) in &request.headers {
    builder = builder.header(name, value);
  }
  let resp = builder.body(request.body.clone()).send().await.unwrap();
  assert_eq!(resp.status(), 200);
  let body: serde_json::Value = serde_json::from_str(&resp.text().await.unwrap()).unwrap();
  assert_eq!(body["code"], "SUCCESS");

  // CMB form-urlencoded notification.
  let resp = client
    .post(format!("{base}/notify/cmbpay"))
    .header("content-type", "application/x-www-form-urlencoded")
    .body(cmbpay_notify(false).body)
    .send()
    .await
    .unwrap();
  assert_eq!(resp.status(), 200);
  let body: serde_json::Value = serde_json::from_str(&resp.text().await.unwrap()).unwrap();
  assert_eq!(body["returnCode"], "SUCCESS");

  // Tampered CMB notification -> failure ack (HTTP 200 with respCode FAIL).
  let resp = client
    .post(format!("{base}/notify/cmbpay"))
    .body(cmbpay_notify(true).body)
    .send()
    .await
    .unwrap();
  assert_eq!(resp.status(), 200);
  let body: serde_json::Value = serde_json::from_str(&resp.text().await.unwrap()).unwrap();
  assert_eq!(body["respCode"], "FAIL");

  server.shutdown().await.unwrap();
}

#[tokio::test]
async fn desirable_router_invokes_typed_handlers_end_to_end() {
  let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
  let seen_for_handler = Arc::clone(&seen);

  let wx_config = WechatConfig::new(
    WX_MCH_ID,
    WX_APP_ID,
    WX_SERIAL_NO,
    WX_API_V3_KEY,
    WX_MERCHANT_PRIVATE,
  )
  .unwrap()
  .with_platform_key(WX_PLATFORM_SERIAL, WX_PLATFORM_PUBLIC)
  .unwrap();
  let wx_typed = WechatClient::new(wx_config).unwrap();
  let wx_typed_for_handler = wx_typed.clone();

  let mut notify = NotifyRouter::new();
  notify.register_typed("wechat", Arc::new(wx_typed), move |request, _event| {
    let seen = Arc::clone(&seen_for_handler);
    let client = wx_typed_for_handler.clone();
    async move {
      let notify = client.parse_notify(&request)?;
      let pay = client.decrypt_notify_pay(&notify)?;
      seen
        .lock()
        .unwrap()
        .push(format!("{}:{}", pay.out_trade_no, pay.transaction_id));
      Ok(())
    }
  });
  let notify = Arc::new(notify);

  let mut app = desirable::Router::new();
  app.merge(notify_router("/notify", notify));
  let server = desirable::test::TestServer::spawn(app).await;
  let base = format!("http://{}", server.addr());
  let client = reqwest::Client::builder().no_proxy().build().unwrap();

  let request = wechat_v3_notify(false);
  let mut builder = client.post(format!("{base}/notify/wechat"));
  for (name, value) in &request.headers {
    builder = builder.header(name, value);
  }
  let resp = builder.body(request.body.clone()).send().await.unwrap();
  assert_eq!(resp.status(), 200);
  let body: serde_json::Value = serde_json::from_str(&resp.text().await.unwrap()).unwrap();
  assert_eq!(body["code"], "SUCCESS");
  assert_eq!(*seen.lock().unwrap(), vec!["ORDER_WX_V3:4200000099".to_string()]);

  // A tampered body is rejected before the typed handler runs.
  let request = wechat_v3_notify(true);
  let mut builder = client.post(format!("{base}/notify/wechat"));
  for (name, value) in &request.headers {
    builder = builder.header(name, value);
  }
  let resp = builder.body(request.body.clone()).send().await.unwrap();
  assert_eq!(resp.status(), 500);
  assert_eq!(seen.lock().unwrap().len(), 1);

  server.shutdown().await.unwrap();
}

#[test]
fn channel_from_path_extracts_channel_names() {
  assert_eq!(channel_from_path("/notify/wechat").as_deref(), Some("wechat"));
  assert_eq!(
    channel_from_path("/notify/wechat/notify").as_deref(),
    Some("wechat")
  );
  assert_eq!(channel_from_path("/cmbpay").as_deref(), Some("cmbpay"));
  assert_eq!(channel_from_path("/").as_deref(), None);
}

#[tokio::test]
async fn typed_handlers_receive_typed_payloads() {
  #[derive(Default)]
  struct Seen {
    wechat: Vec<(String, String, i64)>,
    douyin: Vec<(String, String, i64)>,
    alipay: Vec<(String, String, String)>,
    cmbpay: Vec<(String, String, String)>,
  }
  let seen = Arc::new(Mutex::new(Seen::default()));

  // Concrete clients are cloned into the typed handlers so the handlers can
  // call `parse_notify` / `decrypt_notify_*` on the original request.
  let wx_config = WechatConfig::new(
    WX_MCH_ID,
    WX_APP_ID,
    WX_SERIAL_NO,
    WX_API_V3_KEY,
    WX_MERCHANT_PRIVATE,
  )
  .unwrap()
  .with_platform_key(WX_PLATFORM_SERIAL, WX_PLATFORM_PUBLIC)
  .unwrap();
  let wx_typed = WechatClient::new(wx_config).unwrap();
  let wx_typed_for_handler = wx_typed.clone();

  let dy_config = DouyinConfig::new(DY_MCH_ID, DY_SERIAL_NO, DY_API_KEY, DY_MERCHANT_PRIVATE)
    .unwrap()
    .app_id(DY_APP_ID)
    .with_platform_key(DY_PLATFORM_SERIAL, DY_PLATFORM_PUBLIC)
    .unwrap();
  let dy_typed = DouyinClient::new(dy_config).unwrap();
  let dy_typed_for_handler = dy_typed.clone();

  let ali_config = AlipayConfig::new(ALIPAY_APP_ID, APP_PRIVATE, ALIPAY_PUBLIC).unwrap();
  let ali_typed = AlipayClient::new(ali_config).unwrap();
  let ali_typed_for_handler = ali_typed.clone();

  let cmb_config = CmbpayConfig::new(
    CMB_APP_ID,
    CMB_APP_SECRET,
    CMB_MER_ID,
    CMB_MERCHANT_PRIVATE_HEX,
    CMB_PUBLIC_B64,
  )
  .unwrap();
  let cmb_typed = CmbpayClient::new(cmb_config).unwrap();
  let cmb_typed_for_handler = cmb_typed.clone();

  let mut router = NotifyRouter::new();

  let seen_wx = Arc::clone(&seen);
  router.register_typed("wechat", Arc::new(wx_typed), move |request, event| {
    let seen = Arc::clone(&seen_wx);
    let client = wx_typed_for_handler.clone();
    async move {
      let notify = client.parse_notify(&request)?;
      let pay = client.decrypt_notify_pay(&notify)?;
      assert_eq!(pay.out_trade_no, event.out_trade_no);
      seen.lock().unwrap().wechat.push((
        pay.out_trade_no,
        pay.transaction_id,
        pay.amount.map_or(0, |a| a.total),
      ));
      Ok(())
    }
  });

  let seen_dy = Arc::clone(&seen);
  router.register_typed("douyin", Arc::new(dy_typed), move |request, event| {
    let seen = Arc::clone(&seen_dy);
    let client = dy_typed_for_handler.clone();
    async move {
      let notify = client.parse_notify(&request)?;
      let pay = client.decrypt_notify_pay(&notify)?;
      assert_eq!(pay.out_trade_no, event.out_trade_no);
      seen.lock().unwrap().douyin.push((
        pay.out_trade_no,
        pay.transaction_id,
        pay.amount.map_or(0, |a| a.total),
      ));
      Ok(())
    }
  });

  let seen_ali = Arc::clone(&seen);
  router.register_typed("alipay", Arc::new(ali_typed), move |request, event| {
    let seen = Arc::clone(&seen_ali);
    let client = ali_typed_for_handler.clone();
    async move {
      let notify = client.parse_notify(&request.body)?;
      assert_eq!(notify.out_trade_no, event.out_trade_no);
      seen
        .lock()
        .unwrap()
        .alipay
        .push((notify.out_trade_no, notify.trade_status, notify.notify_id));
      Ok(())
    }
  });

  let seen_cmb = Arc::clone(&seen);
  router.register_typed("cmbpay", Arc::new(cmb_typed), move |request, event| {
    let seen = Arc::clone(&seen_cmb);
    let client = cmb_typed_for_handler.clone();
    async move {
      let data = client.parse_notify_data(&request.body)?;
      assert_eq!(data.order_id, event.out_trade_no);
      seen
        .lock()
        .unwrap()
        .cmbpay
        .push((data.order_id, data.cmb_order_id, data.trade_state));
      Ok(())
    }
  });

  // A plain handler registered on another channel keeps working.
  let plain_calls = Arc::new(AtomicUsize::new(0));
  let plain_calls_for_handler = Arc::clone(&plain_calls);
  router.register("qq", qq_client(), move |_event| {
    let calls = Arc::clone(&plain_calls_for_handler);
    async move {
      calls.fetch_add(1, Ordering::SeqCst);
      Ok(())
    }
  });

  assert!(
    router
      .handle("wechat", &wechat_v3_notify(false))
      .await
      .is_success()
  );
  assert!(router.handle("douyin", &douyin_notify(false)).await.is_success());
  assert!(router.handle("alipay", &alipay_notify(false)).await.is_success());
  assert!(router.handle("cmbpay", &cmbpay_notify(false)).await.is_success());
  assert!(router.handle("qq", &qq_notify(false)).await.is_success());

  // Tampered payloads never reach the typed handlers and return failure acks.
  let ack = router.handle("wechat", &wechat_v3_notify(true)).await;
  assert_eq!(ack.status, 500);
  let ack = router.handle("douyin", &douyin_notify(true)).await;
  assert!(String::from_utf8(ack.body).unwrap().contains("FAIL"));
  let ack = router.handle("alipay", &alipay_notify(true)).await;
  assert_eq!(ack.body, b"failure");
  let ack = router.handle("cmbpay", &cmbpay_notify(true)).await;
  assert!(String::from_utf8(ack.body).unwrap().contains("FAIL"));
  let ack = router.handle("qq", &qq_notify(true)).await;
  assert!(String::from_utf8(ack.body).unwrap().contains("FAIL"));

  {
    let seen = seen.lock().unwrap();
    assert_eq!(
      seen.wechat,
      vec![("ORDER_WX_V3".to_string(), "4200000099".to_string(), 123)]
    );
    assert_eq!(
      seen.douyin,
      vec![("ORDER_DY".to_string(), "dy_tx_099".to_string(), 456)]
    );
    assert_eq!(
      seen.alipay,
      vec![(
        "ORDER_ALI".to_string(),
        "TRADE_SUCCESS".to_string(),
        "2024010100000009".to_string()
      )]
    );
    assert_eq!(
      seen.cmbpay,
      vec![(
        "ORDER_CMB".to_string(),
        "CMB_ORDER_1".to_string(),
        "S".to_string()
      )]
    );
  }
  assert_eq!(plain_calls.load(Ordering::SeqCst), 1);

  // Typed handler errors are converted to the channel failure acknowledgement.
  let failing_seen = Arc::new(AtomicUsize::new(0));
  let failing_seen_for_handler = Arc::clone(&failing_seen);
  let wx_config = WechatConfig::new(
    WX_MCH_ID,
    WX_APP_ID,
    WX_SERIAL_NO,
    WX_API_V3_KEY,
    WX_MERCHANT_PRIVATE,
  )
  .unwrap()
  .with_platform_key(WX_PLATFORM_SERIAL, WX_PLATFORM_PUBLIC)
  .unwrap();
  let failing = NotifyRouter::new().with_typed_channel(
    "wechat",
    Arc::new(WechatClient::new(wx_config).unwrap()),
    move |_request, _event| {
      let calls = Arc::clone(&failing_seen_for_handler);
      async move {
        calls.fetch_add(1, Ordering::SeqCst);
        Err(rspay_core::Error::invalid_param("business failure"))
      }
    },
  );
  let ack = failing.handle("wechat", &wechat_v3_notify(false)).await;
  assert_eq!(ack.status, 500);
  assert_eq!(failing_seen.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn idempotency_store_skips_duplicate_notifications() {
  let store = Arc::new(MemoryIdempotencyStore::new());
  let calls = Arc::new(AtomicUsize::new(0));
  let calls_for_handler = Arc::clone(&calls);
  let router = NotifyRouter::new().with_idempotency(store.clone()).with_channel(
    "wechat",
    wechat_v3_client(),
    move |_event| {
      let calls = Arc::clone(&calls_for_handler);
      async move {
        calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
      }
    },
  );
  assert!(router.has_idempotency());

  // First delivery runs the handler and returns the success ack.
  let ack = router.handle("wechat", &wechat_v3_notify(false)).await;
  assert_eq!(ack.status, 200);
  assert_eq!(calls.load(Ordering::SeqCst), 1);
  assert_eq!(store.len(), 1);

  // Duplicate delivery skips the handler but still returns the success ack.
  let ack = router.handle("wechat", &wechat_v3_notify(false)).await;
  assert_eq!(ack.status, 200);
  let body: serde_json::Value = serde_json::from_slice(&ack.body).unwrap();
  assert_eq!(body["code"], "SUCCESS");
  assert_eq!(calls.load(Ordering::SeqCst), 1);

  // Tampered notification is rejected before claiming a key.
  let ack = router.handle("wechat", &wechat_v3_notify(true)).await;
  assert_eq!(ack.status, 500);
  assert_eq!(calls.load(Ordering::SeqCst), 1);
  assert_eq!(store.len(), 1);

  // `dispatch` also honors idempotency and returns the success ack for a duplicate.
  let ack = router.dispatch("wechat", &wechat_v3_notify(false)).await.unwrap();
  assert_eq!(ack.status, 200);
  assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn idempotency_releases_key_when_handler_fails() {
  let store = Arc::new(MemoryIdempotencyStore::new());
  let attempts = Arc::new(AtomicUsize::new(0));
  let attempts_for_handler = Arc::clone(&attempts);
  let router = NotifyRouter::new().with_idempotency(store.clone()).with_channel(
    "wechat",
    wechat_v3_client(),
    move |_event| {
      let attempts = Arc::clone(&attempts_for_handler);
      async move {
        let attempt = attempts.fetch_add(1, Ordering::SeqCst) + 1;
        if attempt == 1 {
          Err(rspay_core::Error::invalid_param("temporary database error"))
        } else {
          Ok(())
        }
      }
    },
  );

  // First delivery fails: the claim is released so the provider's retry runs.
  let ack = router.handle("wechat", &wechat_v3_notify(false)).await;
  assert_eq!(ack.status, 500);
  assert_eq!(attempts.load(Ordering::SeqCst), 1);
  assert!(store.is_empty());

  // Retry succeeds and claims the key.
  let ack = router.handle("wechat", &wechat_v3_notify(false)).await;
  assert_eq!(ack.status, 200);
  assert_eq!(attempts.load(Ordering::SeqCst), 2);
  assert_eq!(store.len(), 1);

  // Further duplicates are skipped.
  let ack = router.handle("wechat", &wechat_v3_notify(false)).await;
  assert_eq!(ack.status, 200);
  assert_eq!(attempts.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn idempotency_works_across_channels_and_typed_handlers() {
  let store = Arc::new(MemoryIdempotencyStore::new());
  let wx_calls = Arc::new(AtomicUsize::new(0));
  let ali_calls = Arc::new(AtomicUsize::new(0));

  let wx_config = WechatConfig::new(
    WX_MCH_ID,
    WX_APP_ID,
    WX_SERIAL_NO,
    WX_API_V3_KEY,
    WX_MERCHANT_PRIVATE,
  )
  .unwrap()
  .with_platform_key(WX_PLATFORM_SERIAL, WX_PLATFORM_PUBLIC)
  .unwrap();
  let wx_typed = WechatClient::new(wx_config).unwrap();
  let wx_typed_for_handler = wx_typed.clone();

  let ali_config = AlipayConfig::new(ALIPAY_APP_ID, APP_PRIVATE, ALIPAY_PUBLIC).unwrap();
  let ali_typed = AlipayClient::new(ali_config).unwrap();
  let ali_typed_for_handler = ali_typed.clone();

  let wx_calls_for_handler = Arc::clone(&wx_calls);
  let ali_calls_for_handler = Arc::clone(&ali_calls);
  let router = NotifyRouter::new()
    .with_idempotency(store.clone())
    .with_typed_channel("wechat", Arc::new(wx_typed), move |request, _event| {
      let calls = Arc::clone(&wx_calls_for_handler);
      let client = wx_typed_for_handler.clone();
      async move {
        let notify = client.parse_notify(&request)?;
        let pay = client.decrypt_notify_pay(&notify)?;
        assert_eq!(pay.out_trade_no, "ORDER_WX_V3");
        calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
      }
    })
    .with_typed_channel("alipay", Arc::new(ali_typed), move |request, _event| {
      let calls = Arc::clone(&ali_calls_for_handler);
      let client = ali_typed_for_handler.clone();
      async move {
        let notify = client.parse_notify(&request.body)?;
        assert_eq!(notify.out_trade_no, "ORDER_ALI");
        calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
      }
    });

  assert!(
    router
      .handle("wechat", &wechat_v3_notify(false))
      .await
      .is_success()
  );
  assert!(
    router
      .handle("wechat", &wechat_v3_notify(false))
      .await
      .is_success()
  );
  assert!(router.handle("alipay", &alipay_notify(false)).await.is_success());
  assert!(router.handle("alipay", &alipay_notify(false)).await.is_success());
  assert_eq!(wx_calls.load(Ordering::SeqCst), 1);
  assert_eq!(ali_calls.load(Ordering::SeqCst), 1);
  assert_eq!(store.len(), 2);

  // Different notification ids are tracked independently.
  let mut other = alipay_notify(false);
  let body = String::from_utf8(other.body.clone()).unwrap();
  let mut params: BTreeMap<String, String> = form_urlencoded::parse(body.as_bytes())
    .map(|(k, v)| (k.into_owned(), v.into_owned()))
    .collect();
  params.insert("notify_id".into(), "2024010100000010".into());
  let signer = RsaSigner::from_pem(ALIPAY_PRIVATE).unwrap();
  let mut sign_content = params.clone();
  sign_content.remove("sign_type");
  sign_content.remove("sign");
  let sign = signer
    .sign(
      HashAlgorithm::Sha256,
      rspay_alipay::canonicalize(&sign_content).as_bytes(),
    )
    .unwrap();
  params.insert("sign".into(), sign);
  let encoded = params
    .iter()
    .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v)))
    .collect::<Vec<_>>()
    .join("&");
  other.body = encoded.into_bytes();
  assert!(router.handle("alipay", &other).await.is_success());
  assert_eq!(ali_calls.load(Ordering::SeqCst), 2);
  assert_eq!(store.len(), 3);

  // Key format is channel-scoped.
  let store2 = MemoryIdempotencyStore::new();
  assert!(
    store2
      .claim("alipay:NOTIFY_1", std::time::Duration::from_secs(60))
      .await
      .unwrap()
  );
  assert!(
    !store2
      .claim("alipay:NOTIFY_1", std::time::Duration::from_secs(60))
      .await
      .unwrap()
  );
  assert!(
    store2
      .claim("wechat:NOTIFY_1", std::time::Duration::from_secs(60))
      .await
      .unwrap()
  );
  let _ = idempotency_key;
}

#[tokio::test]
async fn idempotency_ttl_and_clear() {
  let store = Arc::new(MemoryIdempotencyStore::new());
  let calls = Arc::new(AtomicUsize::new(0));
  let calls_for_handler = Arc::clone(&calls);
  let mut router = NotifyRouter::new()
    .with_idempotency(store.clone())
    .idempotency_ttl(std::time::Duration::from_millis(20))
    .with_channel("wechat", wechat_v3_client(), move |_event| {
      let calls = Arc::clone(&calls_for_handler);
      async move {
        calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
      }
    });

  let request = wechat_v3_notify(false);
  assert!(router.handle("wechat", &request).await.is_success());
  assert!(router.handle("wechat", &request).await.is_success());
  assert_eq!(calls.load(Ordering::SeqCst), 1);

  // Once the TTL expires the same notification is processed again.
  tokio::time::sleep(std::time::Duration::from_millis(30)).await;
  assert!(router.handle("wechat", &request).await.is_success());
  assert_eq!(calls.load(Ordering::SeqCst), 2);

  // Clearing idempotency disables duplicate suppression.
  router.clear_idempotency();
  assert!(!router.has_idempotency());
  assert!(router.handle("wechat", &request).await.is_success());
  assert!(router.handle("wechat", &request).await.is_success());
  assert_eq!(calls.load(Ordering::SeqCst), 4);
}

#[tokio::test]
async fn retry_policy_retries_transient_handler_failures() {
  let attempts = Arc::new(AtomicUsize::new(0));
  let attempts_for_handler = Arc::clone(&attempts);
  let router = NotifyRouter::new()
    .with_retry(
      RetryPolicy::new(3)
        .initial_backoff(std::time::Duration::from_millis(1))
        .jitter(false),
    )
    .with_channel("wechat", wechat_v3_client(), move |_event| {
      let attempts = Arc::clone(&attempts_for_handler);
      async move {
        let attempt = attempts.fetch_add(1, Ordering::SeqCst) + 1;
        if attempt < 3 {
          Err(rspay_core::Error::UnexpectedResponse(
            "temporary database error".into(),
          ))
        } else {
          Ok(())
        }
      }
    });
  assert!(router.has_retry());

  // Fails twice, succeeds on the third attempt.
  let ack = router.handle("wechat", &wechat_v3_notify(false)).await;
  assert_eq!(ack.status, 200);
  let body: serde_json::Value = serde_json::from_slice(&ack.body).unwrap();
  assert_eq!(body["code"], "SUCCESS");
  assert_eq!(attempts.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn retry_policy_exhausts_and_returns_failure_ack() {
  let attempts = Arc::new(AtomicUsize::new(0));
  let attempts_for_handler = Arc::clone(&attempts);
  let router = NotifyRouter::new()
    .with_retry(
      RetryPolicy::new(2)
        .initial_backoff(std::time::Duration::from_millis(1))
        .jitter(false),
    )
    .with_channel("wechat", wechat_v3_client(), move |_event| {
      let attempts = Arc::clone(&attempts_for_handler);
      async move {
        attempts.fetch_add(1, Ordering::SeqCst);
        Err(rspay_core::Error::UnexpectedResponse("still failing".into()))
      }
    });

  let ack = router.handle("wechat", &wechat_v3_notify(false)).await;
  assert_eq!(ack.status, 500);
  assert_eq!(attempts.load(Ordering::SeqCst), 2);

  let err = router
    .dispatch("wechat", &wechat_v3_notify(false))
    .await
    .unwrap_err();
  assert!(
    matches!(err, rspay_core::Error::UnexpectedResponse(_)),
    "got {err:?}"
  );
  assert_eq!(attempts.load(Ordering::SeqCst), 4);
}

#[tokio::test]
async fn retry_policy_does_not_retry_invalid_param_or_verification_errors() {
  // InvalidParam handler errors are not retried by default.
  let attempts = Arc::new(AtomicUsize::new(0));
  let attempts_for_handler = Arc::clone(&attempts);
  let router = NotifyRouter::new()
    .with_retry(
      RetryPolicy::new(3)
        .initial_backoff(std::time::Duration::from_millis(1))
        .jitter(false),
    )
    .with_channel("wechat", wechat_v3_client(), move |_event| {
      let attempts = Arc::clone(&attempts_for_handler);
      async move {
        attempts.fetch_add(1, Ordering::SeqCst);
        Err(rspay_core::Error::invalid_param("business validation failed"))
      }
    });
  let ack = router.handle("wechat", &wechat_v3_notify(false)).await;
  assert_eq!(ack.status, 500);
  assert_eq!(attempts.load(Ordering::SeqCst), 1);

  // Verification failures never reach the handler, so there is nothing to retry.
  let verification_attempts = Arc::new(AtomicUsize::new(0));
  let verification_attempts_for_handler = Arc::clone(&verification_attempts);
  let router = NotifyRouter::new()
    .with_retry(
      RetryPolicy::new(3)
        .initial_backoff(std::time::Duration::from_millis(1))
        .jitter(false),
    )
    .with_channel("wechat", wechat_v3_client(), move |_event| {
      let attempts = Arc::clone(&verification_attempts_for_handler);
      async move {
        attempts.fetch_add(1, Ordering::SeqCst);
        Ok(())
      }
    });
  let ack = router.handle("wechat", &wechat_v3_notify(true)).await;
  assert_eq!(ack.status, 500);
  assert_eq!(verification_attempts.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn retry_policy_custom_predicate_and_clear() {
  let attempts = Arc::new(AtomicUsize::new(0));
  let attempts_for_handler = Arc::clone(&attempts);
  let policy = RetryPolicy::new(2)
    .initial_backoff(std::time::Duration::from_millis(1))
    .jitter(false)
    .retry_if(|err| matches!(err, rspay_core::Error::InvalidParam(_)));
  let mut router = NotifyRouter::new().with_channel("wechat", wechat_v3_client(), move |_event| {
    let attempts = Arc::clone(&attempts_for_handler);
    async move {
      attempts.fetch_add(1, Ordering::SeqCst);
      Err(rspay_core::Error::invalid_param("retry me"))
    }
  });
  router.set_retry(policy);
  let ack = router.handle("wechat", &wechat_v3_notify(false)).await;
  assert_eq!(ack.status, 500);
  assert_eq!(attempts.load(Ordering::SeqCst), 2);

  // Clearing the retry policy disables retries.
  router.clear_retry();
  assert!(!router.has_retry());
  let ack = router.handle("wechat", &wechat_v3_notify(false)).await;
  assert_eq!(ack.status, 500);
  assert_eq!(attempts.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn retry_with_idempotency_releases_claim_between_attempts() {
  let store = Arc::new(MemoryIdempotencyStore::new());
  let attempts = Arc::new(AtomicUsize::new(0));
  let attempts_for_handler = Arc::clone(&attempts);
  let router = NotifyRouter::new()
    .with_idempotency(store.clone())
    .with_retry(
      RetryPolicy::new(3)
        .initial_backoff(std::time::Duration::from_millis(1))
        .jitter(false),
    )
    .with_channel("wechat", wechat_v3_client(), move |_event| {
      let attempts = Arc::clone(&attempts_for_handler);
      async move {
        let attempt = attempts.fetch_add(1, Ordering::SeqCst) + 1;
        if attempt == 1 {
          Err(rspay_core::Error::UnexpectedResponse("transient".into()))
        } else {
          Ok(())
        }
      }
    });

  // The retry succeeds on attempt 2; the key remains claimed once handled.
  let ack = router.handle("wechat", &wechat_v3_notify(false)).await;
  assert_eq!(ack.status, 200);
  assert_eq!(attempts.load(Ordering::SeqCst), 2);
  assert_eq!(store.len(), 1);

  // Duplicate delivery is skipped.
  let ack = router.handle("wechat", &wechat_v3_notify(false)).await;
  assert_eq!(ack.status, 200);
  assert_eq!(attempts.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn handle_any_honors_idempotency_and_retry() {
  let store = Arc::new(MemoryIdempotencyStore::new());
  let attempts = Arc::new(AtomicUsize::new(0));
  let attempts_for_handler = Arc::clone(&attempts);
  let router = NotifyRouter::new()
    .with_idempotency(store.clone())
    .with_retry(
      RetryPolicy::new(2)
        .initial_backoff(std::time::Duration::from_millis(1))
        .jitter(false),
    )
    .with_channel("wechat", wechat_v3_client(), move |_event| {
      let attempts = Arc::clone(&attempts_for_handler);
      async move {
        let attempt = attempts.fetch_add(1, Ordering::SeqCst) + 1;
        if attempt == 1 {
          Err(rspay_core::Error::UnexpectedResponse("transient".into()))
        } else {
          Ok(())
        }
      }
    })
    .with_channel("alipay", alipay_client(), |_event| async { Ok(()) });

  // First delivery retries once and succeeds.
  let (name, ack) = router.handle_any(&wechat_v3_notify(false)).await;
  assert_eq!(name.as_deref(), Some("wechat"));
  assert!(ack.is_success());
  assert_eq!(attempts.load(Ordering::SeqCst), 2);
  assert_eq!(store.len(), 1);

  // Duplicate delivery is skipped by idempotency.
  let (name, ack) = router.handle_any(&wechat_v3_notify(false)).await;
  assert_eq!(name.as_deref(), Some("wechat"));
  assert!(ack.is_success());
  assert_eq!(attempts.load(Ordering::SeqCst), 2);

  // Other channels still route normally.
  let (name, ack) = router.handle_any(&alipay_notify(false)).await;
  assert_eq!(name.as_deref(), Some("alipay"));
  assert_eq!(ack.body, b"success");
}

#[tokio::test]
async fn handle_any_returns_channel_failure_ack_when_handler_fails() {
  let router = NotifyRouter::new()
    .with_channel("wechat", wechat_v3_client(), |_event| async {
      Err(rspay_core::Error::UnexpectedResponse("business failure".into()))
    })
    .with_channel("alipay", alipay_client(), |_event| async {
      Err(rspay_core::Error::UnexpectedResponse("alipay failure".into()))
    });

  // WeChat verifies; its handler fails, so the WeChat failure ack is returned
  // instead of falling through to Alipay.
  let (name, ack) = router.handle_any(&wechat_v3_notify(false)).await;
  assert_eq!(name.as_deref(), Some("wechat"));
  assert_eq!(ack.status, 500);

  // No channel verifies the garbage body.
  let (name, _ack) = router
    .handle_any(&NotifyRequest::new(HashMap::new(), b"garbage".to_vec()))
    .await;
  assert_eq!(name, None);
}

#[tokio::test]
async fn desirable_any_router_dispatches_shared_callback_url() {
  let calls = Arc::new(AtomicUsize::new(0));
  let calls_for_handler = Arc::clone(&calls);
  let mut notify = NotifyRouter::new();
  notify.register_channel("wechat", wechat_v3_client());
  notify.register_channel("alipay", alipay_client());
  notify.register_channel("cmbpay", cmbpay_client());
  notify.register_typed("douyin", douyin_client(), move |request, event| {
    let calls = Arc::clone(&calls_for_handler);
    async move {
      assert_eq!(event.out_trade_no, "ORDER_DY");
      let _ = request;
      calls.fetch_add(1, Ordering::SeqCst);
      Ok(())
    }
  });
  let notify = Arc::new(notify);

  let mut app = desirable::Router::new();
  app.merge(notify_any_router("/notify/any", Arc::clone(&notify)));
  app.post("/notify/handler", notify_any_handler(Arc::clone(&notify)));
  let server = desirable::test::TestServer::spawn(app).await;
  let base = format!("http://{}", server.addr());
  let client = reqwest::Client::builder().no_proxy().build().unwrap();

  // WeChat v3 notification (signed headers) through the shared URL.
  let request = wechat_v3_notify(false);
  let mut builder = client.post(format!("{base}/notify/any"));
  for (name, value) in &request.headers {
    builder = builder.header(name, value);
  }
  let resp = builder.body(request.body.clone()).send().await.unwrap();
  assert_eq!(resp.status(), 200);
  let body: serde_json::Value = serde_json::from_str(&resp.text().await.unwrap()).unwrap();
  assert_eq!(body["code"], "SUCCESS");

  // Alipay form notification through the shared URL.
  let resp = client
    .post(format!("{base}/notify/any"))
    .header("content-type", "application/x-www-form-urlencoded")
    .body(alipay_notify(false).body)
    .send()
    .await
    .unwrap();
  assert_eq!(resp.status(), 200);
  assert_eq!(resp.text().await.unwrap(), "success");

  // Douyin notification via the dedicated notify_any_handler endpoint runs the
  // typed handler.
  let douyin = douyin_notify(false);
  let mut builder = client.post(format!("{base}/notify/handler"));
  for (name, value) in &douyin.headers {
    builder = builder.header(name, value);
  }
  let resp = builder.body(douyin.body.clone()).send().await.unwrap();
  let status = resp.status();
  let text = resp.text().await.unwrap();
  assert_eq!(status, 200, "body={text}");
  assert_eq!(calls.load(Ordering::SeqCst), 1);

  // CMB form notification through the shared URL returns the signed JSON ack.
  let resp = client
    .post(format!("{base}/notify/any"))
    .header("content-type", "application/x-www-form-urlencoded")
    .body(cmbpay_notify(false).body)
    .send()
    .await
    .unwrap();
  assert_eq!(resp.status(), 200);
  let body: serde_json::Value = serde_json::from_str(&resp.text().await.unwrap()).unwrap();
  assert_eq!(body["returnCode"], "SUCCESS");

  // Garbage body returns a failure ack (not 2xx).
  let resp = client
    .post(format!("{base}/notify/any"))
    .body("garbage")
    .send()
    .await
    .unwrap();
  assert_ne!(resp.status(), 200);

  server.shutdown().await.unwrap();
}
