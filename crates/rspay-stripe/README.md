# rspay-stripe

[![Crates.io](https://img.shields.io/crates/v/rspay-stripe.svg)](https://crates.io/crates/rspay-stripe)
[![docs.rs](https://img.shields.io/docsrs/rspay-stripe)](https://docs.rs/rspay-stripe)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

Stripe REST API channel for rspay.

## Features

- Form-encoded REST API (`application/x-www-form-urlencoded`) with HTTP Basic
  secret-key authentication and the `Stripe-Version` header
- Bracketed form encoding for nested parameters (`metadata[order_id]`,
  `line_items[0][price_data][unit_amount]`) with `extra` merging
- PaymentIntents: create / retrieve / confirm / capture / cancel / search /
  list, with `Idempotency-Key` support and optional network retries
  (`max_network_retries` on 429 / 5xx / transport errors)
- Checkout Sessions: create / retrieve / expire / list / line items
- Refunds: create / retrieve / list / cancel
- SetupIntents, Customers, Events, Webhook Endpoints
- Payouts, Balance, Balance Transactions, Products and Prices
- Billing: Subscriptions (create / retrieve / update / cancel / cancel at
  period end / pause / resume / delete discount / list / search / subscription
  items) and Invoices (create / retrieve / update / delete / finalize / pay /
  void / send / mark uncollectible / list / search / line items)
- Connect: connected accounts (create / retrieve / update / delete / list /
  reject), account onboarding links and Express login links, transfers
  (create / retrieve / update / list), transfer reversals (create / retrieve /
  update / list) and application fees with fee refunds
- Payment Links (create / retrieve / update / list / line items), Payment
  Methods (create / retrieve / update / list / attach / detach) and the
  Billing Portal (sessions + configurations)
- Charges (create / retrieve / update / capture / list / search, charge-level
  refunds), Disputes (retrieve / list / update evidence / close, charge-scoped
  dispute endpoints) and Files (multipart upload / retrieve / list)
- Tax: calculations, tax transactions (create from calculation / reverse),
  tax rates, settings and registrations
- Credit Notes (create / preview / update / void / lines) and Quotes
  (create / finalize / accept / cancel / PDF / line items)
- Radar (early fraud warnings, value lists / items), Mandates and Payment
  Method Configurations
- Terminal: locations, configurations, connection tokens, onboarding links,
  readers and reader actions (process / confirm / refund / display)
- Billing usage: meters, meter events / adjustments, usage alerts, credit
  grants and credit balance summary / transactions
- Issuing: cardholders, cards, authorizations (approve / decline), disputes,
  transactions and network tokens
- Treasury: financial accounts (and features), transactions / entries, outbound
  payments / transfers, inbound transfers, received credits / debits and
  credit / debit reversals
- Reporting report runs and authenticated file downloads (`files.stripe.com`)
- Webhook signature verification (`Stripe-Signature`, HMAC-SHA256 over
  `{timestamp}.{raw_body}`) with timestamp tolerance and secret rotation
- Typed `parse_webhook` returning the decoded `Event`
- `PaymentChannel` implementation:
  - `Native` / `Page` / `H5` create a hosted Checkout Session (`QrCode` /
    `RedirectUrl`)
  - `App` / `Jsapi` create a PaymentIntent and return `SdkParams` with the
    `client_secret` (and `publishable_key` when configured)
  - query by `trade_no` (PaymentIntent id) or `out_trade_no` (metadata search),
    close via cancel, refund / refund query, webhook notify verification
- `BillChannel` implementation: creates a Stripe report run
  (`balance_change_from_activity.itemized.7` for trade / fund flow,
  `payouts.itemized.5` for profit share, custom report type via
  `BillType::Other`) and downloads the resulting file

## Example

```rust,no_run
use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
use rspay_stripe::{StripeClient, StripeConfig};

# async fn demo() -> rspay_core::Result<()> {
let config = StripeConfig::new("sk_test_...")?
  .publishable_key("pk_test_...")
  .webhook_secret("whsec_...");
let client = StripeClient::new(config)?;

let resp = client
  .create_payment(
    &CreatePaymentRequest::new(
      "ORDER_0001",
      Amount::from_cents(800),
      "Demo order",
      PaymentScene::Page,
    )
    .with_return_url("https://example.com/return"),
  )
  .await?;
println!("{resp:?}");
# Ok(())
# }
```

## Billing

```rust,no_run
use rspay_stripe::{StripeClient, StripeConfig};
use serde_json::json;

# async fn demo() -> rspay_core::Result<()> {
let client = StripeClient::new(StripeConfig::new("sk_test_...")?)?;
let subscription = client
  .create_subscription(
    &json!({ "customer": "cus_123", "items": [{ "price": "price_123" }] }),
    None,
  )
  .await?;
let invoice = client.finalize_invoice("in_123", &json!({})).await?;
println!("{} {} {}", subscription.id, subscription.status, invoice.status);
# Ok(())
# }
```

## Webhooks

```rust,no_run
use rspay_core::NotifyRequest;
use rspay_stripe::{StripeClient, StripeConfig};

# fn demo(request: &NotifyRequest) -> rspay_core::Result<()> {
let config = StripeConfig::new("sk_test_...")?.webhook_secret("whsec_...");
let client = StripeClient::new(config)?;
let event = client.parse_webhook(request)?;
println!("{} {}", event.id, event.event_type);
# Ok(())
# }
```

## Bill files

`BillChannel::apply_bill` creates a report run for the requested `bill_date`
(UTC day) and returns a download reference (`stripe-report-run:frr_...`,
`stripe-file:file_...` or the resolved file URL). Pass it to
`download_bill` / `download_file`, which polls pending report runs and fetches
the file contents with the secret key.
