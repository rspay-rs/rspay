//! Umbrella-crate integration test: every channel client can be constructed
//! through the `rspay` re-exports, coerced into the unified capability traits
//! (`PaymentChannel`, `SettlementChannel`, `BillChannel`) and registered on a
//! single `NotifyRouter`.

#![cfg(all(
  feature = "alipay",
  feature = "wechat",
  feature = "douyin",
  feature = "qq",
  feature = "apple",
  feature = "paypal",
  feature = "stripe",
  feature = "lakala",
  feature = "allinpay",
  feature = "saobei",
  feature = "cmbpay",
  feature = "jdpay",
  feature = "meituan",
  feature = "notify"
))]

use std::sync::Arc;

use rspay::notify::NotifyRouter;
use rspay::{BillChannel, NotifyEvent, PaymentChannel, SettlementChannel};

const APP_PRIVATE: &str = include_str!("fixtures/app_private.pem");
const ALIPAY_PUBLIC: &str = include_str!("fixtures/alipay_public.pem");
const WECHAT_MERCHANT_PRIVATE: &str = include_str!("fixtures/merchant_private.pem");
const DOUYIN_MERCHANT_PRIVATE: &str = include_str!("fixtures/douyin_merchant_private.pem");
const DOUYIN_PLATFORM_PUBLIC: &str = include_str!("fixtures/douyin_platform_public.pem");
const APPLE_KEY: &str = include_str!("fixtures/apple_key_sec1.pem");
const JDPAY_MERCHANT_PRIVATE: &str = include_str!("fixtures/merchant_private.pem");
const JDPAY_PLATFORM_PUBLIC: &str = include_str!("fixtures/platform_public.pem");
const ALLINPAY_PRIVATE: &str = include_str!("fixtures/allinpay_private.pem");
const CMB_PRIVATE_HEX: &str = include_str!("fixtures/sm2_private.hex");
const CMB_PUBLIC_B64: &str = include_str!("fixtures/cmb_public.b64");

const JDPAY_DES_KEY: &str = "ta4E/aspLA3lgFGKmNDNRYU92RkZ4w2t";

fn alipay_client() -> Arc<dyn PaymentChannel> {
  let config = rspay::alipay::AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC).unwrap();
  Arc::new(rspay::alipay::AlipayClient::new(config).unwrap())
}

fn alipay_v3_client() -> Arc<dyn PaymentChannel> {
  let config = rspay::alipay::AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC).unwrap();
  Arc::new(rspay::alipay::AlipayV3Client::new(config).unwrap())
}

fn wechat_client() -> Arc<dyn PaymentChannel> {
  let config = rspay::wechat::WechatConfig::new(
    "1900000001",
    "wx1234567890abcdef",
    "MERCHANT_SERIAL_001",
    "0123456789ABCDEF0123456789ABCDEF",
    WECHAT_MERCHANT_PRIVATE,
  )
  .unwrap();
  Arc::new(rspay::wechat::WechatClient::new(config).unwrap())
}

fn wechat_v2_client() -> Arc<dyn PaymentChannel> {
  let config = rspay::wechat::v2::WechatV2Config::new(
    "wx1234567890abcdef",
    "1900000001",
    "0123456789abcdef0123456789abcdef",
  )
  .unwrap();
  Arc::new(rspay::wechat::v2::WechatV2Client::new(config).unwrap())
}

fn douyin_client() -> Arc<dyn PaymentChannel> {
  let config = rspay::douyin::DouyinConfig::new(
    "1900000001",
    "MERCHANT_SERIAL_001",
    "0123456789ABCDEF0123456789ABCDEF",
    DOUYIN_MERCHANT_PRIVATE,
  )
  .unwrap()
  .app_id("dy1234567890abcdef")
  .with_platform_key("PLATFORM_SERIAL_001", DOUYIN_PLATFORM_PUBLIC)
  .unwrap();
  Arc::new(rspay::douyin::DouyinClient::new(config).unwrap())
}

fn qq_client() -> Arc<dyn PaymentChannel> {
  let config = rspay::qq::QqConfig::new("1368139502", "GFDS8j98rewnmgl45wHTt980jg543abc").unwrap();
  Arc::new(rspay::qq::QqClient::new(config).unwrap())
}

fn paypal_client() -> Arc<dyn PaymentChannel> {
  let config = rspay::paypal::PaypalConfig::sandbox("client-id", "client-secret").unwrap();
  Arc::new(rspay::paypal::PaypalClient::new_lazy(config).unwrap())
}

fn stripe_client() -> Arc<dyn PaymentChannel> {
  let config = rspay::stripe::StripeConfig::new("sk_test_123").unwrap();
  Arc::new(rspay::stripe::StripeClient::new(config).unwrap())
}

fn lakala_client() -> Arc<dyn PaymentChannel> {
  let config = rspay::lakala::LakalaConfig::new("PARTNER123", "cred123").unwrap();
  Arc::new(rspay::lakala::LakalaClient::new(config).unwrap())
}

fn allinpay_client() -> Arc<dyn PaymentChannel> {
  let config =
    rspay::allinpay::AllinpayConfig::new("1900000001", "app_001", ALLINPAY_PRIVATE, ALIPAY_PUBLIC).unwrap();
  Arc::new(rspay::allinpay::AllinpayClient::new(config).unwrap())
}

fn saobei_client() -> Arc<dyn PaymentChannel> {
  let config =
    rspay::saobei::SaobeiConfig::new("INST_001", "key", "MCH_001", "TERM_001", "TOKEN_ABC").unwrap();
  Arc::new(rspay::saobei::SaobeiClient::new(config).unwrap())
}

fn cmbpay_client() -> Arc<dyn PaymentChannel> {
  let config = rspay::cmbpay::CmbpayConfig::new(
    "cmb_app",
    "cmb_secret",
    "MER_001",
    CMB_PRIVATE_HEX,
    CMB_PUBLIC_B64,
  )
  .unwrap();
  Arc::new(rspay::cmbpay::CmbpayClient::new(config).unwrap())
}

fn jdpay_client() -> Arc<dyn PaymentChannel> {
  let config = rspay::jdpay::JdpayConfig::new(
    "22294531",
    JDPAY_DES_KEY,
    JDPAY_MERCHANT_PRIVATE,
    JDPAY_PLATFORM_PUBLIC,
  )
  .unwrap();
  Arc::new(rspay::jdpay::JdpayClient::new(config).unwrap())
}

fn meituan_client() -> Arc<dyn PaymentChannel> {
  let config = rspay::meituan::MeituanConfig::new("app_id", "app_secret", "merchant_id").unwrap();
  Arc::new(rspay::meituan::MeituanClient::new(config).unwrap())
}

#[test]
fn every_channel_exposes_payment_channel_trait() {
  let channels: Vec<(Arc<dyn PaymentChannel>, &str)> = vec![
    (alipay_client(), "alipay"),
    (alipay_v3_client(), "alipay"),
    (wechat_client(), "wechat"),
    (wechat_v2_client(), "wechat"),
    (douyin_client(), "douyin"),
    (qq_client(), "qq"),
    (paypal_client(), "paypal"),
    (stripe_client(), "stripe"),
    (lakala_client(), "lakala"),
    (allinpay_client(), "allinpay"),
    (saobei_client(), "saobei"),
    (cmbpay_client(), "cmbpay"),
    (jdpay_client(), "jdpay"),
    (meituan_client(), "meituan"),
  ];
  for (channel, expected_name) in channels {
    assert_eq!(channel.name(), expected_name);
  }
}

#[test]
fn capability_traits_are_implemented_where_expected() {
  // SettlementChannel: Alipay v2/v3, WeChat v3/v2, Douyin.
  let _: Arc<dyn SettlementChannel> = Arc::new(
    rspay::alipay::AlipayClient::new(
      rspay::alipay::AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC).unwrap(),
    )
    .unwrap(),
  );
  let _: Arc<dyn SettlementChannel> = Arc::new(
    rspay::alipay::AlipayV3Client::new(
      rspay::alipay::AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC).unwrap(),
    )
    .unwrap(),
  );
  let _: Arc<dyn SettlementChannel> = Arc::new(
    rspay::wechat::WechatClient::new(
      rspay::wechat::WechatConfig::new(
        "1900000001",
        "wx1234567890abcdef",
        "MERCHANT_SERIAL_001",
        "0123456789ABCDEF0123456789ABCDEF",
        WECHAT_MERCHANT_PRIVATE,
      )
      .unwrap(),
    )
    .unwrap(),
  );
  let _: Arc<dyn SettlementChannel> = Arc::new(
    rspay::wechat::v2::WechatV2Client::new(
      rspay::wechat::v2::WechatV2Config::new(
        "wx1234567890abcdef",
        "1900000001",
        "0123456789abcdef0123456789abcdef",
      )
      .unwrap(),
    )
    .unwrap(),
  );
  let _: Arc<dyn SettlementChannel> = Arc::new(
    rspay::douyin::DouyinClient::new(
      rspay::douyin::DouyinConfig::new(
        "1900000001",
        "MERCHANT_SERIAL_001",
        "0123456789ABCDEF0123456789ABCDEF",
        DOUYIN_MERCHANT_PRIVATE,
      )
      .unwrap()
      .app_id("dy1234567890abcdef"),
    )
    .unwrap(),
  );

  // BillChannel: Alipay v2/v3, WeChat v3/v2, Douyin, CMB, Lakala, QQ.
  let bill_channels: Vec<Arc<dyn BillChannel>> = vec![
    Arc::new(
      rspay::alipay::AlipayClient::new(
        rspay::alipay::AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC).unwrap(),
      )
      .unwrap(),
    ),
    Arc::new(
      rspay::alipay::AlipayV3Client::new(
        rspay::alipay::AlipayConfig::new("2021000000000001", APP_PRIVATE, ALIPAY_PUBLIC).unwrap(),
      )
      .unwrap(),
    ),
    Arc::new(
      rspay::wechat::WechatClient::new(
        rspay::wechat::WechatConfig::new(
          "1900000001",
          "wx1234567890abcdef",
          "MERCHANT_SERIAL_001",
          "0123456789ABCDEF0123456789ABCDEF",
          WECHAT_MERCHANT_PRIVATE,
        )
        .unwrap(),
      )
      .unwrap(),
    ),
    Arc::new(
      rspay::wechat::v2::WechatV2Client::new(
        rspay::wechat::v2::WechatV2Config::new(
          "wx1234567890abcdef",
          "1900000001",
          "0123456789abcdef0123456789abcdef",
        )
        .unwrap(),
      )
      .unwrap(),
    ),
    Arc::new(
      rspay::douyin::DouyinClient::new(
        rspay::douyin::DouyinConfig::new(
          "1900000001",
          "MERCHANT_SERIAL_001",
          "0123456789ABCDEF0123456789ABCDEF",
          DOUYIN_MERCHANT_PRIVATE,
        )
        .unwrap()
        .app_id("dy1234567890abcdef"),
      )
      .unwrap(),
    ),
    Arc::new(
      rspay::cmbpay::CmbpayClient::new(
        rspay::cmbpay::CmbpayConfig::new(
          "cmb_app",
          "cmb_secret",
          "MER_001",
          CMB_PRIVATE_HEX,
          CMB_PUBLIC_B64,
        )
        .unwrap(),
      )
      .unwrap(),
    ),
    Arc::new(
      rspay::lakala::LakalaClient::new(rspay::lakala::LakalaConfig::new("PARTNER123", "cred123").unwrap())
        .unwrap(),
    ),
    Arc::new(
      rspay::qq::QqClient::new(
        rspay::qq::QqConfig::new("1368139502", "GFDS8j98rewnmgl45wHTt980jg543abc").unwrap(),
      )
      .unwrap(),
    ),
    Arc::new(
      rspay::stripe::StripeClient::new(rspay::stripe::StripeConfig::new("sk_test_123").unwrap()).unwrap(),
    ),
  ];
  let names: Vec<&str> = bill_channels.iter().map(|channel| channel.name()).collect();
  assert_eq!(
    names,
    vec![
      "alipay", "alipay", "wechat", "wechat", "douyin", "cmbpay", "lakala", "qq", "stripe"
    ]
  );
}

#[test]
fn notify_router_registers_every_channel() {
  let mut router = NotifyRouter::new();
  let channels: Vec<(&str, Arc<dyn PaymentChannel>)> = vec![
    ("alipay", alipay_client()),
    ("alipay_v3", alipay_v3_client()),
    ("wechat", wechat_client()),
    ("wechat_v2", wechat_v2_client()),
    ("douyin", douyin_client()),
    ("qq", qq_client()),
    ("paypal", paypal_client()),
    ("stripe", stripe_client()),
    ("lakala", lakala_client()),
    ("allinpay", allinpay_client()),
    ("saobei", saobei_client()),
    ("cmbpay", cmbpay_client()),
    ("jdpay", jdpay_client()),
    ("meituan", meituan_client()),
  ];
  for (name, channel) in channels {
    router.register(name, channel, |_event: NotifyEvent| async { Ok(()) });
  }
  assert_eq!(router.channel_names().len(), 14);
  for name in [
    "alipay",
    "alipay_v3",
    "wechat",
    "wechat_v2",
    "douyin",
    "qq",
    "paypal",
    "stripe",
    "lakala",
    "allinpay",
    "saobei",
    "cmbpay",
    "jdpay",
    "meituan",
  ] {
    assert!(router.contains(name), "missing channel {name}");
    assert!(router.channel(name).is_some(), "missing channel {name}");
  }
  // Unknown channels are rejected by dispatch and acknowledged with 404 by handle.
  assert!(router.channel("unknown").is_none());
}

#[test]
fn apple_client_constructs_and_signs_bearer_token() {
  // Apple App Store Server API is a subscription/store channel rather than a
  // `PaymentChannel`; verify it constructs through the umbrella crate and can
  // generate a bearer token for the App Store Server API.
  let config = rspay::apple::AppleConfig::new(
    "57246542-96fe-1a63-e053-0824d011072a",
    "com.example.app",
    "KEY_ID",
    APPLE_KEY,
  )
  .unwrap();
  let client = rspay::apple::AppleClient::new(config).unwrap();
  let token = client.bearer_token().unwrap();
  assert_eq!(token.split('.').count(), 3);
}
