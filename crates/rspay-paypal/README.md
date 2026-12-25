# rspay-paypal

[![Crates.io](https://img.shields.io/crates/v/rspay-paypal.svg)](https://crates.io/crates/rspay-paypal)
[![docs.rs](https://img.shields.io/docsrs/rspay-paypal)](https://docs.rs/rspay-paypal)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

PayPal REST API channel for rspay.

## Features

- OAuth2 client-credentials token with automatic refresh
- Orders v2: create / detail / JSON Patch update / authorize / capture / confirm
- Payments v2: authorization, capture, refund details and refund creation
- Payouts: batch payout, batch/item details, cancel unclaimed item
- Catalog Products v1: create / list / detail / update
- Subscriptions v1: billing plans (create / list / detail / update / activate /
  deactivate / update pricing) and subscriptions (create / detail / update /
  revise / suspend / cancel / activate / capture / list transactions)
- Payment Tokens v3 (vault): setup tokens and payment tokens
- Orders v2 tracking: add tracking number and update/cancel a tracker
- Invoicing v2: invoices, payments, refunds, templates and QR code generation
- Webhooks: create / list / show / update / delete, event lookup and
  signature verification through PayPal's `verify-webhook-signature` API
- Typed webhook notifications: `verify_webhook_notify` returns the decoded `WebhookEvent`
- `PaymentChannel` implementation (create / query / refund / notify async verification)

## Example

```rust,no_run
use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
use rspay_paypal::{PaypalClient, PaypalConfig};

# async fn demo() -> rspay_core::Result<()> {
let config = PaypalConfig::sandbox("CLIENT_ID", "CLIENT_SECRET")
  .unwrap()
  .webhook_id("WH-123456789");
let client = PaypalClient::new(config).await?;

let resp = client
  .create_payment(&CreatePaymentRequest::new(
    "ORDER_0001",
    Amount::from_cents(800),
    "Demo order",
    PaymentScene::H5,
  ))
  .await?;
println!("{resp:?}");
# Ok(())
# }
```
