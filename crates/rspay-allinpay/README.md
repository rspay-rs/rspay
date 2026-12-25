# rspay-allinpay

[![Crates.io](https://img.shields.io/crates/v/rspay-allinpay.svg)](https://crates.io/crates/rspay-allinpay)
[![docs.rs](https://img.shields.io/docsrs/rspay-allinpay)](https://docs.rs/rspay-allinpay)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

Allinpay (通联支付) payment channel for rspay.

## Features

- RSA-SHA1 signing with `cusid` / `appid` / `signtype` / `version` / `randomstr`
- Unified pay, scan pay, native pay, native close
- Query, query confirm, refund, cancel, close
- Notification verification and parsing: `parse_notify` (raw map) and `parse_notify_data`
  (typed `AllinpayNotify` with `fields` preserving extension fields)

## Example

```rust,no_run
use rspay_allinpay::{AllinpayClient, AllinpayConfig};
use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};

# async fn demo() -> rspay_core::Result<()> {
let config = AllinpayConfig::new(
  "CUS_ID",
  "APP_ID",
  std::fs::read_to_string("app_private_key.pem").unwrap(),
  std::fs::read_to_string("allinpay_public_key.pem").unwrap(),
)?
.notify_url("https://example.com/allinpay/notify");
let client = AllinpayClient::new(config)?;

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
