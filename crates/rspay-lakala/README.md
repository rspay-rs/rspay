# rspay-lakala

[![Crates.io](https://img.shields.io/crates/v/rspay-lakala.svg)](https://crates.io/crates/rspay-lakala)
[![docs.rs](https://img.shields.io/docsrs/rspay-lakala)](https://docs.rs/rspay-lakala)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

Lakala (拉卡拉) payment channel for rspay.

## Features

- SHA-256 signing (`{partner_code}&{time}&{nonce_str}&{credential_code}`)
- QR code / Native / H5 / JSAPI / mini program / Native JSAPI / retail /
  web gateway / SDK orders
- Jump pages: QR code, H5, Alipay+ H5, WeChat / Alipay / Alipay+ JSAPI
- Customs reports (报关): single / separate create, status, modify and resend
- Order status query, close, refund and refund query
- Exchange rate, encryption key, order list, transaction list, settlements, coupons
- Notification verification and parsing

## Example

```rust,no_run
use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
use rspay_lakala::{LakalaClient, LakalaConfig};

# async fn demo() -> rspay_core::Result<()> {
let config = LakalaConfig::new("PARTNER_CODE", "CREDENTIAL_CODE")?
  .notify_url("https://example.com/lakala/notify");
let client = LakalaClient::new(config)?;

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
