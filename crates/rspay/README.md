# rspay

[![Crates.io](https://img.shields.io/crates/v/rspay.svg)](https://crates.io/crates/rspay)
[![docs.rs](https://img.shields.io/docsrs/rspay)](https://docs.rs/rspay)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

A Rust payment SDK comparable to [`go-pay/gopay`](https://github.com/go-pay/gopay) — a unified, async-first
aggregation of Chinese payment channels.

## Channels

- **Alipay** (openapi v2 & OpenAPI v3) — `alipay` feature
- **WeChat Pay** (API v3 & v2 XML) — `wechat` feature
- **Douyin Pay** — `douyin` feature
- **QQ Pay** (XML) — `qq` feature
- **Apple App Store Server API** — `apple` feature
- **PayPal REST API** — `paypal` feature
- **Stripe REST API** — `stripe` feature
- **Lakala (拉卡拉)** — `lakala` feature
- **Allinpay (通联支付)** — `allinpay` feature
- **Saobei (扫呗)** — `saobei` feature
- **CMB (招商银行)** — `cmbpay` feature
- **JD Pay (京东支付)** — `jdpay` feature
- **Meituan Pay (美团支付)** — `meituan` feature
- **Unified notification dispatch** (`rspay-notify` + desirable) — `notify` feature

## Installation

```toml
[dependencies]
rspay = { version = "0.2", features = ["alipay", "wechat", "douyin", "qq", "apple", "paypal", "stripe", "lakala", "allinpay", "saobei", "cmbpay", "jdpay", "meituan", "notify"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

All features are enabled by default; disable default features to compile only the channels you use.

## Quick start

```rust,no_run
use rspay::alipay::{AlipayClient, AlipayConfig};
use rspay::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};

#[tokio::main]
async fn main() -> rspay::Result<()> {
  let config = AlipayConfig::new(
    "2021000000000000",
    std::fs::read_to_string("app_private_key.pem").unwrap(),
    std::fs::read_to_string("alipay_public_key.pem").unwrap(),
  )?;
  let client = AlipayClient::new(config)?;

  let resp = client
    .create_payment(
      &CreatePaymentRequest::new(
        "ORDER_0001",
        Amount::from_yuan_str("0.01")?,
        "Demo order",
        PaymentScene::Native,
      )
      .with_notify_url("https://example.com/alipay/notify"),
    )
    .await?;
  println!("{resp:?}");
  Ok(())
}
```

Every payment channel implements the channel-agnostic `PaymentChannel` trait (and optionally
`SettlementChannel` / `BillChannel`), so business code can stay behind `Arc<dyn PaymentChannel>`.
`AppleClient` is a subscription / notification client rather than a `PaymentChannel`.

See the [workspace README](https://github.com/rspay-rs/rspay#readme) for the full feature matrix and
per-channel examples.
