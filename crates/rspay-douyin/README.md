# rspay-douyin

[![Crates.io](https://img.shields.io/crates/v/rspay-douyin.svg)](https://crates.io/crates/rspay-douyin)
[![docs.rs](https://img.shields.io/docsrs/rspay-douyin)](https://docs.rs/rspay-douyin)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

Douyin Pay (抖音支付) channel for rspay.

## Features

- `DouyinPay-RSA` request signing (5-line signed message)
- App / JSAPI / Native / H5 下单，订单查询、关单、退款、退款查询
- 响应与回调验签（`Douyinpay-Timestamp` 时间窗校验 + 平台证书）
- 回调解密（AES-256-GCM，支持任意长度 nonce）
- 强类型回调解析：`parse_notify` + `decrypt_notify_pay` / `decrypt_notify_refund` /
  `decrypt_notify_profit_result` / `decrypt_notify_profit_dynamic` / `decrypt_notify_transfer`
  （对应 gopay 的 `Decrypt*CipherText`）
- 敏感字段 RSA PKCS#1 v1.5 加解密（`encrypt_sensitive` / `decrypt_sensitive` 与独立
  `encrypt_text` / `decrypt_text`）
- 账单申请与下载（交易 / 资金 / 分账账单）
- 分账（申请 / 查询 / 回退 / 完结 / 剩余待分 / 接收方管理）
- 商家转账（转账 / 商户单号查询 / 抖音单号查询）
- 客户端调起支付签名参数（`pay_sign_of_app` / `pay_sign_of_jsapi`）

## Example

```rust,no_run
use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
use rspay_douyin::{DouyinClient, DouyinConfig};

# async fn demo() -> rspay_core::Result<()> {
let config = DouyinConfig::new(
  "1900000001",
  "MERCHANT_CERT_SERIAL",
  "0123456789ABCDEF0123456789ABCDEF",
  std::fs::read_to_string("apiclient_key.pem").unwrap(),
)?
.app_id("dy1234567890abcdef")
.with_platform_key(
  "PLATFORM_SERIAL",
  std::fs::read_to_string("douyin_platform_cert.pem").unwrap(),
)?;
let client = DouyinClient::new(config)?;

let resp = client
  .create_payment(
    &CreatePaymentRequest::new(
      "ORDER_0001",
      Amount::from_cents(1),
      "Demo order",
      PaymentScene::Native,
    )
    .with_notify_url("https://example.com/douyin/notify"),
  )
  .await?;
println!("{resp:?}");
# Ok(())
# }
```
