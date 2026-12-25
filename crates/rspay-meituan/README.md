# rspay-meituan

[![Crates.io](https://img.shields.io/crates/v/rspay-meituan.svg)](https://crates.io/crates/rspay-meituan)
[![docs.rs](https://img.shields.io/docsrs/rspay-meituan)](https://docs.rs/rspay-meituan)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

Meituan Pay (美团支付) channel for rspay.

## Features

- JSON API with SHA-256 signing (`sorted k=v&...&key=APP_SECRET`, lower-case hex)
- Precreate for Native / JSAPI / App / H5, barcode pay, query, refund, refund query,
  cancel and close
- JSAPI cashier URL + SDK parameters
- Asynchronous notification verification (form-urlencoded or JSON) and parsing
- `notify_ack` = `{"status":"SUCCESS"}`

## Example

```rust,no_run
use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
use rspay_meituan::{MeituanClient, MeituanConfig};

# async fn demo() -> rspay_core::Result<()> {
let config = MeituanConfig::new("APP_ID", "APP_SECRET", "MERCHANT_ID")?
  .notify_url("https://example.com/meituan/notify");
let client = MeituanClient::new(config)?;

let resp = client
  .create_payment(&CreatePaymentRequest::new(
    "ORDER_0001",
    Amount::from_cents(100),
    "Demo order",
    PaymentScene::Native,
  ))
  .await?;
println!("{resp:?}");
# Ok(())
# }
```
