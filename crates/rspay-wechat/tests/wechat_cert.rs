//! Tests for WeChat Pay platform certificate download, selection and rotation.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::Response;
use axum::routing::any;
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier, aes256_gcm_encrypt};
use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentPayload, PaymentScene};
use rspay_wechat::cert::{PlatformCertificate, decrypt_certificates_response, select_newest};
use rspay_wechat::{WechatClient, WechatConfig};

const MERCHANT_PRIVATE: &str = include_str!("fixtures/merchant_private.pem");
const MERCHANT_PUBLIC: &str = include_str!("fixtures/merchant_public.pem");
const PLATFORM_PRIVATE: &str = include_str!("fixtures/platform_private.pem");
const PLATFORM_CERT: &str = include_str!("fixtures/platform_cert.pem");
const API_V3_KEY: &str = "0123456789ABCDEF0123456789ABCDEF";
const MCH_ID: &str = "1900000001";
const APP_ID: &str = "wx1234567890abcdef";
const SERIAL_NO: &str = "MERCHANT_SERIAL_001";
const PLATFORM_SERIAL: &str = "PLATFORM_SERIAL_NEW";

#[derive(Clone)]
struct MockState {
  certs_body: String,
  response_body: Arc<Mutex<String>>,
  requests: Arc<Mutex<Vec<String>>>,
}

async fn mock_api(
  State(state): State<MockState>,
  method: Method,
  uri: Uri,
  _headers: HeaderMap,
  _body: Bytes,
) -> Response {
  let path = uri
    .path_and_query()
    .map_or_else(|| uri.path().to_string(), |pq| pq.as_str().to_string());
  state
    .requests
    .lock()
    .unwrap()
    .push(format!("{} {path}", method.as_str()));

  if uri.path() == "/v3/certificates" {
    // The certificates endpoint is intentionally unsigned: the payload is
    // encrypted with the merchant APIv3 key instead.
    return Response::builder()
      .status(StatusCode::OK)
      .header("content-type", "application/json")
      .body(axum::body::Body::from(state.certs_body.clone()))
      .unwrap();
  }

  let body = state.response_body.lock().unwrap().clone();
  let timestamp = "1700000000";
  let nonce = "mocknonce";
  let message = format!("{timestamp}\n{nonce}\n{body}\n");
  let signature = RsaSigner::from_pem(PLATFORM_PRIVATE)
    .unwrap()
    .sign(HashAlgorithm::Sha256, message.as_bytes())
    .unwrap();
  Response::builder()
    .status(StatusCode::OK)
    .header("content-type", "application/json")
    .header("Wechatpay-Timestamp", timestamp)
    .header("Wechatpay-Nonce", nonce)
    .header("Wechatpay-Signature", signature)
    .header("Wechatpay-Serial", PLATFORM_SERIAL)
    .header("Wechatpay-Signature-Type", "WECHATPAY2-SHA256-RSA2048")
    .body(axum::body::Body::from(body))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let app = Router::new().fallback(any(mock_api)).with_state(state);
  let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
  let addr = listener.local_addr().unwrap();
  tokio::spawn(async move {
    axum::serve(listener, app).await.unwrap();
  });
  format!("http://{addr}")
}

fn encrypted_certificates_body() -> String {
  let ciphertext = aes256_gcm_encrypt(
    API_V3_KEY.as_bytes(),
    b"certnonce123",
    b"certificate",
    PLATFORM_CERT.as_bytes(),
  )
  .unwrap();
  serde_json::json!({
    "data": [{
      "serial_no": PLATFORM_SERIAL,
      "effective_time": "2024-01-01T00:00:00+08:00",
      "expire_time": "2036-12-31T23:59:59+08:00",
      "encrypt_certificate": {
        "algorithm": "AEAD_AES_256_GCM",
        "nonce": "certnonce123",
        "associated_data": "certificate",
        "ciphertext": base64_encode(&ciphertext),
      }
    }]
  })
  .to_string()
}

#[tokio::test]
async fn downloads_and_uses_platform_certificates_lazily() {
  let state = MockState {
    certs_body: encrypted_certificates_body(),
    response_body: Arc::new(Mutex::new(
      r#"{"code_url":"weixin://wxpay/bizpayurl?pr=cert"}"#.to_string(),
    )),
    requests: Arc::new(Mutex::new(Vec::new())),
  };
  let requests = state.requests.clone();
  let base = spawn_mock(state).await;

  // No platform key registered: the client must fetch /v3/certificates first.
  let config = WechatConfig::new(MCH_ID, APP_ID, SERIAL_NO, API_V3_KEY, MERCHANT_PRIVATE)
    .unwrap()
    .base_url(&base)
    .notify_url("https://merchant.example.com/wechat/notify");
  let client = WechatClient::new(config).unwrap();
  assert!(!client.config().has_platform_keys());

  let resp = client
    .create_payment(&CreatePaymentRequest::new(
      "ORDER_CERT_1",
      Amount::from_cents(1),
      "cert test",
      PaymentScene::Native,
    ))
    .await
    .unwrap();
  match resp.payload {
    PaymentPayload::QrCode { code_url } => assert_eq!(code_url, "weixin://wxpay/bizpayurl?pr=cert"),
    other => panic!("unexpected payload: {other:?}"),
  }
  assert!(client.config().has_platform_keys());
  let certs = client.config().platform_certificates();
  assert_eq!(certs.len(), 1);
  assert_eq!(certs[0].serial_no, PLATFORM_SERIAL);

  let requests = requests.lock().unwrap();
  assert_eq!(requests[0], "GET /v3/certificates");
  assert_eq!(requests[1], "POST /v3/pay/transactions/native");
}

#[tokio::test]
async fn explicit_refresh_and_sensitive_encryption() {
  let state = MockState {
    certs_body: encrypted_certificates_body(),
    response_body: Arc::new(Mutex::new("{}".to_string())),
    requests: Arc::new(Mutex::new(Vec::new())),
  };
  let base = spawn_mock(state).await;
  let config = WechatConfig::new(MCH_ID, APP_ID, SERIAL_NO, API_V3_KEY, MERCHANT_PRIVATE)
    .unwrap()
    .base_url(&base);
  let client = WechatClient::new(config).unwrap();

  let certs = client.refresh_platform_certificates().await.unwrap();
  assert_eq!(certs.len(), 1);
  assert!(!certs[0].is_expired());
  assert!(certs[0].verifier().is_ok());

  // encrypt_sensitive uses the newest platform certificate (RSA-OAEP SHA-1);
  // decrypt with the platform private key to verify.
  let (serial, ciphertext) = client.encrypt_sensitive("张三").unwrap();
  assert_eq!(serial, PLATFORM_SERIAL);
  let plaintext = RsaSigner::from_pem(PLATFORM_PRIVATE)
    .unwrap()
    .decrypt_oaep_sha1(&ciphertext)
    .unwrap();
  assert_eq!(plaintext, "张三".as_bytes());

  // Merchant-side decrypt: encrypt with the merchant public key, then decrypt.
  let encrypted = RsaVerifier::from_pem(MERCHANT_PUBLIC)
    .unwrap()
    .encrypt_oaep_sha1("李四".as_bytes())
    .unwrap();
  assert_eq!(client.decrypt_sensitive(&encrypted).unwrap(), "李四");
}

#[test]
fn select_newest_skips_expired_certificates() {
  let cert = PlatformCertificate {
    serial_no: "A".into(),
    effective_time: "2020-01-01T00:00:00+08:00".into(),
    expire_time: "2021-01-01T00:00:00+08:00".into(),
    public_key_pem: PLATFORM_CERT.into(),
  };
  let newest = PlatformCertificate {
    serial_no: "B".into(),
    effective_time: "2024-01-01T00:00:00+08:00".into(),
    expire_time: "2099-01-01T00:00:00+08:00".into(),
    public_key_pem: PLATFORM_CERT.into(),
  };
  let middle = PlatformCertificate {
    serial_no: "C".into(),
    effective_time: "2023-01-01T00:00:00+08:00".into(),
    expire_time: "2098-01-01T00:00:00+08:00".into(),
    public_key_pem: PLATFORM_CERT.into(),
  };
  let certs = [cert, middle, newest];
  let selected = select_newest(&certs).unwrap();
  assert_eq!(selected.serial_no, "B");
}

#[test]
fn decrypt_certificates_response_rejects_bad_key() {
  let body = encrypted_certificates_body();
  let err = decrypt_certificates_response(b"WRONG_KEY_0123456789ABCDEF012345", &body).unwrap_err();
  assert!(matches!(err, rspay_core::Error::Crypto(_)), "got {err:?}");
}

#[test]
fn decrypt_certificates_response_accepts_platform_certificate_pem() {
  let body = encrypted_certificates_body();
  let certs = decrypt_certificates_response(API_V3_KEY.as_bytes(), &body).unwrap();
  assert_eq!(certs[0].public_key_pem, PLATFORM_CERT);
  // The PEM is a certificate, and its public key parses.
  let parsed = certs[0].certificate().unwrap();
  assert_eq!(parsed.subject, "CN=WechatPay Platform Test");
  // Sanity: unused import guard for HashMap in helper below.
  let _: HashMap<String, String> = HashMap::new();
}

fn base64_encode(data: &[u8]) -> String {
  const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  let mut out = String::new();
  for chunk in data.chunks(3) {
    let b0 = u32::from(chunk[0]);
    let b1 = u32::from(*chunk.get(1).unwrap_or(&0));
    let b2 = u32::from(*chunk.get(2).unwrap_or(&0));
    let n = (b0 << 16) | (b1 << 8) | b2;
    out.push(TABLE[((n >> 18) & 63) as usize] as char);
    out.push(TABLE[((n >> 12) & 63) as usize] as char);
    out.push(if chunk.len() > 1 {
      TABLE[((n >> 6) & 63) as usize] as char
    } else {
      '='
    });
    out.push(if chunk.len() > 2 {
      TABLE[(n & 63) as usize] as char
    } else {
      '='
    });
  }
  out
}
