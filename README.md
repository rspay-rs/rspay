# rspay

[![Crates.io](https://img.shields.io/crates/v/rspay.svg)](https://crates.io/crates/rspay)
[![docs.rs](https://img.shields.io/docsrs/rspay)](https://docs.rs/rspay)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

A Rust payment SDK comparable to [`go-pay/gopay`](https://github.com/go-pay/gopay) — a unified, async-first
aggregation of Chinese payment channels.

## Features

- **Alipay (支付宝 openapi v2)**
  - RSA2 / RSA request signing, PKCS#1 and PKCS#8 keys, bare base64 keys
  - Public-key mode and **public-key certificate mode** (`app_cert_sn`, `alipay_root_cert_sn`)
  - `alipay.trade.precreate`, `alipay.trade.create`, `alipay.trade.app.pay`,
    `alipay.trade.wap.pay`, `alipay.trade.page.pay`
  - `alipay.trade.query`, `alipay.trade.close`, `alipay.trade.cancel`, `alipay.trade.refund`,
    `alipay.trade.page.refund`, `alipay.trade.fastpay.refund.query`
  - `alipay.trade.order.settle`, `alipay.trade.order.settle.query` (分账)
  - `alipay.fund.trans.uni.transfer`, `alipay.fund.trans.common.query` (转账)
  - Synchronous response verification over the exact raw JSON response node
  - Asynchronous notification verification and parsing
- **WeChat Pay v3 (微信支付 API v3)**
  - `WECHATPAY2-SHA256-RSA2048` request signing
  - JSAPI / 小程序、Native、H5、App 下单
  - 订单查询、关单、退款、退款查询
  - 分账：`POST /v3/profitsharing/orders`、查询、回退、解冻、添加/删除接收方
  - 商家转账：`POST /v3/transfer/batches`、批次查询、明细查询
  - **Platform certificate auto-download** (`GET /v3/certificates`), AES-256-GCM decryption,
    newest-certificate selection and optional 12-hour background refresh
  - Response and notification signature verification (platform certificate or WeChat Pay public key)
  - Notification decryption with AES-256-GCM
  - Sensitive-field RSA-OAEP encryption / decryption
- **Unified abstraction**
  - `PaymentChannel` trait implemented by every channel
  - Shared types: `Amount` (integer cents, exact decimal parsing), `PaymentScene`,
    `TradeState`, `RefundState`, `NotifyEvent`, `Error`
- **No C toolchain needed** — uses pure-Rust `rsa`, `aes-gcm`, `x509-parser` and rustls

## Workspace layout

| Crate | Description |
|-------|-------------|
| [`rspay`](crates/rspay) | Umbrella crate with feature flags `alipay`, `wechat` |
| [`rspay-core`](crates/rspay-core) | Shared types, cryptography, HTTP client, `PaymentChannel` trait |
| [`rspay-alipay`](crates/rspay-alipay) | Alipay openapi v2 channel |
| [`rspay-wechat`](crates/rspay-wechat) | WeChat Pay v3 channel |

## Installation

```toml
[dependencies]
rspay = { version = "0.1", features = ["alipay", "wechat"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Or depend on a single channel:

```toml
[dependencies]
rspay-alipay = "0.1"
# or
rspay-wechat = "0.1"
```

## Quick start

### Alipay Native payment

```rust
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

### Alipay certificate mode

```rust
use rspay::alipay::{AlipayClient, AlipayConfig};

let config = AlipayConfig::with_certs(
  "2021000000000000",
  std::fs::read_to_string("app_private_key.pem").unwrap(),
  std::fs::read("appPublicCert.crt").unwrap(),
  std::fs::read("alipayPublicCert.crt").unwrap(),
  std::fs::read("alipayRootCert.crt").unwrap(),
)?;
let client = AlipayClient::new(config)?;
```

`app_cert_sn` and `alipay_root_cert_sn` are computed with the same algorithm as the
Go SDK (Go `pkix.Name.String()` ordering + MD5), so existing certificates work as-is.

### WeChat Pay v3 Native payment

```rust
use rspay::wechat::{WechatClient, WechatConfig};
use rspay::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};

#[tokio::main]
async fn main() -> rspay::Result<()> {
  // Platform certificates are downloaded lazily on the first request, or
  // eagerly via `client.refresh_platform_certificates().await?`.
  // Enable `auto_refresh_platform_certs(true)` to refresh every 12 hours.
  let config = WechatConfig::new(
    "1900000001",
    "wx1234567890abcdef",
    "MERCHANT_CERT_SERIAL",
    "0123456789ABCDEF0123456789ABCDEF",
    std::fs::read_to_string("apiclient_key.pem").unwrap(),
  )?
  .auto_refresh_platform_certs(true);
  let client = WechatClient::new(config)?;
  client.init_platform_certificates().await?;

  let resp = client
    .create_payment(
      &CreatePaymentRequest::new(
        "ORDER_0001",
        Amount::from_cents(1),
        "Demo order",
        PaymentScene::Native,
      )
      .with_notify_url("https://example.com/wechat/notify"),
    )
    .await?;
  println!("{resp:?}");
  Ok(())
}
```

If you use the WeChat Pay public key (instead of platform certificates), register it
manually; X.509 certificate PEMs are also accepted:

```rust
let config = WechatConfig::new(/* ... */)?
  .with_platform_key("PUB_KEY_ID_...", std::fs::read_to_string("wechat_public_key.pem").unwrap())?;
```

### Verifying asynchronous notifications

```rust
use rspay::{NotifyRequest, PaymentChannel};

// Axum handler body example:
let notify = NotifyRequest::new(
  headers.into_iter().map(|(k, v)| (k.to_string(), v.to_str().unwrap().to_string())).collect(),
  body_bytes,
);
let event = client.verify_notify(&notify)?;
assert_eq!(event.out_trade_no, "ORDER_0001");
```

Alipay notifications arrive as `application/x-www-form-urlencoded`; WeChat Pay v3
notifications arrive as JSON with `Wechatpay-*` signature headers and an
AES-256-GCM encrypted `resource`. Both are normalized into `NotifyEvent`.

### Unified channel

```rust
use std::sync::Arc;
use rspay::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};

async fn pay(channel: Arc<dyn PaymentChannel>) -> rspay::Result<()> {
  let req = CreatePaymentRequest::new(
    "ORDER_0001",
    Amount::from_yuan_str("0.01")?,
    "Demo order",
    PaymentScene::Native,
  );
  let resp = channel.create_payment(&req).await?;
  println!("[{}] {:?}", channel.name(), resp.payload);
  Ok(())
}
```

## Error handling

All fallible operations return `rspay::Result<T>`. Business errors from a channel are
mapped to `Error::Channel(ChannelError)`:

```rust
match client.query_payment(&req).await {
  Ok(resp) => println!("state = {:?}", resp.state),
  Err(rspay::Error::Channel(err)) => {
    eprintln!("code={} message={} sub_code={:?}", err.code, err.message, err.sub_code);
  }
  Err(err) => eprintln!("unexpected: {err}"),
}
```

## Security notes

- Keys and APIv3 keys are never logged; `Debug` implementations redact secrets.
- `Amount` parses decimal yuan strings without floating point.
- RSA keys support PKCS#1 / PKCS#8 and bare base64 blobs (Alipay console format).
- `reqwest` is built with rustls (no OpenSSL / system dependency).

## Development

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

## License

Apache-2.0 © rspay contributors
