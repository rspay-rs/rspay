# rspay-jdpay

[![Crates.io](https://img.shields.io/crates/v/rspay-jdpay.svg)](https://crates.io/crates/rspay-jdpay)
[![docs.rs](https://img.shields.io/docsrs/rspay-jdpay)](https://docs.rs/rspay-jdpay)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

JD Pay (京东支付) V2.0 channel for rspay.

## Features

- XML envelope with 3DES-ECB field encryption (4-byte length prefix + zero padding, hex,
  base64 outer `<encrypt>`) and raw RSA PKCS#1 v1.5 SHA-256 signing
  (`RSA/ECB/PKCS1Padding` over the lowercase hex digest)
- Unified order (`uniorder`), barcode pay (`fkmPay`), query, refund, revoke,
  refund query, user relation
- PC / H5 `saveOrder` signed and encrypted form generation (`PaymentPayload::FormPost`)
- APP SDK parameters (`signData` MD5)
- Asynchronous notification decryption, verification and parsing
- `notify_ack` = `success`

## Example

```rust,no_run
use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
use rspay_jdpay::{JdpayClient, JdpayConfig};

# async fn demo() -> rspay_core::Result<()> {
let config = JdpayConfig::new(
  "22294531",
  std::fs::read_to_string("des_key.txt").unwrap(),
  std::fs::read_to_string("merchant_private.pem").unwrap(),
  std::fs::read_to_string("jdpay_public.pem").unwrap(),
)?
.notify_url("https://example.com/jdpay/notify");
let client = JdpayClient::new(config)?;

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
