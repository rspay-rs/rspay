//! Run one HTTP endpoint that receives and verifies notifications from several
//! channels through [`rspay::notify::NotifyRouter`].
//!
//! WeChat v3, Douyin, Alipay and CMB handlers use `register_typed` to decrypt
//! or parse the channel-specific payload in addition to the unified
//! [`rspay::NotifyEvent`]; Lakala and QQ use the plain `register` handler.
//!
//! Credentials are read from the environment; channels without credentials are
//! skipped, so the example also starts with a partial configuration:
//!
//! ```bash
//! cargo run --example notify_server
//! # POST /notify/alipay, /notify/wechat, /notify/douyin, /notify/cmbpay,
//! #      /notify/lakala, /notify/qq
//! # or one shared callback URL for every channel:
//! # POST /notify/any
//! ```

use std::sync::Arc;

use desirable::Router;
use rspay::notify::NotifyRouter;
use rspay::notify::desirable_handler::{notify_any_router, notify_router};
use rspay::{NotifyEvent, NotifyRequest, PaymentChannel};

fn register(notify: &mut NotifyRouter, name: &'static str, channel: Option<Arc<dyn PaymentChannel>>) {
  if let Some(channel) = channel {
    notify.register(name, channel, move |event: NotifyEvent| async move {
      println!(
        "[{}] notify out_trade_no={} state={:?} amount={:?}",
        name, event.out_trade_no, event.state, event.total_amount
      );
      Ok(())
    });
  } else {
    println!("[{name}] skipped: credentials not set");
  }
}

fn register_typed<T, F>(notify: &mut NotifyRouter, name: &'static str, channel: Option<T>, handler: F)
where
  T: PaymentChannel + Clone + 'static,
  F: Fn(&T, NotifyRequest, NotifyEvent) -> rspay::Result<()> + Send + Sync + 'static,
{
  if let Some(channel) = channel {
    let client = channel.clone();
    notify.register_typed(name, Arc::new(channel), move |request, event| {
      let client = client.clone();
      let result = handler(&client, request, event);
      async move { result }
    });
  } else {
    println!("[{name}] skipped: credentials not set");
  }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let mut notify = NotifyRouter::new();

  let alipay = match (
    std::env::var("ALIPAY_APP_ID"),
    std::env::var("ALIPAY_PRIVATE_KEY_PATH"),
    std::env::var("ALIPAY_PUBLIC_KEY_PATH"),
  ) {
    (Ok(app_id), Ok(private_key), Ok(public_key)) => Some(rspay::alipay::AlipayClient::new(
      rspay::alipay::AlipayConfig::new(
        app_id,
        std::fs::read_to_string(private_key)?,
        std::fs::read_to_string(public_key)?,
      )?,
    )?),
    _ => None,
  };
  register_typed(&mut notify, "alipay", alipay, |client, request, event| {
    let notify = client.parse_notify(&request.body)?;
    println!(
      "[alipay] typed notify out_trade_no={} status={} notify_id={} (event={})",
      notify.out_trade_no, notify.trade_status, notify.notify_id, event.out_trade_no
    );
    Ok(())
  });

  let wechat = match (
    std::env::var("WECHAT_MCH_ID"),
    std::env::var("WECHAT_APP_ID"),
    std::env::var("WECHAT_SERIAL_NO"),
    std::env::var("WECHAT_API_V3_KEY"),
    std::env::var("WECHAT_PRIVATE_KEY_PATH"),
    std::env::var("WECHAT_PLATFORM_PUBLIC_KEY_PATH"),
    std::env::var("WECHAT_PLATFORM_SERIAL"),
  ) {
    (
      Ok(mch_id),
      Ok(app_id),
      Ok(serial_no),
      Ok(api_v3_key),
      Ok(private_key),
      Ok(platform_public_key),
      Ok(platform_serial),
    ) => Some(rspay::wechat::WechatClient::new(
      rspay::wechat::WechatConfig::new(
        mch_id,
        app_id,
        serial_no,
        api_v3_key,
        std::fs::read_to_string(private_key)?,
      )?
      .with_platform_key(platform_serial, std::fs::read_to_string(platform_public_key)?)?,
    )?),
    _ => None,
  };
  register_typed(&mut notify, "wechat", wechat, |client, request, event| {
    let notify = client.parse_notify(&request)?;
    let pay = client.decrypt_notify_pay(&notify)?;
    println!(
      "[wechat] typed pay out_trade_no={} transaction_id={} total={} (event={})",
      pay.out_trade_no,
      pay.transaction_id,
      pay.amount.map_or(0, |a| a.total),
      event.out_trade_no
    );
    Ok(())
  });

  let douyin = match (
    std::env::var("DOUYIN_MCH_ID"),
    std::env::var("DOUYIN_APP_ID"),
    std::env::var("DOUYIN_SERIAL_NO"),
    std::env::var("DOUYIN_API_KEY"),
    std::env::var("DOUYIN_PRIVATE_KEY_PATH"),
    std::env::var("DOUYIN_PLATFORM_PUBLIC_KEY_PATH"),
    std::env::var("DOUYIN_PLATFORM_SERIAL"),
  ) {
    (
      Ok(mch_id),
      Ok(app_id),
      Ok(serial_no),
      Ok(api_key),
      Ok(private_key),
      Ok(platform_public_key),
      Ok(platform_serial),
    ) => Some(rspay::douyin::DouyinClient::new(
      rspay::douyin::DouyinConfig::new(mch_id, serial_no, api_key, std::fs::read_to_string(private_key)?)?
        .app_id(app_id)
        .with_platform_key(platform_serial, std::fs::read_to_string(platform_public_key)?)?,
    )?),
    _ => None,
  };
  register_typed(&mut notify, "douyin", douyin, |client, request, event| {
    let notify = client.parse_notify(&request)?;
    let pay = client.decrypt_notify_pay(&notify)?;
    println!(
      "[douyin] typed pay out_trade_no={} transaction_id={} total={} (event={})",
      pay.out_trade_no,
      pay.transaction_id,
      pay.amount.map_or(0, |a| a.total),
      event.out_trade_no
    );
    Ok(())
  });

  let cmbpay = match (
    std::env::var("CMB_APP_ID"),
    std::env::var("CMB_APP_SECRET"),
    std::env::var("CMB_MER_ID"),
    std::env::var("CMB_PRIVATE_KEY_HEX_PATH"),
    std::env::var("CMB_PLATFORM_PUBLIC_KEY_B64_PATH"),
  ) {
    (Ok(app_id), Ok(app_secret), Ok(mer_id), Ok(private_key), Ok(public_key)) => Some(
      rspay::cmbpay::CmbpayClient::new(rspay::cmbpay::CmbpayConfig::new(
        app_id,
        app_secret,
        mer_id,
        std::fs::read_to_string(private_key)?,
        std::fs::read_to_string(public_key)?,
      )?)?,
    ),
    _ => None,
  };
  register_typed(&mut notify, "cmbpay", cmbpay, |client, request, event| {
    let data = client.parse_notify_data(&request.body)?;
    println!(
      "[cmbpay] typed notify order_id={} cmb_order_id={} trade_state={} (event={})",
      data.order_id, data.cmb_order_id, data.trade_state, event.out_trade_no
    );
    Ok(())
  });

  let lakala = match (
    std::env::var("LAKALA_PARTNER_CODE"),
    std::env::var("LAKALA_CREDENTIAL_CODE"),
  ) {
    (Ok(partner_code), Ok(credential_code)) => Some(Arc::new(rspay::lakala::LakalaClient::new(
      rspay::lakala::LakalaConfig::new(partner_code, credential_code)?,
    )?) as Arc<dyn PaymentChannel>),
    _ => None,
  };
  register(&mut notify, "lakala", lakala);

  let qq = match (std::env::var("QQ_MCH_ID"), std::env::var("QQ_API_KEY")) {
    (Ok(mch_id), Ok(api_key)) => Some(Arc::new(rspay::qq::QqClient::new(rspay::qq::QqConfig::new(
      mch_id, api_key,
    )?)?) as Arc<dyn PaymentChannel>),
    _ => None,
  };
  register(&mut notify, "qq", qq);

  // Skip duplicate deliveries with the built-in in-memory store and retry
  // transient handler failures with exponential backoff.
  let notify = Arc::new(
    notify
      .with_idempotency(Arc::new(rspay::notify::MemoryIdempotencyStore::new()))
      .with_retry(rspay::notify::RetryPolicy::new(3)),
  );
  let mut app = Router::new();
  // POST /notify/alipay, /notify/wechat, ... (channel chosen by path)
  app.merge(notify_router("/notify", Arc::clone(&notify)));
  // POST /notify/any (shared callback URL; every channel is tried in turn)
  app.merge(notify_any_router("/notify/any", notify));

  println!("listening on http://127.0.0.1:8080/notify/:channel or /notify/any");
  let runtime = tokio::runtime::Runtime::new()?;
  runtime.block_on(desirable::new("127.0.0.1:8080").run(app))?;
  Ok(())
}
