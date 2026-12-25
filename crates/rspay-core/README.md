# rspay-core

[![Crates.io](https://img.shields.io/crates/v/rspay-core.svg)](https://crates.io/crates/rspay-core)
[![docs.rs](https://img.shields.io/docsrs/rspay-core)](https://docs.rs/rspay-core)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

Core building blocks shared by all rspay payment channel crates:

- Unified error types (`Error`, `ChannelError`, `Result`)
- Exact money handling (`Amount`, integer cents, no floating point)
- RSA / AES / X.509 cryptography (`crypto::RsaSigner`, `RsaVerifier`, `aes256_gcm_*`, `Certificate`)
- A small async HTTP client (`HttpClient`, built on `reqwest`, environment-only proxy config)
- Channel-agnostic request / response types (`CreatePaymentRequest`, `PaymentPayload`, `NotifyEvent`, `NotifyAck`, ...)
- The `PaymentChannel`, `SettlementChannel` and `BillChannel` traits implemented by every channel
- Bill helpers: GZIP decompression and SHA1/SHA256/MD5 hash verification

This crate is a dependency of every `rspay-*` channel crate; most applications depend on the
umbrella [`rspay`](https://crates.io/crates/rspay) crate instead, which re-exports everything here.
