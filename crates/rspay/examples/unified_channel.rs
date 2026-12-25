//! Use multiple payment channels behind the unified `PaymentChannel` trait and
//! the optional `BillChannel` / `SettlementChannel` capabilities.
//!
//! ```bash
//! cargo run --example unified_channel
//! ```

use std::sync::Arc;

use rspay::alipay::{AlipayClient, AlipayConfig};
use rspay::wechat::{WechatClient, WechatConfig};
use rspay::{Amount, BillChannel, BillRequest, BillType, CreatePaymentRequest, PaymentChannel, PaymentScene};

async fn pay_with(channel: Arc<dyn PaymentChannel>, request: &CreatePaymentRequest) {
  match channel.create_payment(request).await {
    Ok(resp) => println!("[{}] payload = {:?}", channel.name(), resp.payload),
    Err(err) => println!("[{}] failed: {err}", channel.name()),
  }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  // Real credentials are required to run against production gateways. The
  // example reads them from the environment so it can be tried without
  // recompiling.
  let request = CreatePaymentRequest::new(
    "ORDER_DEMO_001",
    Amount::from_yuan_str("0.01")?,
    "Unified channel demo",
    PaymentScene::Native,
  )
  .with_notify_url("https://merchant.example.com/notify");

  if let (Ok(app_id), Ok(private_key), Ok(public_key)) = (
    std::env::var("ALIPAY_APP_ID"),
    std::env::var("ALIPAY_PRIVATE_KEY_PATH"),
    std::env::var("ALIPAY_PUBLIC_KEY_PATH"),
  ) {
    let config = AlipayConfig::new(
      app_id,
      std::fs::read_to_string(private_key)?,
      std::fs::read_to_string(public_key)?,
    )?;
    let channel: Arc<dyn PaymentChannel> = Arc::new(AlipayClient::new(config)?);
    pay_with(channel, &request).await;
  } else {
    println!("[alipay] skipped: ALIPAY_* environment variables not set");
  }

  if let (Ok(mch_id), Ok(app_id), Ok(serial_no), Ok(api_v3_key), Ok(private_key)) = (
    std::env::var("WECHAT_MCH_ID"),
    std::env::var("WECHAT_APP_ID"),
    std::env::var("WECHAT_SERIAL_NO"),
    std::env::var("WECHAT_API_V3_KEY"),
    std::env::var("WECHAT_PRIVATE_KEY_PATH"),
  ) {
    let config = WechatConfig::new(
      mch_id,
      app_id,
      serial_no,
      api_v3_key,
      std::fs::read_to_string(private_key)?,
    )?;
    let channel: Arc<dyn PaymentChannel> = Arc::new(WechatClient::new(config)?);
    pay_with(channel, &request).await;
  } else {
    println!("[wechat] skipped: WECHAT_* environment variables not set");
  }

  // `BillChannel` works the same way across channels: Alipay, WeChat v3,
  // WeChat v2, Douyin, CMB, Lakala and QQ all implement it.
  if let (Ok(app_id), Ok(private_key), Ok(public_key)) = (
    std::env::var("ALIPAY_APP_ID"),
    std::env::var("ALIPAY_PRIVATE_KEY_PATH"),
    std::env::var("ALIPAY_PUBLIC_KEY_PATH"),
  ) {
    let config = AlipayConfig::new(
      app_id,
      std::fs::read_to_string(private_key)?,
      std::fs::read_to_string(public_key)?,
    )?;
    let channel: Arc<dyn BillChannel> = Arc::new(AlipayClient::new(config)?);
    bill_with(channel, "2024-01-01").await;
  }

  Ok(())
}

async fn bill_with(channel: Arc<dyn BillChannel>, bill_date: &str) {
  let request = BillRequest {
    bill_date: bill_date.into(),
    bill_type: BillType::Trade,
    account_type: None,
    extra: None,
  };
  match channel.apply_bill(&request).await {
    Ok(resp) => match channel.download_bill(&resp.download_url).await {
      Ok(raw) => println!("[{}] bill bytes = {}", channel.name(), raw.len()),
      Err(err) => println!("[{}] bill download failed: {err}", channel.name()),
    },
    Err(err) => println!("[{}] bill apply failed: {err}", channel.name()),
  }
}
