# rspay-notify

[![Crates.io](https://img.shields.io/crates/v/rspay-notify.svg)](https://crates.io/crates/rspay-notify)
[![docs.rs](https://img.shields.io/docsrs/rspay-notify)](https://docs.rs/rspay-notify)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

Unified asynchronous payment notification dispatch for rspay.

A `NotifyRouter` maps a channel name (or URL path segment) to any type implementing
`PaymentChannel`, verifies the incoming notification through
`PaymentChannel::verify_notify_async` and produces the channel-specific HTTP
acknowledgement via `PaymentChannel::notify_ack` / `notify_failure_ack`.

## Features

- `NotifyRouter`: register channels by name with an async `NotifyEvent` handler
- Verification, handler error handling and channel acknowledgement in one call
- `handle_any` fallback for providers sharing a single callback URL (honors idempotency and
  retry; a handler failure returns that channel's failure ack instead of falling through)
- desirable catch-all endpoints: `notify_any_router("/notify/any", router)` and
  `notify_any_handler(router)` dispatch via `handle_any`
- Optional idempotency: `with_idempotency(Arc<dyn IdempotencyStore>)` plus the built-in
  `MemoryIdempotencyStore`; duplicate deliveries skip the handler and still receive the
  success acknowledgement, while handler failures release the claim for provider retries
- Optional handler retry: `with_retry(RetryPolicy)` retries transient handler failures with
  exponential backoff + jitter; verification errors and `InvalidParam` / `Config` errors are
  never retried
- `register_typed` / `with_typed_channel`: optional handler receiving the original
  `NotifyRequest` alongside `NotifyEvent`, for channel-specific typed parsing
  (`WechatClient::parse_notify` + `decrypt_notify_*`, `DouyinClient::parse_notify`,
  `AlipayClient::parse_notify`, `CmbpayClient::parse_notify_data`)
- Built-in [desirable](https://crates.io/crates/desirable) integration
  (`desirable_handler::{notify_router, notify_handler}`)

## Supported channels

Any `PaymentChannel` can be registered; the end-to-end tests in
`tests/notify_channels.rs` and `tests/notify_more_channels.rs` exercise these channels through the same router:

| Registered name | Verification | Success acknowledgement |
|-----------------|--------------|------------------------|
| `alipay` | RSA2 form/JSON signature | `text/plain` `success` |
| `wechat` | API v3 signature + AES-256-GCM resource | JSON `{"code":"SUCCESS"}` |
| `wechat_v2` | XML MD5/HMAC signature | XML `<return_code>SUCCESS</return_code>` |
| `douyin` | DouyinPay-RSA signature + AES-256-GCM resource | JSON `{"code":"SUCCESS"}` |
| `cmbpay` | SM2/SM3 signature over JSON body | SM2-signed JSON acknowledgement |
| `lakala` | SHA-256 query signature | `text/plain` `success` |
| `qq` | XML MD5/HMAC signature | XML `<return_code>SUCCESS</return_code>` |
| `allinpay` | RSA-SHA1 form signature | `text/plain` `success` |
| `saobei` | MD5 JSON signature | `text/plain` `success` |
| `jdpay` | 3DES envelope + raw RSA-SHA256 signature | `text/plain` `success` |
| `meituan` | SHA-256 form/JSON signature | JSON `{"status":"SUCCESS"}` |
| `paypal` | `verify-webhook-signature` API call (`PaypalClient::verify_notify_async`) | `text/plain` `OK` |
| `stripe` | `Stripe-Signature` HMAC-SHA256 (`StripeClient::parse_webhook`) | `text/plain` `OK` |

`wechat_v2` is the name used in the tests to distinguish the v2 client from the
v3 client; both `WechatClient::name()` and `WechatV2Client::name()` return
`"wechat"`, so register whichever clients you need under distinct names of
your choice.

PayPal webhook verification is asynchronous (`verify_notify_async` makes a
`verify-webhook-signature` API call), so the router's async dispatch handles it
automatically; `dispatch` returns the signature error when verification fails
and `handle` returns PayPal's failure ack (`FAIL`, HTTP 400).

Stripe webhooks are verified locally with HMAC-SHA256 (`Stripe-Signature`
header, 5-minute timestamp tolerance, multiple `v1` signatures for secret
rotation) using `StripeConfig::webhook_secret`; failures return Stripe's
failure ack (`FAIL`, HTTP 400).

## Example

```rust,no_run
use std::sync::Arc;

use desirable::Router;
use rspay_core::{NotifyEvent, PaymentChannel};
use rspay_notify::NotifyRouter;
use rspay_notify::desirable_handler::{notify_handler, notify_router};

# fn demo(alipay: Arc<dyn PaymentChannel>) -> Router {
let mut notify = NotifyRouter::new();
notify.register("alipay", alipay, |event: NotifyEvent| async move {
  println!("paid: {}", event.out_trade_no);
  Ok(())
});
// Typed handler: also receives the original request for channel-specific parsing
// notify.register_typed("wechat", wechat, |request, event| async move { ... });
// Optional duplicate suppression (in-memory or a shared Redis/database store)
// let notify = notify.with_idempotency(Arc::new(rspay_notify::MemoryIdempotencyStore::new()));
// Optional handler retry with exponential backoff
// let notify = notify.with_retry(rspay_notify::RetryPolicy::new(3));
let notify = Arc::new(notify);

let mut app = Router::new();
// POST /notify/alipay
app.merge(notify_router("/notify", notify.clone()));
// Shared callback URL: POST /notify/any tries every registered channel
// app.merge(rspay_notify::desirable_handler::notify_any_router("/notify/any", notify.clone()));
// or a dedicated route
app.post("/alipay/notify", notify_handler("alipay", notify));
app
# }
```
