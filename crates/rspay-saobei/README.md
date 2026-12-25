# rspay-saobei

[![Crates.io](https://img.shields.io/crates/v/rspay-saobei.svg)](https://crates.io/crates/rspay-saobei)
[![docs.rs](https://img.shields.io/docsrs/rspay-saobei)](https://docs.rs/rspay-saobei)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

Saobei (扫呗) payment channel for rspay.

## Features

- MD5 signing with `access_token` (`sorted k=v&...&access_token=...`)
- Mini program pay, barcode pay, query, refund, refund query
- Notification verification and parsing: `parse_notify` (raw map) and `parse_notify_data`
  (typed `SaobeiNotify` with `fields` preserving extension fields)

## Example

```rust,no_run
use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
use rspay_saobei::{SaobeiClient, SaobeiConfig};

# async fn demo() -> rspay_core::Result<()> {
let config = SaobeiConfig::new("INST_NO", "key", "MERCHANT_NO", "TERMINAL_ID", "ACCESS_TOKEN")?;
let client = SaobeiClient::new(config)?;

let resp = client
  .create_payment(&CreatePaymentRequest::new(
    "ORDER_0001",
    Amount::from_cents(100),
    "Demo order",
    PaymentScene::Jsapi {
      openid: "openid_1".into(),
    },
  ))
  .await?;
println!("{resp:?}");
# Ok(())
# }
```
