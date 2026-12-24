//! Create a WeChat Pay v3 Native (QR code) order.
//!
//! Run with:
//!
//! ```bash
//! WECHAT_MCH_ID=1900000001 \
//! WECHAT_APP_ID=wx1234567890abcdef \
//! WECHAT_SERIAL_NO=MERCHANT_SERIAL_NO \
//! WECHAT_API_V3_KEY=0123456789ABCDEF0123456789ABCDEF \
//! WECHAT_PRIVATE_KEY_PATH=./apiclient_key.pem \
//! WECHAT_PLATFORM_SERIAL=PLATFORM_SERIAL_NO \
//! WECHAT_PLATFORM_PUBLIC_KEY_PATH=./wechat_platform_public.pem \
//! cargo run --example wechat_native
//! ```

use rspay::wechat::{WechatClient, WechatConfig};
use rspay::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  let mch_id = std::env::var("WECHAT_MCH_ID").expect("WECHAT_MCH_ID is required");
  let app_id = std::env::var("WECHAT_APP_ID").expect("WECHAT_APP_ID is required");
  let serial_no = std::env::var("WECHAT_SERIAL_NO").expect("WECHAT_SERIAL_NO is required");
  let api_v3_key = std::env::var("WECHAT_API_V3_KEY").expect("WECHAT_API_V3_KEY is required");
  let private_key = std::fs::read_to_string(
    std::env::var("WECHAT_PRIVATE_KEY_PATH").unwrap_or_else(|_| "apiclient_key.pem".into()),
  )?;

  let config = WechatConfig::new(mch_id, app_id, serial_no, api_v3_key, private_key)?;

  if let (Ok(serial), Ok(path)) = (
    std::env::var("WECHAT_PLATFORM_SERIAL"),
    std::env::var("WECHAT_PLATFORM_PUBLIC_KEY_PATH"),
  ) {
    let platform_key = std::fs::read_to_string(path)?;
    config.register_platform_key(serial, platform_key)?;
  }

  let client = WechatClient::new(config)?;
  // Platform certificates are downloaded lazily on first request; this call
  // makes the download explicit so failures surface immediately.
  client.init_platform_certificates().await?;

  let request = CreatePaymentRequest::new(
    format!("ORDER_{}", chrono::Utc::now().timestamp_millis()),
    Amount::from_cents(1),
    "rspay 示例订单",
    PaymentScene::Native,
  )
  .with_notify_url("https://merchant.example.com/wechat/notify");

  let response = client.create_payment(&request).await?;
  println!("out_trade_no = {}", response.out_trade_no);
  println!("payload = {}", serde_json::to_string_pretty(&response.payload)?);
  Ok(())
}
