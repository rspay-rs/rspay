# rspay-qq

[![Crates.io](https://img.shields.io/crates/v/rspay-qq.svg)](https://crates.io/crates/rspay-qq)
[![docs.rs](https://img.shields.io/docsrs/rspay-qq)](https://docs.rs/rspay-qq)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

QQ Pay (QQ支付) channel for rspay.

## Features

- XML protocol with MD5 / HMAC-SHA256 signing (sorted `k=v&...&key=API_KEY`, uppercase hex)
- MicroPay / UnifiedOrder (APP / JSAPI / NATIVE / MINIAPP) / OrderQuery / CloseOrder /
  Reverse / Refund / RefundQuery
- Trade bill / fund bill (statement) requests
- Red packet APIs (create / query / bill download)
- Asynchronous notification parsing, signature verification and XML acknowledgement
- Optional client certificate (PKCS#8 / SEC1 PEM) for refund / reverse APIs

## Example

```rust,no_run
use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
use rspay_qq::{QqClient, QqConfig};

# async fn demo() -> rspay_core::Result<()> {
let config = QqConfig::new("1368139502", "API_KEY")
  .unwrap()
  .notify_url("https://example.com/qq/notify");
let client = QqClient::new(config)?;

let resp = client
  .create_payment(&CreatePaymentRequest::new(
    "ORDER_0001",
    Amount::from_cents(1),
    "Demo order",
    PaymentScene::Native,
  ))
  .await?;
println!("{resp:?}");
# Ok(())
# }
```
