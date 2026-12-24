//! Create an Alipay Native (QR code) order.
//!
//! Run with:
//!
//! ```bash
//! ALIPAY_APP_ID=2021000000000000 \
//! ALIPAY_PRIVATE_KEY_PATH=./app_private_key.pem \
//! ALIPAY_PUBLIC_KEY_PATH=./alipay_public_key.pem \
//! cargo run --example alipay_native
//! ```

use rspay::alipay::{AlipayClient, AlipayConfig};
use rspay::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  let app_id = std::env::var("ALIPAY_APP_ID").expect("ALIPAY_APP_ID is required");
  let private_key = std::fs::read_to_string(
    std::env::var("ALIPAY_PRIVATE_KEY_PATH").unwrap_or_else(|_| "app_private_key.pem".into()),
  )?;
  let public_key = std::fs::read_to_string(
    std::env::var("ALIPAY_PUBLIC_KEY_PATH").unwrap_or_else(|_| "alipay_public_key.pem".into()),
  )?;

  let config = AlipayConfig::new(app_id, private_key, public_key)?;
  let client = AlipayClient::new(config)?;

  let request = CreatePaymentRequest::new(
    format!("ORDER_{}", chrono::Utc::now().timestamp_millis()),
    Amount::from_yuan_str("0.01")?,
    "rspay 示例订单",
    PaymentScene::Native,
  )
  .with_notify_url("https://merchant.example.com/alipay/notify");

  let response = client.create_payment(&request).await?;
  println!("out_trade_no = {}", response.out_trade_no);
  println!("payload = {}", serde_json::to_string_pretty(&response.payload)?);
  Ok(())
}
