# rspay-cmbpay

[![Crates.io](https://img.shields.io/crates/v/rspay-cmbpay.svg)](https://crates.io/crates/rspay-cmbpay)
[![docs.rs](https://img.shields.io/docsrs/rspay-cmbpay)](https://docs.rs/rspay-cmbpay)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

CMB (招商银行) aggregated payment channel for rspay.

## Features

- SM2/SM3 signing and verification (default distinguishing identifier)
- SM4-ECB sensitive-field encryption and SM2 digital envelope (`Encryptor`, `*_encrypted`)
- QR code apply / online pay / barcode pay / order query / refund / close / cancel
- Service window pay, Alipay native / APP / WAP, order QR code, WeChat mini program order,
  UnionPay cloud pay, e-CNY unified order / payment / sub-wallet, WeChat PAP query,
  OpenID query, statement download URL
- Bill record (对账文件) with dedicated host config and signing protocol, plus
  `BillChannel` (`apply_bill` / `download_bill`)
- Notification verification, typed parsing (`parse_notify_data` / `parse_notify`) and signed acknowledgement
- Error inspection helpers: `PubResp::is_comm_fail` / `PubResp::is_system_error`, `is_system_error(&Error)`

## Example

```rust,no_run
use rspay_cmbpay::{CmbpayClient, CmbpayConfig};
use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};

# async fn demo() -> rspay_core::Result<()> {
let config = CmbpayConfig::new(
  "APP_ID",
  "APP_SECRET",
  "MER_ID",
  std::fs::read_to_string("sm2_private.hex").unwrap(),
  std::fs::read_to_string("cmb_public.b64").unwrap(),
)?;
let client = CmbpayClient::new(config)?;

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
