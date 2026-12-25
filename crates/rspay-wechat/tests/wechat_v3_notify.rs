//! Tests for typed WeChat Pay v3 notification parsing and decryption.

use std::collections::HashMap;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use rspay_core::crypto::{HashAlgorithm, RsaSigner, aes256_gcm_encrypt};
use rspay_core::{Error, NotifyRequest};
use rspay_wechat::notify::{
  DecryptBusifavorResult, DecryptCombineResult, DecryptComplaintResult, DecryptCouponResult,
  DecryptInvoiceResult, DecryptInvoiceTitleResult, DecryptParkingInResult, DecryptParkingPayResult,
  DecryptPartnerPayResult, DecryptPartnerRefundResult, DecryptPayResult, DecryptProfitShareResult,
  DecryptRefundResult, DecryptScorePermissionResult, DecryptScoreResult, DecryptTransferBatchResult,
  DecryptTransferBillsResult, DecryptViolationResult,
};
use rspay_wechat::{WechatClient, WechatConfig};

const MERCHANT_PRIVATE: &str = include_str!("fixtures/merchant_private.pem");
const PLATFORM_PRIVATE: &str = include_str!("fixtures/platform_private.pem");
const PLATFORM_PUBLIC: &str = include_str!("fixtures/platform_public.pem");
const API_V3_KEY: &str = "0123456789ABCDEF0123456789ABCDEF";
const MCH_ID: &str = "1900000001";
const APP_ID: &str = "wx1234567890abcdef";
const SERIAL_NO: &str = "MERCHANT_SERIAL_001";
const PLATFORM_SERIAL: &str = "PLATFORM_SERIAL_001";

fn client() -> WechatClient {
  let config = WechatConfig::new(MCH_ID, APP_ID, SERIAL_NO, API_V3_KEY, MERCHANT_PRIVATE)
    .unwrap()
    .with_platform_key(PLATFORM_SERIAL, PLATFORM_PUBLIC)
    .unwrap();
  WechatClient::new(config).unwrap()
}

fn signed_notify(event_type: &str, plaintext: &str, aad: &str) -> NotifyRequest {
  let nonce = "0123456789ab";
  let ciphertext = aes256_gcm_encrypt(
    API_V3_KEY.as_bytes(),
    nonce.as_bytes(),
    aad.as_bytes(),
    plaintext.as_bytes(),
  )
  .unwrap();
  let body = serde_json::json!({
    "id": "EV-001",
    "create_time": "2024-01-01T12:00:01+08:00",
    "resource_type": "encrypt-resource",
    "event_type": event_type,
    "summary": "notify",
    "resource": {
      "algorithm": "AEAD_AES_256_GCM",
      "original_type": aad,
      "ciphertext": BASE64.encode(&ciphertext),
      "associated_data": aad,
      "nonce": nonce,
    },
  })
  .to_string();
  let timestamp = "1700000000";
  let notify_nonce = "notifynonce";
  let message = format!("{timestamp}\n{notify_nonce}\n{body}\n");
  let signature = RsaSigner::from_pem(PLATFORM_PRIVATE)
    .unwrap()
    .sign(HashAlgorithm::Sha256, message.as_bytes())
    .unwrap();
  let mut headers = HashMap::new();
  headers.insert("Wechatpay-Timestamp".to_string(), timestamp.to_string());
  headers.insert("Wechatpay-Nonce".to_string(), notify_nonce.to_string());
  headers.insert("Wechatpay-Signature".to_string(), signature);
  headers.insert("Wechatpay-Serial".to_string(), PLATFORM_SERIAL.to_string());
  headers.insert(
    "Wechatpay-Signature-Type".to_string(),
    "WECHATPAY2-SHA256-RSA2048".to_string(),
  );
  NotifyRequest::new(headers, body.into_bytes())
}

#[test]
fn decrypt_pay_and_partner_pay() {
  let client = client();

  let plain = r#"{"appid":"wx1234567890abcdef","mchid":"1900000001","out_trade_no":"ORDER_1","transaction_id":"4200000001","trade_type":"NATIVE","trade_state":"SUCCESS","trade_state_desc":"支付成功","bank_type":"OTHERS","attach":"attach-1","success_time":"2024-01-01T12:00:00+08:00","payer":{"openid":"o1"},"amount":{"total":123,"payer_total":100,"currency":"CNY"},"scene_info":{"device_id":"dev-1"},"promotion_detail":[{"amount":23,"activity_id":"A1","coupon_id":"C1","name":"coupon","scope":"GLOBAL","type":"CASH","stock_id":"S1","wechatpay_contribute":10,"merchant_contribute":13,"other_contribute":0,"currency":"CNY","goods_detail":[{"goods_id":"G1","quantity":1,"unit_price":123,"discount_amount":23,"goods_remark":"remark","merchant_goods_id":"MG1"}]}]}"#;
  let request = signed_notify("TRANSACTION.SUCCESS", plain, "transaction");
  let notify = client.parse_notify(&request).unwrap();
  assert_eq!(notify.id, "EV-001");
  assert_eq!(notify.event_type, "TRANSACTION.SUCCESS");
  let pay: DecryptPayResult = client.decrypt_notify_pay(&notify).unwrap();
  assert_eq!(pay.appid, APP_ID);
  assert_eq!(pay.mchid, MCH_ID);
  assert_eq!(pay.out_trade_no, "ORDER_1");
  assert_eq!(pay.transaction_id, "4200000001");
  assert_eq!(pay.trade_state, "SUCCESS");
  assert_eq!(pay.bank_type, "OTHERS");
  assert_eq!(pay.attach, "attach-1");
  assert_eq!(pay.payer.as_ref().unwrap().openid, "o1");
  assert_eq!(pay.amount.as_ref().unwrap().total, 123);
  assert_eq!(pay.amount.as_ref().unwrap().payer_total, Some(100));
  assert_eq!(
    pay.scene_info.as_ref().unwrap().device_id.as_deref(),
    Some("dev-1")
  );
  let promo = &pay.promotion_detail[0];
  assert_eq!(promo.activity_id, "A1");
  assert_eq!(promo.promotion_type.as_deref(), Some("CASH"));
  assert_eq!(promo.wechatpay_contribute, Some(10));
  assert_eq!(promo.goods_detail[0].goods_id, "G1");
  assert_eq!(promo.goods_detail[0].merchant_goods_id.as_deref(), Some("MG1"));

  let partner_plain = r#"{"sp_appid":"wx_sp","sp_mchid":"1900000002","sub_appid":"wx_sub","sub_mchid":"1900000003","out_trade_no":"ORDER_P","transaction_id":"4200000002","trade_type":"JSAPI","trade_state":"SUCCESS","trade_state_desc":"支付成功","bank_type":"OTHERS","attach":"a","success_time":"2024-01-01T12:00:00+08:00","payer":{"sp_openid":"sp_o1","sub_openid":"sub_o1"},"amount":{"total":50,"payer_total":50,"currency":"CNY"},"scene_info":{"device_id":"dev-2"},"promotion_detail":[]}"#;
  let request = signed_notify("TRANSACTION.SUCCESS", partner_plain, "transaction");
  let notify = client.parse_notify(&request).unwrap();
  let pay: DecryptPartnerPayResult = client.decrypt_notify_partner_pay(&notify).unwrap();
  assert_eq!(pay.sp_appid, "wx_sp");
  assert_eq!(pay.sp_mchid, "1900000002");
  assert_eq!(pay.sub_appid, "wx_sub");
  assert_eq!(pay.sub_mchid, "1900000003");
  assert_eq!(pay.out_trade_no, "ORDER_P");
  let payer = pay.payer.as_ref().unwrap();
  assert_eq!(payer.sp_openid.as_deref(), Some("sp_o1"));
  assert_eq!(payer.sub_openid.as_deref(), Some("sub_o1"));
  assert_eq!(pay.amount.as_ref().unwrap().total, 50);
}

#[test]
fn decrypt_refund_and_partner_refund() {
  let client = client();

  let plain = r#"{"mchid":"1900000001","out_trade_no":"ORDER_1","transaction_id":"4200000001","out_refund_no":"REF_1","refund_id":"50300000001","refund_status":"SUCCESS","success_time":"2024-01-02T12:00:00+08:00","user_received_account":"支付用户零钱","amount":{"total":123,"refund":23,"payer_total":100,"payer_refund":20}}"#;
  let request = signed_notify("REFUND.SUCCESS", plain, "refund");
  let notify = client.parse_notify(&request).unwrap();
  let refund: DecryptRefundResult = client.decrypt_notify_refund(&notify).unwrap();
  assert_eq!(refund.out_refund_no, "REF_1");
  assert_eq!(refund.refund_id, "50300000001");
  assert_eq!(refund.refund_status, "SUCCESS");
  assert_eq!(refund.user_received_account, "支付用户零钱");
  let amount = refund.amount.as_ref().unwrap();
  assert_eq!(amount.total, 123);
  assert_eq!(amount.refund, 23);
  assert_eq!(amount.payer_total, 100);
  assert_eq!(amount.payer_refund, 20);

  let partner_plain = r#"{"sp_mchid":"1900000002","sub_mchid":"1900000003","out_trade_no":"ORDER_P","transaction_id":"4200000002","out_refund_no":"REF_P","refund_id":"50300000002","refund_status":"SUCCESS","success_time":"2024-01-02T12:00:00+08:00","user_received_account":"BALANCE","amount":{"total":50,"refund":10,"payer_total":50,"payer_refund":10}}"#;
  let request = signed_notify("REFUND.SUCCESS", partner_plain, "refund");
  let notify = client.parse_notify(&request).unwrap();
  let refund: DecryptPartnerRefundResult = client.decrypt_notify_partner_refund(&notify).unwrap();
  assert_eq!(refund.sp_mchid, "1900000002");
  assert_eq!(refund.sub_mchid, "1900000003");
  assert_eq!(refund.out_refund_no, "REF_P");
  assert_eq!(refund.amount.as_ref().unwrap().refund, 10);
}

#[test]
fn decrypt_combine_and_score() {
  let client = client();

  let combine_plain = r#"{"combine_appid":"wx1234567890abcdef","combine_mchid":"1900000001","combine_out_trade_no":"COMBINE_1","scene_info":{"device_id":"dev-1"},"sub_orders":[{"mchid":"1900000001","trade_type":"NATIVE","trade_state":"SUCCESS","bank_type":"OTHERS","attach":"a","success_time":"2024-01-01T12:00:00+08:00","transaction_id":"4200000003","out_trade_no":"SUB_1","sub_mchid":"1900000003","amount":{"total_amount":100,"currency":"CNY","payer_amount":100,"payer_currency":"CNY","settlement_rate":650000000}}],"combine_payer_info":{"openid":"o1"}}"#;
  let request = signed_notify("TRANSACTION.SUCCESS", combine_plain, "combine");
  let notify = client.parse_notify(&request).unwrap();
  let combine: DecryptCombineResult = client.decrypt_notify_combine(&notify).unwrap();
  assert_eq!(combine.combine_appid, APP_ID);
  assert_eq!(combine.combine_mchid, MCH_ID);
  assert_eq!(combine.combine_out_trade_no, "COMBINE_1");
  assert_eq!(combine.sub_orders.len(), 1);
  let sub = &combine.sub_orders[0];
  assert_eq!(sub.out_trade_no, "SUB_1");
  assert_eq!(sub.trade_state, "SUCCESS");
  assert_eq!(sub.amount.as_ref().unwrap().total_amount, 100);
  assert_eq!(
    combine.combine_payer_info.as_ref().unwrap().openid.as_deref(),
    Some("o1")
  );

  let score_plain = r#"{"appid":"wx1234567890abcdef","mchid":"1900000001","out_order_no":"SCORE_1","service_id":"SVC_1","openid":"o1","state":"DONE","state_description":"MCH_COMPLETE","total_amount":200,"service_introduction":"service","post_payments":[{"name":"item","amount":200,"description":"desc","count":1}],"post_discounts":[{"name":"disc","description":"d","amount":20,"count":1}],"risk_fund":{"name":"DEPOSIT","description":"deposit","amount":50},"time_range":{"start_time":"20240101100000","start_time_remark":"s","end_time":"20240101120000","end_time_remark":"e"},"location":{"start_location":"loc1","end_location":"loc2"},"attach":"attach","notify_url":"https://example.com/notify","order_id":"WX_SCORE_1","need_collection":true,"collection":{"state":"USER_PAID","total_amount":200,"paying_amount":0,"paid_amount":200,"details":[{"seq":1,"amount":200,"paid_type":"NEWTON","paid_time":"20240101120000","transaction_id":"4200000004","promotion_detail":[]}]}}"#;
  let request = signed_notify("PAYSCORE.USER_CONFIRM", score_plain, "score");
  let notify = client.parse_notify(&request).unwrap();
  let score: DecryptScoreResult = client.decrypt_notify_score(&notify).unwrap();
  assert_eq!(score.out_order_no, "SCORE_1");
  assert_eq!(score.service_id, "SVC_1");
  assert_eq!(score.state, "DONE");
  assert_eq!(score.total_amount, 200);
  assert_eq!(score.post_payments[0].name, "item");
  assert_eq!(score.post_discounts[0].amount, 20);
  assert_eq!(score.risk_fund.as_ref().unwrap().amount, 50);
  assert_eq!(score.time_range.as_ref().unwrap().start_time, "20240101100000");
  assert_eq!(
    score.location.as_ref().unwrap().start_location.as_deref(),
    Some("loc1")
  );
  assert_eq!(score.order_id, "WX_SCORE_1");
  assert!(score.need_collection);
  let collection = score.collection.as_ref().unwrap();
  assert_eq!(collection.state, "USER_PAID");
  assert_eq!(collection.details[0].transaction_id, "4200000004");

  let permission_plain = r#"{"appid":"wx1234567890abcdef","mchid":"1900000001","out_order_no":"PERM_1","service_id":"SVC_1","openid":"o1","user_service_status":"OPEN","openorclose_time":"20240101100000","authorization_code":"AUTH_1"}"#;
  let request = signed_notify("PAYSCORE.USER_OPEN_SERVICE", permission_plain, "score_permission");
  let notify = client.parse_notify(&request).unwrap();
  let permission: DecryptScorePermissionResult = client.decrypt_notify_score_permission(&notify).unwrap();
  assert_eq!(permission.out_order_no, "PERM_1");
  assert_eq!(permission.user_service_status, "OPEN");
  assert_eq!(permission.authorization_code, "AUTH_1");
}

#[test]
fn decrypt_profit_share_busifavor_parking_and_coupon() {
  let client = client();

  let profit_plain = r#"{"mchid":"1900000001","sp_mchid":"1900000002","sub_mchid":"1900000003","transaction_id":"4200000001","order_id":"PO_1","out_order_no":"OUT_PO_1","receiver":{"type":"MERCHANT_ID","account":"1900000009","amount":30,"description":"share"},"success_time":"2024-01-01T12:00:00+08:00"}"#;
  let request = signed_notify("PROFITSHARING.SUCCESS", profit_plain, "profit_sharing");
  let notify = client.parse_notify(&request).unwrap();
  let profit: DecryptProfitShareResult = client.decrypt_notify_profit_share(&notify).unwrap();
  assert_eq!(profit.mchid, MCH_ID);
  assert_eq!(profit.sp_mchid, "1900000002");
  assert_eq!(profit.sub_mchid, "1900000003");
  assert_eq!(profit.order_id, "PO_1");
  assert_eq!(profit.out_order_no, "OUT_PO_1");
  let receiver = profit.receiver.as_ref().unwrap();
  assert_eq!(receiver.receiver_type, "MERCHANT_ID");
  assert_eq!(receiver.account, "1900000009");
  assert_eq!(receiver.amount, 30);

  let busifavor_plain = r#"{"event_type":"COUPON.SEND","coupon_code":"CODE_1","stock_id":"STOCK_1","send_time":"2024-01-01T12:00:00+08:00","openid":"o1","unionid":"u1","send_channel":"PAY_GIFT_ACTIVITY","send_merchant":"1900000001","attach_info":{"transaction_id":"4200000001","act_code":"ACT_1","hall_code":"HALL_1","hall_belong_mch_id":1900000001,"card_id":"CARD_1","code":"C_1","activity_id":"A_1"}}"#;
  let request = signed_notify("COUPON.SEND", busifavor_plain, "busifavor");
  let notify = client.parse_notify(&request).unwrap();
  let busifavor: DecryptBusifavorResult = client.decrypt_notify_busifavor(&notify).unwrap();
  assert_eq!(busifavor.event_type, "COUPON.SEND");
  assert_eq!(busifavor.coupon_code, "CODE_1");
  assert_eq!(busifavor.stock_id, "STOCK_1");
  assert_eq!(busifavor.openid, "o1");
  assert_eq!(busifavor.send_channel, "PAY_GIFT_ACTIVITY");
  let attach = busifavor.attach_info.as_ref().unwrap();
  assert_eq!(attach.transaction_id, "4200000001");
  assert_eq!(attach.act_code, "ACT_1");
  assert_eq!(attach.hall_belong_mch_id, 1_900_000_001);

  let parking_in_plain = r#"{"sp_mchid":"1900000001","parking_id":"PARK_1","out_parking_no":"OUT_PARK_1","plate_number":"粤B888888","plate_color":"BLUE","start_time":"2024-01-01T10:00:00+08:00","parking_name":"parking","free_duration":900,"parking_state":"NORMAL","blocked_state_description":"none","state_update_time":"2024-01-01T10:00:00+08:00"}"#;
  let request = signed_notify("VEHICLE.PARKING_ENTRY_STATE_CHANGE", parking_in_plain, "parking");
  let notify = client.parse_notify(&request).unwrap();
  let parking_in: DecryptParkingInResult = client.decrypt_notify_parking_in(&notify).unwrap();
  assert_eq!(parking_in.sp_mchid, MCH_ID);
  assert_eq!(parking_in.parking_id, "PARK_1");
  assert_eq!(parking_in.out_parking_no, "OUT_PARK_1");
  assert_eq!(parking_in.plate_number, "粤B888888");
  assert_eq!(parking_in.free_duration, 900);
  assert_eq!(parking_in.parking_state, "NORMAL");
  assert_eq!(parking_in.blocked_state_description.as_deref(), Some("none"));

  let parking_pay_plain = r#"{"appid":"wx1234567890abcdef","sp_mchid":"1900000001","out_trade_no":"PARK_ORDER_1","transaction_id":"4200000005","description":"停车费","create_time":"2024-01-01T12:00:00+08:00","trade_state":"SUCCESS","trade_state_description":"支付成功","success_time":"2024-01-01T12:01:00+08:00","bank_type":"OTHERS","attach":"a","user_repaid":"N","trade_scene":"PARKING","parking_info":{"parking_id":"PARK_1","plate_number":"粤B888888","plate_color":"BLUE","start_time":"2024-01-01T10:00:00+08:00","end_time":"2024-01-01T12:00:00+08:00","parking_name":"parking","charging_duration":7200,"device_id":"DEV_1"},"payer":{"openid":"o1"},"amount":{"total":500,"payer_total":500,"currency":"CNY"},"promotion_detail":[{"amount":50,"activity_id":"A1","coupon_id":"C1"}]}"#;
  let request = signed_notify("VEHICLE.TRANSACTION.SUCCESS", parking_pay_plain, "parking_pay");
  let notify = client.parse_notify(&request).unwrap();
  let parking_pay: DecryptParkingPayResult = client.decrypt_notify_parking_pay(&notify).unwrap();
  assert_eq!(parking_pay.out_trade_no, "PARK_ORDER_1");
  assert_eq!(parking_pay.trade_state, "SUCCESS");
  assert_eq!(parking_pay.user_repaid, "N");
  assert_eq!(parking_pay.trade_scene, "PARKING");
  let info = parking_pay.parking_info.as_ref().unwrap();
  assert_eq!(info.parking_id, "PARK_1");
  assert_eq!(info.charging_duration, 7200);
  assert_eq!(parking_pay.amount.as_ref().unwrap().total, 500);
  assert_eq!(parking_pay.promotion_detail[0].coupon_id, "C1");

  let coupon_plain = r#"{"stock_creator_mchid":"1900000001","stock_id":"STOCK_1","coupon_id":"COUPON_1","singleitem_discount_off":{"single_price_max":1000},"discount_to":{"cut_to_price":500,"max_price":1000},"coupon_name":"coupon","status":"USED","description":"desc","create_time":"2024-01-01T12:00:00+08:00","coupon_type":"NORMAL","no_cash":false,"available_begin_time":"2024-01-01T00:00:00+08:00","available_end_time":"2024-01-02T00:00:00+08:00","singleitem":true,"normal_coupon_information":{"coupon_amount":100,"transaction_minimum":500},"consume_information":{"consume_time":"2024-01-01T12:30:00+08:00","consume_mchid":"1900000001","transaction_id":"4200000006","goods_detail":[{"goods_id":"G1","quantity":1,"price":600,"discount_amount":100}]}}"#;
  let request = signed_notify("COUPON.USE", coupon_plain, "coupon");
  let notify = client.parse_notify(&request).unwrap();
  let coupon: DecryptCouponResult = client.decrypt_notify_coupon_use(&notify).unwrap();
  assert_eq!(coupon.stock_creator_mchid, MCH_ID);
  assert_eq!(coupon.coupon_id, "COUPON_1");
  assert_eq!(
    coupon.singleitem_discount_off.as_ref().unwrap().single_price_max,
    1000
  );
  assert_eq!(coupon.discount_to.as_ref().unwrap().cut_to_price, 500);
  assert_eq!(coupon.status, "USED");
  assert!(coupon.singleitem);
  assert_eq!(
    coupon
      .normal_coupon_information
      .as_ref()
      .unwrap()
      .transaction_minimum,
    500
  );
  let consume = coupon.consume_information.as_ref().unwrap();
  assert_eq!(consume.transaction_id, "4200000006");
  assert_eq!(consume.goods_detail[0].price, 600);
}

#[test]
fn decrypt_invoice_violation_transfer_and_complaint() {
  let client = client();

  let title_plain =
    r#"{"mchid":"1900000001","fapiao_apply_id":"FAPIAO_APPLY_1","apply_time":"2024-01-01T12:00:00+08:00"}"#;
  let request = signed_notify("FAPIAO.USER_TITLE_FILLED", title_plain, "fapiao");
  let notify = client.parse_notify(&request).unwrap();
  let title: DecryptInvoiceTitleResult = client.decrypt_notify_invoice_title(&notify).unwrap();
  assert_eq!(title.mchid, MCH_ID);
  assert_eq!(title.fapiao_apply_id, "FAPIAO_APPLY_1");

  let invoice_plain = r#"{"mchid":"1900000001","fapiao_apply_id":"FAPIAO_APPLY_1","fapiao_information":[{"fapiao_id":"FAPIAO_1","fapiao_status":"ISSUED","card_status":"INSERTED"}]}"#;
  let request = signed_notify("FAPIAO.ISSUED", invoice_plain, "fapiao");
  let notify = client.parse_notify(&request).unwrap();
  let invoice: DecryptInvoiceResult = client.decrypt_notify_invoice(&notify).unwrap();
  assert_eq!(invoice.fapiao_apply_id, "FAPIAO_APPLY_1");
  assert_eq!(invoice.fapiao_information[0].fapiao_id, "FAPIAO_1");
  assert_eq!(invoice.fapiao_information[0].fapiao_status, "ISSUED");
  assert_eq!(invoice.fapiao_information[0].card_status, "INSERTED");

  let violation_plain = r#"{"sub_mchid":"1900000003","company_name":"company","record_id":"REC_1","punish_plan":"WARNING","punish_time":"2024-01-01T12:00:00+08:00","punish_description":"desc","risk_type":"RISK","risk_description":"risk desc"}"#;
  let request = signed_notify("VIOLATION", violation_plain, "violation");
  let notify = client.parse_notify(&request).unwrap();
  let violation: DecryptViolationResult = client.decrypt_notify_violation(&notify).unwrap();
  assert_eq!(violation.sub_mchid, "1900000003");
  assert_eq!(violation.record_id, "REC_1");
  assert_eq!(violation.punish_plan, "WARNING");
  assert_eq!(violation.risk_type, "RISK");

  let batch_plain = r#"{"mchid":"1900000001","out_batch_no":"BATCH_1","batch_id":"WX_BATCH_1","batch_status":"FINISHED","total_num":2,"total_amount":200,"success_amount":150,"success_num":1,"fail_amount":50,"fail_num":1,"update_time":"2024-01-01T12:00:00+08:00","close_reason":"none"}"#;
  let request = signed_notify("MCHTRANSFER.BATCH.FINISHED", batch_plain, "transfer_batch");
  let notify = client.parse_notify(&request).unwrap();
  let batch: DecryptTransferBatchResult = client.decrypt_notify_transfer_batch(&notify).unwrap();
  assert_eq!(batch.mchid.as_deref(), Some(MCH_ID));
  assert_eq!(batch.out_batch_no, "BATCH_1");
  assert_eq!(batch.batch_id, "WX_BATCH_1");
  assert_eq!(batch.batch_status, "FINISHED");
  assert_eq!(batch.total_num, 2);
  assert_eq!(batch.success_amount, 150);
  assert_eq!(batch.fail_num, 1);
  assert_eq!(batch.close_reason.as_deref(), Some("none"));

  let bills_plain = r#"{"out_bill_no":"BILL_1","transfer_bill_no":"WX_BILL_1","state":"SUCCESS","mch_id":"1900000001","transfer_amount":100,"openid":"o1","fail_reason":"","create_time":"2024-01-01T12:00:00+08:00","update_time":"2024-01-01T12:00:05+08:00"}"#;
  let request = signed_notify("MCHTRANSFER.BILL.FINISHED", bills_plain, "transfer_bills");
  let notify = client.parse_notify(&request).unwrap();
  let bills: DecryptTransferBillsResult = client.decrypt_notify_transfer_bills(&notify).unwrap();
  assert_eq!(bills.out_bill_no, "BILL_1");
  assert_eq!(bills.transfer_bill_no, "WX_BILL_1");
  assert_eq!(bills.state, "SUCCESS");
  assert_eq!(bills.mch_id, MCH_ID);
  assert_eq!(bills.transfer_amount, 100);
  assert_eq!(bills.openid, "o1");

  let complaint_plain = r#"{"complaint_id":"COMPLAINT_1","action_type":"CREATE_COMPLAINT"}"#;
  let request = signed_notify("COMPLAINT.CREATE", complaint_plain, "complaint");
  let notify = client.parse_notify(&request).unwrap();
  let complaint: DecryptComplaintResult = client.decrypt_notify_complaint(&notify).unwrap();
  assert_eq!(complaint.complaint_id, "COMPLAINT_1");
  assert_eq!(complaint.action_type, "CREATE_COMPLAINT");
}

#[test]
fn decrypt_to_generic_and_rejects_tampered_or_wrong_key() {
  let client = client();
  let plain = r#"{"appid":"wx1234567890abcdef","mchid":"1900000001","out_trade_no":"ORDER_1","transaction_id":"4200000001","trade_state":"SUCCESS","trade_state_desc":"支付成功","success_time":"2024-01-01T12:00:00+08:00"}"#;
  let request = signed_notify("TRANSACTION.SUCCESS", plain, "transaction");

  // Generic decrypt_to into serde_json::Value.
  let notify = client.parse_notify(&request).unwrap();
  let value: serde_json::Value = notify.decrypt_to(API_V3_KEY.as_bytes()).unwrap();
  assert_eq!(value["out_trade_no"], "ORDER_1");

  // Wrong APIv3 key fails decryption.
  assert!(matches!(
    notify.decrypt_to::<serde_json::Value>(b"WRONG_KEY_WRONG_KEY_WRONG_KEY_32"),
    Err(Error::Crypto(_))
  ));

  // Tampered body fails signature verification in parse_notify.
  let mut tampered_body = String::from_utf8(request.body.clone()).unwrap();
  tampered_body = tampered_body.replace("TRANSACTION.SUCCESS", "TRANSACTION.FAIL");
  let tampered = NotifyRequest::new(request.headers.clone(), tampered_body.into_bytes());
  assert!(matches!(client.parse_notify(&tampered), Err(Error::Signature(_))));
}
