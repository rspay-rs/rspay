# rspay-apple

[![Crates.io](https://img.shields.io/crates/v/rspay-apple.svg)](https://crates.io/crates/rspay-apple)
[![docs.rs](https://img.shields.io/docsrs/rspay-apple)](https://docs.rs/rspay-apple)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

Apple App Store Server API & notification channel for rspay.

## Features

- ES256 JWT bearer tokens (PKCS#8 or SEC1 P-256 keys)
- Transaction info / history (v1 & v2), subscription statuses, order lookup,
  refund history, consumption information, notification history
- App Store Server Notification v2 JWS decoding with certificate-chain
  verification against the bundled Apple Root CA - G3: `NotificationV2Request`,
  `NotificationV2Payload::decode_transaction_info` / `decode_renewal_info`,
  `is_purchase_or_renewal` / `is_refund_or_revoke`, and `notification_types` /
  `notification_subtypes` constants
- Legacy `verifyReceipt` endpoint

## Example

```rust,no_run
use rspay_apple::{AppleClient, AppleConfig, AppleEnvironment};

# fn demo() -> rspay_core::Result<()> {
let config = AppleConfig::new(
  "57246542-96fe-1a63-e053-0824d011072a",
  "com.example.app",
  "KEY_ID",
  std::fs::read_to_string("SubscriptionKey.p8").unwrap(),
)?
.environment(AppleEnvironment::Sandbox);
let client = AppleClient::new(config)?;
let token = client.bearer_token()?;
println!("{token}");
# Ok(())
# }
```
