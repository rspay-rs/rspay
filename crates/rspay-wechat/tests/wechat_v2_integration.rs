//! End-to-end tests for the WeChat Pay v2 (XML) client against a local mock server.
//!
//! The mock server verifies the request XML signature (MD5 or HMAC-SHA256),
//! captures the request path and fields, and returns a signed XML response.

use std::collections::BTreeMap;

use md5::Digest as _;
use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_core::{
  Amount, BillChannel, BillRequest, BillType, CreatePaymentRequest, NotifyRequest, PaymentChannel,
  PaymentPayload, PaymentScene, QueryPaymentRequest, QuerySettleRequest, QueryTransferRequest, RefundState,
  SettleRequest, SettleState, SettlementChannel, TradeState, TransferPayee, TransferRequest, TransferState,
};
use rspay_wechat::v2::{
  AuthCodeToOpenIdRequest, CloseOrderRequest, DownloadBillRequest, DownloadFundFlowRequest, MicropayRequest,
  OrderQueryRequest, ProfitSharingFinishRequest, ProfitSharingQueryRequest, ProfitSharingReceiver,
  ProfitSharingReceiverRequest, ProfitSharingRequest, ProfitSharingReturnQueryRequest,
  ProfitSharingReturnRequest, QueryBankRequest, QueryRefundRequest, RedPacketRequest, RefundNotifyRequest,
  RefundOrderRequest, ReverseRequest, SignType, TransferInfoRequest, TransferRequest as WxTransferRequest,
  UnifiedOrderRequest, WechatV2Client, WechatV2Config, canonicalize, parse_xml, sign_params, to_xml,
  verify_params,
};

const APP_ID: &str = "wx1234567890abcdef";
const MCH_ID: &str = "1900000001";
const API_KEY: &str = "0123456789ABCDEF0123456789ABCDEF";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  path: String,
  fields: BTreeMap<String, String>,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  response_body: Arc<Mutex<String>>,
  response_status: u16,
  /// Return the response body raw (for CSV bill responses).
  raw_response: bool,
}

async fn mock_server(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let method = req.method().clone();
  let uri = req.uri().clone();
  let body = req.bytes().await.unwrap();
  assert_eq!(method.as_str(), "POST");
  let text = String::from_utf8_lossy(&body).into_owned();
  let fields = parse_xml(&text).expect("request body must be XML");
  let sign_type = match fields.get("sign_type").map(String::as_str) {
    Some("HMAC-SHA256") => SignType::HmacSha256,
    Some("MD5") | None => SignType::Md5,
    Some(other) => panic!("unexpected sign_type {other}"),
  };
  verify_params(&fields, API_KEY, sign_type).expect("request signature must verify");
  assert_eq!(
    fields.get("nonce_str").map(String::as_str).map(str::len),
    Some(32)
  );
  state.captured.lock().unwrap().push(CapturedRequest {
    path: uri.path().to_string(),
    fields,
  });
  let response_body = state.response_body.lock().unwrap().clone();
  let body = if state.raw_response {
    response_body
  } else {
    // Sign the response when it is an XML document with a return_code.
    let mut map = parse_xml(&response_body).unwrap_or_default();
    if map.contains_key("return_code") && !map.contains_key("sign") {
      map.insert("sign_type".to_string(), sign_type.as_str().to_string());
      let sign = sign_params(&map, sign_type, API_KEY).unwrap();
      map.insert("sign".to_string(), sign);
      to_xml(&map)
    } else {
      response_body
    }
  };
  Response::builder()
    .status(StatusCode::from_u16(state.response_status).unwrap())
    .header_str(
      "content-type",
      if state.raw_response {
        "text/plain"
      } else {
        "text/xml"
      },
    )
    .body(desirable::Body::from(body))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_server);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
}

fn mock_state(response: &str) -> (MockState, Captured, Arc<Mutex<String>>) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let response_body = Arc::new(Mutex::new(response.to_string()));
  let state = MockState {
    captured: captured.clone(),
    response_body: response_body.clone(),
    response_status: 200,
    raw_response: false,
  };
  (state, captured, response_body)
}

fn client_for(base_url: &str) -> WechatV2Client {
  let config = WechatV2Config::new(APP_ID, MCH_ID, API_KEY)
    .unwrap()
    .base_url(base_url)
    .notify_url("https://merchant.example.com/wechat/notify");
  WechatV2Client::new(config).unwrap()
}

#[tokio::test]
async fn unified_order_native_and_signing() {
  let response = r"<xml>
<return_code><![CDATA[SUCCESS]]></return_code>
<return_msg><![CDATA[OK]]></return_msg>
<appid><![CDATA[wx1234567890abcdef]]></appid>
<mch_id><![CDATA[1900000001]]></mch_id>
<nonce_str><![CDATA[abc]]></nonce_str>
<sign><![CDATA[ignored]]></sign>
<result_code><![CDATA[SUCCESS]]></result_code>
<trade_type><![CDATA[NATIVE]]></trade_type>
<prepay_id><![CDATA[wx201410272009395522657a690389285100]]></prepay_id>
<code_url><![CDATA[weixin://wxpay/bizpayurl?pr=abc]]></code_url>
</xml>";
  // The mock re-signs responses; drop the placeholder sign so it is generated.
  let response = response.replace("<sign><![CDATA[ignored]]></sign>", "");
  let (state, captured, _) = mock_state(&response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let resp = client
    .unified_order(&UnifiedOrderRequest {
      out_trade_no: "ORDER_1".into(),
      body: "测试商品".into(),
      total_fee: 1,
      spbill_create_ip: "127.0.0.1".into(),
      notify_url: "https://merchant.example.com/wechat/notify".into(),
      trade_type: "NATIVE".into(),
      product_id: Some("ORDER_1".into()),
      ..UnifiedOrderRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.code_url, "weixin://wxpay/bizpayurl?pr=abc");
  assert_eq!(resp.prepay_id, "wx201410272009395522657a690389285100");
  assert!(resp.common.is_business_success());

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 1);
  let sent = &captured[0];
  assert_eq!(sent.path, "/pay/unifiedorder");
  assert_eq!(sent.fields.get("appid").map(String::as_str), Some(APP_ID));
  assert_eq!(sent.fields.get("mch_id").map(String::as_str), Some(MCH_ID));
  assert_eq!(
    sent.fields.get("out_trade_no").map(String::as_str),
    Some("ORDER_1")
  );
  assert_eq!(sent.fields.get("total_fee").map(String::as_str), Some("1"));
  assert_eq!(sent.fields.get("body").map(String::as_str), Some("测试商品"));
  assert_eq!(sent.fields.get("trade_type").map(String::as_str), Some("NATIVE"));
  assert_eq!(sent.fields.get("product_id").map(String::as_str), Some("ORDER_1"));
  assert_eq!(
    sent.fields.get("spbill_create_ip").map(String::as_str),
    Some("127.0.0.1")
  );
  assert!(sent.fields.contains_key("sign"));
  // MD5 is the default and is omitted from the wire format.
  assert!(!sent.fields.contains_key("sign_type"));
}

#[tokio::test]
async fn unified_order_hmac_sha256_sign_type_included() {
  let response = r"<xml>
<return_code>SUCCESS</return_code><return_msg>OK</return_msg>
<result_code>SUCCESS</result_code><trade_type>NATIVE</trade_type>
<code_url>weixin://wxpay/bizpayurl?pr=hmac</code_url>
</xml>";
  let (state, captured, _) = mock_state(response);
  let base = spawn_mock(state).await;
  let config = WechatV2Config::new(APP_ID, MCH_ID, API_KEY)
    .unwrap()
    .base_url(&base)
    .sign_type(SignType::HmacSha256);
  let client = WechatV2Client::new(config).unwrap();

  let resp = client
    .unified_order(&UnifiedOrderRequest {
      out_trade_no: "ORDER_H".into(),
      body: "HMAC".into(),
      total_fee: 10,
      spbill_create_ip: "127.0.0.1".into(),
      notify_url: "https://merchant.example.com/notify".into(),
      trade_type: "NATIVE".into(),
      ..UnifiedOrderRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.code_url, "weixin://wxpay/bizpayurl?pr=hmac");
  let captured = captured.lock().unwrap();
  assert_eq!(
    captured[0].fields.get("sign_type").map(String::as_str),
    Some("HMAC-SHA256")
  );
}

#[tokio::test]
async fn unified_order_jsapi_and_app_pay_params() {
  let response = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<trade_type>JSAPI</trade_type><prepay_id>wx_prepay_1</prepay_id>
</xml>";
  let (state, captured, _) = mock_state(response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let jsapi = client
    .create_payment(
      &CreatePaymentRequest::new(
        "ORDER_2",
        Amount::from_cents(1),
        "JSAPI",
        PaymentScene::Jsapi {
          openid: "openid_1".into(),
        },
      )
      .with_notify_url("https://merchant.example.com/notify"),
    )
    .await
    .unwrap();
  match jsapi.payload {
    PaymentPayload::SdkParams { params } => {
      assert_eq!(params["appId"], APP_ID);
      assert_eq!(params["package"], "prepay_id=wx_prepay_1");
      assert_eq!(params["signType"], "MD5");
      assert_eq!(params["paySign"].as_str().unwrap().len(), 32);
    }
    other => panic!("unexpected payload: {other:?}"),
  }

  let app = client
    .create_payment(
      &CreatePaymentRequest::new("ORDER_3", Amount::from_cents(1), "App", PaymentScene::App)
        .with_notify_url("https://merchant.example.com/notify"),
    )
    .await
    .unwrap();
  match app.payload {
    PaymentPayload::SdkParams { params } => {
      assert_eq!(params["appid"], APP_ID);
      assert_eq!(params["partnerid"], MCH_ID);
      assert_eq!(params["prepayid"], "wx_prepay_1");
      assert_eq!(params["package"], "Sign=WXPay");
      assert_eq!(params["sign"].as_str().unwrap().len(), 32);
    }
    other => panic!("unexpected payload: {other:?}"),
  }

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 2);
  assert_eq!(
    captured[0].fields.get("trade_type").map(String::as_str),
    Some("JSAPI")
  );
  assert_eq!(
    captured[0].fields.get("openid").map(String::as_str),
    Some("openid_1")
  );
  assert_eq!(
    captured[1].fields.get("trade_type").map(String::as_str),
    Some("APP")
  );
}

#[tokio::test]
async fn unified_order_h5_sets_scene_info() {
  let response = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<trade_type>MWEB</trade_type><prepay_id>wx_prepay_h5</prepay_id>
<mweb_url>https://wx.tenpay.com/cgi-bin/mmpayweb-bin/checkmweb?prepay_id=wx_prepay_h5</mweb_url>
</xml>";
  let (state, captured, _) = mock_state(response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let resp = client
    .unified_order(&UnifiedOrderRequest {
      out_trade_no: "ORDER_H5".into(),
      body: "H5支付".into(),
      total_fee: 1,
      spbill_create_ip: "127.0.0.1".into(),
      notify_url: "https://merchant.example.com/notify".into(),
      trade_type: "MWEB".into(),
      scene_info: Some(serde_json::json!({
        "h5_info": {"type": "Wap", "wap_url": "https://merchant.example.com", "wap_name": "H5支付"}
      })),
      ..UnifiedOrderRequest::default()
    })
    .await
    .unwrap();
  assert!(resp.mweb_url.starts_with("https://wx.tenpay.com/"));
  let captured = captured.lock().unwrap();
  let scene_info: serde_json::Value =
    serde_json::from_str(captured[0].fields.get("scene_info").unwrap()).unwrap();
  assert_eq!(scene_info["h5_info"]["type"], "Wap");
}

#[tokio::test]
async fn micropay_query_close_and_refund() {
  let response = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<trade_type>MICROPAY</trade_type><openid>openid_1</openid>
<total_fee>1</total_fee><cash_fee>1</cash_fee>
<transaction_id>4200000001</transaction_id><out_trade_no>ORDER_4</out_trade_no>
<time_end>20240101120000</time_end>
</xml>";
  let (state, captured, response_body) = mock_state(response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let pay = client
    .micro_pay(&MicropayRequest {
      out_trade_no: "ORDER_4".into(),
      body: "付款码".into(),
      total_fee: 1,
      spbill_create_ip: "127.0.0.1".into(),
      auth_code: "28763443825664394".into(),
      ..MicropayRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(pay.transaction_id, "4200000001");

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<out_trade_no>ORDER_4</out_trade_no><transaction_id>4200000001</transaction_id>
<trade_state>SUCCESS</trade_state><trade_state_desc>支付成功</trade_state_desc>
<total_fee>1</total_fee><openid>openid_1</openid><time_end>20240101120000</time_end>
</xml>"
    .to_string();
  let query = client
    .query_payment(&QueryPaymentRequest::by_out_trade_no("ORDER_4"))
    .await
    .unwrap();
  assert_eq!(query.state, TradeState::Paid);
  assert_eq!(query.trade_no.as_deref(), Some("4200000001"));
  assert_eq!(query.total_amount, Some(Amount::from_cents(1)));
  assert_eq!(query.payer.as_deref(), Some("openid_1"));

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
</xml>"
    .to_string();
  client
    .close_payment(&rspay_core::ClosePaymentRequest {
      out_trade_no: "ORDER_4".into(),
    })
    .await
    .unwrap();

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<out_trade_no>ORDER_4</out_trade_no><out_refund_no>REFUND_4</out_refund_no>
<refund_id>5000000001</refund_id><refund_fee>1</refund_fee>
<total_fee>1</total_fee><transaction_id>4200000001</transaction_id>
</xml>"
    .to_string();
  let refund = client
    .refund_order(&RefundOrderRequest {
      out_trade_no: Some("ORDER_4".into()),
      out_refund_no: "REFUND_4".into(),
      total_fee: 1,
      refund_fee: 1,
      ..RefundOrderRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(refund.out_refund_no, "REFUND_4");
  assert_eq!(refund.refund_id, "5000000001");
  assert_eq!(refund.refund_fee, "1");
  assert!(refund.common.is_business_success());

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 4);
  assert_eq!(captured[0].path, "/pay/micropay");
  assert_eq!(
    captured[0].fields.get("auth_code").map(String::as_str),
    Some("28763443825664394")
  );
  assert_eq!(captured[1].path, "/pay/orderquery");
  assert_eq!(
    captured[1].fields.get("out_trade_no").map(String::as_str),
    Some("ORDER_4")
  );
  assert_eq!(captured[2].path, "/pay/closeorder");
  assert_eq!(captured[3].path, "/secapi/pay/refund");
  assert_eq!(
    captured[3].fields.get("refund_fee").map(String::as_str),
    Some("1")
  );
  assert_eq!(captured[3].fields.get("total_fee").map(String::as_str), Some("1"));
}

#[tokio::test]
async fn refund_query_parses_indexed_fields() {
  let response = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<out_trade_no>ORDER_5</out_trade_no><transaction_id>4200000005</transaction_id>
<total_fee>100</total_fee><refund_count>2</refund_count>
<out_refund_no_0>REFUND_A</out_refund_no_0><refund_id_0>5001</refund_id_0>
<refund_fee_0>60</refund_fee_0><refund_status_0>SUCCESS</refund_status_0>
<out_refund_no_1>REFUND_B</out_refund_no_1><refund_id_1>5002</refund_id_1>
<refund_fee_1>40</refund_fee_1><refund_status_1>PROCESSING</refund_status_1>
</xml>";
  let (state, _captured, _) = mock_state(response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let resp = client
    .refund_query(&QueryRefundRequest {
      out_trade_no: Some("ORDER_5".into()),
      out_refund_no: Some("REFUND_B".into()),
      ..QueryRefundRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.refunds.len(), 2);
  assert_eq!(resp.refunds[0].out_refund_no, "REFUND_A");
  assert_eq!(resp.refunds[0].refund_fee, "60");
  assert_eq!(resp.find_refund("REFUND_B").unwrap().refund_status, "PROCESSING");
  assert_eq!(resp.refund_count, "2");

  let unified = PaymentChannel::query_refund(
    &client,
    &rspay_core::QueryRefundRequest {
      out_trade_no: "ORDER_5".into(),
      out_refund_no: "REFUND_B".into(),
    },
  )
  .await
  .unwrap();
  assert_eq!(unified.out_refund_no, "REFUND_B");
  assert_eq!(unified.refund_id.as_deref(), Some("5002"));
  assert_eq!(unified.refund_amount, Some(Amount::from_cents(40)));
  assert_eq!(unified.state, RefundState::Processing);
}

#[tokio::test]
async fn reverse_and_auth_code_to_openid() {
  let response = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<recall>N</recall>
</xml>";
  let (state, captured, response_body) = mock_state(response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let reverse = client
    .reverse(&ReverseRequest {
      out_trade_no: Some("ORDER_6".into()),
      ..ReverseRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(reverse.recall, "N");

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<openid>openid_from_code</openid>
</xml>"
    .to_string();
  let openid = client
    .auth_code_to_openid(&AuthCodeToOpenIdRequest {
      auth_code: "28763443825664394".into(),
      ..AuthCodeToOpenIdRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(openid.openid, "openid_from_code");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/secapi/pay/reverse");
  assert_eq!(captured[1].path, "/tools/authcodetoopenid");
}

#[tokio::test]
async fn profit_sharing_full_flow_uses_hmac_sha256() {
  let response = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<transaction_id>4200000001</transaction_id>
<out_order_no>SETTLE_001</out_order_no><order_id>3000000001</order_id>
</xml>";
  let (state, captured, response_body) = mock_state(response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let share = client
    .profit_sharing(&ProfitSharingRequest {
      transaction_id: "4200000001".into(),
      out_order_no: "SETTLE_001".into(),
      receivers: vec![ProfitSharingReceiver {
        receiver_type: "MERCHANT_ID".into(),
        account: "190001001".into(),
        amount: Some(100),
        description: Some("分到商户".into()),
        ..ProfitSharingReceiver::default()
      }],
      extra: BTreeMap::new(),
    })
    .await
    .unwrap();
  assert_eq!(share.order_id, "3000000001");

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<transaction_id>4200000001</transaction_id>
<out_order_no>SETTLE_001</out_order_no><order_id>3000000001</order_id>
<status>FINISHED</status><receivers>[]</receivers>
</xml>"
    .to_string();
  let query = client
    .profit_sharing_query(&ProfitSharingQueryRequest {
      transaction_id: "4200000001".into(),
      out_order_no: "SETTLE_001".into(),
      extra: BTreeMap::new(),
    })
    .await
    .unwrap();
  assert_eq!(query.status, "FINISHED");

  *response_body.lock().unwrap() = r#"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<receiver>{"type":"MERCHANT_ID"}</receiver>
</xml>"#
    .to_string();
  client
    .profit_sharing_add_receiver(&ProfitSharingReceiverRequest {
      receiver: ProfitSharingReceiver {
        receiver_type: "MERCHANT_ID".into(),
        account: "190001001".into(),
        name: Some("商户全称".into()),
        relation_type: Some("STORE_OWNER".into()),
        ..ProfitSharingReceiver::default()
      },
    })
    .await
    .unwrap();
  client
    .profit_sharing_remove_receiver(&ProfitSharingReceiverRequest {
      receiver: ProfitSharingReceiver {
        receiver_type: "MERCHANT_ID".into(),
        account: "190001001".into(),
        ..ProfitSharingReceiver::default()
      },
    })
    .await
    .unwrap();

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<transaction_id>4200000001</transaction_id><out_order_no>SETTLE_001</out_order_no>
<order_id>3000000001</order_id>
</xml>"
    .to_string();
  client
    .profit_sharing_finish(&ProfitSharingFinishRequest {
      transaction_id: "4200000001".into(),
      out_order_no: "SETTLE_001".into(),
      description: "完结".into(),
      extra: BTreeMap::new(),
    })
    .await
    .unwrap();

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<order_id>3000000001</order_id><out_order_no>SETTLE_001</out_order_no>
<out_return_no>RETURN_001</out_return_no><return_no>4000000001</return_no>
<return_amount>50</return_amount><result>SUCCESS</result>
</xml>"
    .to_string();
  let returned = client
    .profit_sharing_return(&ProfitSharingReturnRequest {
      order_id: Some("3000000001".into()),
      out_return_no: "RETURN_001".into(),
      return_account_type: "MERCHANT_ID".into(),
      return_account: "190001001".into(),
      return_amount: 50,
      description: "回退".into(),
      ..ProfitSharingReturnRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(returned.return_no, "4000000001");
  let return_query = client
    .profit_sharing_return_query(&ProfitSharingReturnQueryRequest {
      order_id: Some("3000000001".into()),
      out_return_no: "RETURN_001".into(),
      ..ProfitSharingReturnQueryRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(return_query.result, "SUCCESS");

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<transaction_id>4200000001</transaction_id><unsplit_amount>500</unsplit_amount>
</xml>"
    .to_string();
  let amount = client
    .profit_sharing_order_amount_query(&rspay_wechat::v2::ProfitSharingOrderAmountQueryRequest {
      transaction_id: "4200000001".into(),
      extra: BTreeMap::new(),
    })
    .await
    .unwrap();
  assert_eq!(amount.unsplit_amount, "500");

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<sub_mch_id>1900000002</sub_mch_id><max_ratio>3000</max_ratio>
</xml>"
    .to_string();
  let ratio = client
    .profit_sharing_merchant_ratio_query(&rspay_wechat::v2::ProfitSharingMerchantRatioQueryRequest {
      sub_mch_id: Some("1900000002".into()),
      ..rspay_wechat::v2::ProfitSharingMerchantRatioQueryRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(ratio.max_ratio, "3000");

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 9);
  // Every profit-sharing call must use HMAC-SHA256.
  for request in captured.iter() {
    assert_eq!(
      request.fields.get("sign_type").map(String::as_str),
      Some("HMAC-SHA256"),
      "path {} must use HMAC-SHA256",
      request.path
    );
  }
  assert_eq!(captured[0].path, "/secapi/pay/profitsharing");
  let receivers: serde_json::Value =
    serde_json::from_str(captured[0].fields.get("receivers").unwrap()).unwrap();
  assert_eq!(receivers[0]["type"], "MERCHANT_ID");
  assert_eq!(receivers[0]["amount"], 100);
  assert_eq!(captured[1].path, "/pay/profitsharingquery");
  assert_eq!(captured[2].path, "/pay/profitsharingaddreceiver");
  let receiver: serde_json::Value =
    serde_json::from_str(captured[2].fields.get("receiver").unwrap()).unwrap();
  assert_eq!(receiver["relation_type"], "STORE_OWNER");
  assert_eq!(captured[4].path, "/secapi/pay/profitsharingfinish");
  assert_eq!(captured[5].path, "/secapi/pay/profitsharingreturn");
  assert_eq!(captured[6].path, "/pay/profitsharingreturnquery");
  assert_eq!(captured[7].path, "/pay/profitsharingorderamountquery");
  assert_eq!(captured[8].path, "/pay/profitsharingmerchantratioquery");
}

#[tokio::test]
async fn unified_settle_and_query_traits() {
  let response = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<transaction_id>4200000002</transaction_id>
<out_order_no>SETTLE_002</out_order_no><order_id>3000000002</order_id>
</xml>";
  let (state, captured, response_body) = mock_state(response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let settled = SettlementChannel::settle(
    &client,
    &SettleRequest {
      trade_no: "4200000002".into(),
      out_settle_no: "SETTLE_002".into(),
      receivers: vec![rspay_core::SettleReceiver {
        account_type: "MERCHANT_ID".into(),
        account: "190001001".into(),
        amount: Amount::from_cents(100),
        description: Some("分账".into()),
        name: None,
      }],
      description: None,
      payer_account: None,
      unfreeze_unsplit: None,
      extra: None,
    },
  )
  .await
  .unwrap();
  assert_eq!(settled.out_settle_no, "SETTLE_002");
  assert_eq!(settled.settle_id.as_deref(), Some("3000000002"));
  assert_eq!(settled.state, SettleState::Processing);

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<transaction_id>4200000002</transaction_id>
<out_order_no>SETTLE_002</out_order_no><order_id>3000000002</order_id>
<status>FINISHED</status>
</xml>"
    .to_string();
  let queried = SettlementChannel::query_settle(
    &client,
    &QuerySettleRequest {
      out_settle_no: "SETTLE_002".into(),
      trade_no: Some("4200000002".into()),
    },
  )
  .await
  .unwrap();
  assert_eq!(queried.state, SettleState::Finished);

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/secapi/pay/profitsharing");
  assert_eq!(captured[1].path, "/pay/profitsharingquery");
}

#[tokio::test]
async fn transfers_and_unified_transfer_traits() {
  let response = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<mch_appid>wx1234567890abcdef</mch_appid><mchid>1900000001</mchid>
<partner_trade_no>TRANSFER_1</partner_trade_no>
<payment_no>1000000001</payment_no><payment_time>2024-01-01 12:00:00</payment_time>
</xml>";
  let (state, captured, response_body) = mock_state(response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let transfer = client
    .transfer_to_balance(&WxTransferRequest {
      partner_trade_no: "TRANSFER_1".into(),
      openid: "openid_1".into(),
      check_name: "FORCE_CHECK".into(),
      re_user_name: Some("张三".into()),
      amount: 100,
      desc: "提现".into(),
      spbill_create_ip: "127.0.0.1".into(),
      ..WxTransferRequest::default()
    })
    .await
    .unwrap();
  assert!(transfer.is_success());
  assert_eq!(transfer.payment_no, "1000000001");

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<partner_trade_no>TRANSFER_1</partner_trade_no><detail_id>1000000001</detail_id>
<status>SUCCESS</status><payment_amount>100</payment_amount>
<transfer_time>20240101120000</transfer_time>
</xml>"
    .to_string();
  let info = client
    .get_transfer_info(&TransferInfoRequest {
      partner_trade_no: "TRANSFER_1".into(),
      extra: BTreeMap::new(),
    })
    .await
    .unwrap();
  assert_eq!(info.status, "SUCCESS");
  assert_eq!(info.payment_amount, "100");

  let unified = SettlementChannel::transfer(
    &client,
    &TransferRequest {
      out_bill_no: "TRANSFER_2".into(),
      amount: Amount::from_cents(200),
      payee: TransferPayee::OpenId {
        openid: "openid_2".into(),
        name: Some("李四".into()),
      },
      description: "提现".into(),
      notify_url: None,
      extra: None,
    },
  )
  .await
  .unwrap();
  assert_eq!(unified.out_bill_no, "TRANSFER_1");
  assert_eq!(unified.state, TransferState::Success);

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<partner_trade_no>TRANSFER_2</partner_trade_no><detail_id>1000000002</detail_id>
<status>PROCESSING</status><payment_amount>200</payment_amount>
</xml>"
    .to_string();
  let queried = SettlementChannel::query_transfer(
    &client,
    &QueryTransferRequest {
      out_bill_no: "TRANSFER_2".into(),
    },
  )
  .await
  .unwrap();
  assert_eq!(queried.state, TransferState::Processing);
  assert_eq!(queried.amount, Some(Amount::from_cents(200)));

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 4);
  assert_eq!(captured[0].path, "/mmpaymkttransfers/promotion/transfers");
  assert_eq!(
    captured[0].fields.get("mch_appid").map(String::as_str),
    Some(APP_ID)
  );
  assert_eq!(captured[0].fields.get("mchid").map(String::as_str), Some(MCH_ID));
  assert!(!captured[0].fields.contains_key("appid"));
  assert_eq!(
    captured[0].fields.get("re_user_name").map(String::as_str),
    Some("张三")
  );
  assert_eq!(captured[1].path, "/mmpaymkttransfers/gettransferinfo");
  assert_eq!(
    captured[2].fields.get("check_name").map(String::as_str),
    Some("FORCE_CHECK")
  );
}

#[tokio::test]
async fn bank_transfer_and_rsa_public_key() {
  let response = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<mch_id>1900000001</mch_id><partner_trade_no>BANK_1</partner_trade_no>
<amount>100</amount><payment_no>2000000001</payment_no><cmms_amt>0</cmms_amt>
</xml>";
  let (state, captured, response_body) = mock_state(response);
  let base = spawn_mock(state).await;
  let config = WechatV2Config::new(APP_ID, MCH_ID, API_KEY)
    .unwrap()
    .base_url(&base)
    .fraud_base_url(&base);
  let client = WechatV2Client::new(config).unwrap();

  let resp = client
    .pay_bank(&rspay_wechat::v2::PayBankRequest {
      partner_trade_no: "BANK_1".into(),
      enc_bank_no: "ENCRYPTED_CARD".into(),
      enc_true_name: "ENCRYPTED_NAME".into(),
      bank_code: "1002".into(),
      amount: 100,
      ..rspay_wechat::v2::PayBankRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.payment_no, "2000000001");

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<partner_trade_no>BANK_1</partner_trade_no><payment_no>2000000001</payment_no>
<amount>100</amount><status>SUCCESS</status>
</xml>"
    .to_string();
  let query = client
    .query_bank(&QueryBankRequest {
      partner_trade_no: "BANK_1".into(),
      extra: BTreeMap::new(),
    })
    .await
    .unwrap();
  assert_eq!(query.status, "SUCCESS");

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<mch_id>1900000001</mch_id><pub_key>MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8A</pub_key>
</xml>"
    .to_string();
  let key = client.get_rsa_public_key(None).await.unwrap();
  assert_eq!(key.pub_key, "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8A");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/mmpaysptrans/pay_bank");
  assert!(!captured[0].fields.contains_key("appid"));
  assert_eq!(captured[1].path, "/mmpaysptrans/query_bank");
  // getpublickey uses the fraud host base URL (same mock in tests).
  assert_eq!(captured[2].path, "/risk/getpublickey");
  assert_eq!(
    captured[2].fields.get("sign_type").map(String::as_str),
    Some("MD5")
  );
}

#[tokio::test]
async fn red_packets_send_and_query() {
  let response = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<mch_billno>RED_1</mch_billno><mch_id>1900000001</mch_id>
<wxappid>wx1234567890abcdef</wxappid><re_openid>openid_1</re_openid>
<total_amount>100</total_amount><send_listid>3000000001</send_listid>
</xml>";
  let (state, captured, response_body) = mock_state(response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let request = RedPacketRequest {
    mch_billno: "RED_1".into(),
    send_name: "测试商户".into(),
    re_openid: "openid_1".into(),
    total_amount: 100,
    total_num: 1,
    wishing: "恭喜发财".into(),
    client_ip: Some("127.0.0.1".into()),
    act_name: "活动".into(),
    remark: "备注".into(),
    ..RedPacketRequest::default()
  };
  let cash = client.send_cash_red(&request).await.unwrap();
  assert_eq!(cash.send_listid, "3000000001");

  let group_request = RedPacketRequest {
    mch_billno: "RED_GROUP".into(),
    amt_type: Some("ALL_RAND".into()),
    total_num: 3,
    ..request.clone()
  };
  let _ = client.send_group_cash_red(&group_request).await.unwrap();

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<mch_billno>RED_APPLET</mch_billno><total_amount>100</total_amount>
<send_listid>3000000003</send_listid><package>WX_RED_PACKAGE</package>
</xml>"
    .to_string();
  let applet_request = RedPacketRequest {
    mch_billno: "RED_APPLET".into(),
    notify_way: Some("MINI_PROGRAM_JSAPI".into()),
    ..request.clone()
  };
  let applet = client.send_applet_red(&applet_request).await.unwrap();
  assert_eq!(applet.package, "WX_RED_PACKAGE");

  *response_body.lock().unwrap() = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<mch_billno>RED_1</mch_billno><detail_id>3000000001</detail_id>
<status>RECEIVED</status><send_type>API</send_type><hb_type>NORMAL</hb_type>
<total_num>1</total_num><total_amount>100</total_amount>
</xml>"
    .to_string();
  let record = client
    .query_red_record(&rspay_wechat::v2::QueryRedRecordRequest {
      mch_billno: "RED_1".into(),
      ..rspay_wechat::v2::QueryRedRecordRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(record.status, "RECEIVED");

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 4);
  assert_eq!(captured[0].path, "/mmpaymkttransfers/sendredpack");
  assert_eq!(
    captured[0].fields.get("wxappid").map(String::as_str),
    Some(APP_ID)
  );
  assert_eq!(
    captured[0].fields.get("sign_type").map(String::as_str),
    Some("MD5")
  );
  assert_eq!(captured[1].path, "/mmpaymkttransfers/sendgroupredpack");
  assert_eq!(
    captured[1].fields.get("amt_type").map(String::as_str),
    Some("ALL_RAND")
  );
  assert_eq!(captured[2].path, "/mmpaymkttransfers/sendminiprogramhb");
  assert_eq!(captured[3].path, "/mmpaymkttransfers/gethbinfo");
  assert_eq!(
    captured[3].fields.get("bill_type").map(String::as_str),
    Some("MCHT")
  );
}

#[tokio::test]
async fn download_bill_and_fund_flow_raw_and_unified() {
  let csv = "交易时间,公众账号ID,商户号\n2024-01-01 12:00:00,wx1234567890abcdef,1900000001\n";
  let (mut state, captured, response_body) = mock_state(csv);
  state.raw_response = true;
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let bytes = client
    .download_trade_bill(&DownloadBillRequest {
      bill_date: "20240101".into(),
      bill_type: "ALL".into(),
      ..DownloadBillRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(String::from_utf8(bytes).unwrap(), csv);

  let flow_bytes = client
    .download_fund_flow(&DownloadFundFlowRequest {
      bill_date: "20240101".into(),
      account_type: "Basic".into(),
      ..DownloadFundFlowRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(String::from_utf8(flow_bytes).unwrap(), csv);

  // Unified BillChannel returns a data URL and decodes it back.
  *response_body.lock().unwrap() = csv.to_string();
  let bill = client
    .apply_bill(&BillRequest {
      bill_date: "2024-01-01".into(),
      bill_type: BillType::Trade,
      account_type: None,
      extra: None,
    })
    .await
    .unwrap();
  assert!(
    bill
      .download_url
      .starts_with("data:application/octet-stream;base64,")
  );
  let decoded = BillChannel::download_bill(&client, &bill.download_url)
    .await
    .unwrap();
  assert_eq!(String::from_utf8(decoded).unwrap(), csv);

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 3);
  assert_eq!(captured[0].path, "/pay/downloadbill");
  assert_eq!(
    captured[0].fields.get("bill_date").map(String::as_str),
    Some("20240101")
  );
  assert_eq!(
    captured[0].fields.get("bill_type").map(String::as_str),
    Some("ALL")
  );
  assert_eq!(captured[1].path, "/pay/downloadfundflow");
  assert_eq!(
    captured[1].fields.get("sign_type").map(String::as_str),
    Some("HMAC-SHA256")
  );
  assert_eq!(
    captured[1].fields.get("account_type").map(String::as_str),
    Some("Basic")
  );
  assert_eq!(captured[2].path, "/pay/downloadbill");
}

#[tokio::test]
async fn download_bill_xml_error_is_mapped_to_channel_error() {
  let error_xml = r"<xml>
<return_code>FAIL</return_code>
<return_msg>账单不存在</return_msg>
</xml>";
  let (state, _captured, _) = mock_state(error_xml);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let err = client
    .download_trade_bill(&DownloadBillRequest {
      bill_date: "20240101".into(),
      bill_type: "ALL".into(),
      ..DownloadBillRequest::default()
    })
    .await
    .unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "FAIL");
  assert_eq!(channel.message, "账单不存在");
}

#[tokio::test]
async fn business_error_is_mapped_to_channel_error() {
  let error_xml = r"<xml>
<return_code>SUCCESS</return_code>
<result_code>FAIL</result_code>
<err_code>ORDERNOTEXIST</err_code>
<err_code_des>此交易订单号不存在</err_code_des>
</xml>";
  let (state, _captured, _) = mock_state(error_xml);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let err = client
    .order_query(&OrderQueryRequest {
      out_trade_no: Some("ORDER_X".into()),
      ..OrderQueryRequest::default()
    })
    .await
    .unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "ORDERNOTEXIST");
  assert_eq!(channel.message, "此交易订单号不存在");
}

#[tokio::test]
async fn payment_notify_verification() {
  let config = WechatV2Config::new(APP_ID, MCH_ID, API_KEY).unwrap();
  let client = WechatV2Client::new(config).unwrap();

  let mut fields = BTreeMap::new();
  fields.insert("return_code".into(), "SUCCESS".into());
  fields.insert("result_code".into(), "SUCCESS".into());
  fields.insert("appid".into(), APP_ID.into());
  fields.insert("mch_id".into(), MCH_ID.into());
  fields.insert("nonce_str".into(), "nonce123".into());
  fields.insert("openid".into(), "openid_1".into());
  fields.insert("trade_type".into(), "JSAPI".into());
  fields.insert("bank_type".into(), "OTHERS".into());
  fields.insert("total_fee".into(), "1".into());
  fields.insert("cash_fee".into(), "1".into());
  fields.insert("transaction_id".into(), "4200000001".into());
  fields.insert("out_trade_no".into(), "ORDER_7".into());
  fields.insert("time_end".into(), "20240101120000".into());
  let sign = sign_params(&fields, SignType::Md5, API_KEY).unwrap();
  fields.insert("sign".into(), sign);
  let xml = to_xml(&fields);

  let notify = client.parse_notify(xml.as_bytes()).unwrap();
  assert_eq!(notify.out_trade_no, "ORDER_7");
  assert_eq!(notify.total_fee, "1");
  assert_eq!(notify.openid, "openid_1");

  let request = NotifyRequest::new(std::collections::HashMap::default(), xml.clone().into_bytes());
  let event = client.verify_notify(&request).unwrap();
  assert_eq!(event.channel, "wechat");
  assert_eq!(event.out_trade_no, "ORDER_7");
  assert_eq!(event.trade_no.as_deref(), Some("4200000001"));
  assert_eq!(event.state, TradeState::Paid);
  assert_eq!(event.total_amount, Some(Amount::from_cents(1)));

  // Tampering must fail verification.
  let tampered = xml.replace("<total_fee>1</total_fee>", "<total_fee>2</total_fee>");
  assert!(client.parse_notify(tampered.as_bytes()).is_err());
}

#[tokio::test]
async fn refund_notify_decryption() {
  let config = WechatV2Config::new(APP_ID, MCH_ID, API_KEY).unwrap();
  let client = WechatV2Client::new(config).unwrap();

  // Build an encrypted refund notification using the same AES-256-ECB scheme.
  let inner = r"<root>
<out_refund_no><![CDATA[REFUND_8]]></out_refund_no>
<out_trade_no><![CDATA[ORDER_8]]></out_trade_no>
<refund_fee><![CDATA[6]]></refund_fee>
<refund_id><![CDATA[50000404922017112502468056157]]></refund_id>
<refund_status><![CDATA[SUCCESS]]></refund_status>
<settlement_refund_fee><![CDATA[6]]></settlement_refund_fee>
<settlement_total_fee><![CDATA[6]]></settlement_total_fee>
<success_time><![CDATA[2017-11-25 15:36:17]]></success_time>
<total_fee><![CDATA[6]]></total_fee>
<transaction_id><![CDATA[4200000015201711256947025404]]></transaction_id>
</root>";
  let req_info = encrypt_refund_notify_req_info(inner, API_KEY);
  let xml = format!(
    r"<xml>
<return_code><![CDATA[SUCCESS]]></return_code>
<appid><![CDATA[{APP_ID}]]></appid>
<mch_id><![CDATA[{MCH_ID}]]></mch_id>
<nonce_str><![CDATA[nonce123]]></nonce_str>
<req_info><![CDATA[{req_info}]]></req_info>
</xml>"
  );
  let notify = client.parse_refund_notify(xml.as_bytes()).unwrap();
  assert_eq!(notify.out_refund_no, "REFUND_8");
  assert_eq!(notify.out_trade_no, "ORDER_8");
  assert_eq!(notify.refund_status, "SUCCESS");
  assert_eq!(notify.refund_fee, "6");
  assert_eq!(notify.transaction_id, "4200000015201711256947025404");

  let request: RefundNotifyRequest =
    serde_json::from_value(serde_json::to_value(parse_xml(&xml).unwrap()).unwrap()).unwrap();
  assert_ne!(request.req_info, "");

  // Wrong key must fail decryption.
  let wrong_config = WechatV2Config::new(APP_ID, MCH_ID, "WRONG_KEY_0123456789ABCDEF012345").unwrap();
  let wrong_client = WechatV2Client::new(wrong_config).unwrap();
  assert!(wrong_client.parse_refund_notify(xml.as_bytes()).is_err());
}

/// Encrypt a refund notification payload the way WeChat does (AES-256-ECB,
/// key = lowercase hex md5(api_key), PKCS#7 padding).
fn encrypt_refund_notify_req_info(plaintext: &str, api_key: &str) -> String {
  use aes::Aes256;
  use aes::cipher::{Array, BlockCipherEncrypt, KeyInit, consts::U16};
  use base64::Engine as _;
  let key_hex = hex::encode(md5::Md5::digest(api_key.as_bytes()));
  let cipher = Aes256::new_from_slice(key_hex.as_bytes()).unwrap();
  let mut data = plaintext.as_bytes().to_vec();
  let pad = 16 - (data.len() % 16);
  data.extend(std::iter::repeat_n(u8::try_from(pad).unwrap(), pad));
  let (chunks, _) = data.as_chunks_mut::<16>();
  for chunk in chunks {
    let block: &mut Array<u8, U16> = chunk.into();
    cipher.encrypt_block(block);
  }
  base64::engine::general_purpose::STANDARD.encode(&data)
}

#[tokio::test]
async fn notify_response_acknowledgement() {
  assert_eq!(
    WechatV2Client::notify_response(true, "OK"),
    "<xml><return_code>SUCCESS</return_code><return_msg>OK</return_msg></xml>"
  );
  assert_eq!(
    WechatV2Client::notify_response(false, "bad sign"),
    "<xml><return_code>FAIL</return_code><return_msg>bad sign</return_msg></xml>"
  );
}

#[tokio::test]
async fn generic_execute_xml_and_tls() {
  let response = r"<xml>
<return_code>SUCCESS</return_code><result_code>SUCCESS</result_code>
<custom_field>custom_value</custom_field>
</xml>";
  let (state, captured, _) = mock_state(response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let map = client
    .execute_xml(
      "/payitil/report",
      serde_json::json!({ "interface_url": "https://api.mch.weixin.qq.com/pay/unifiedorder" }),
    )
    .await
    .unwrap();
  assert_eq!(map.get("custom_field").map(String::as_str), Some("custom_value"));

  let map = client
    .execute_xml_tls(
      "/secapi/pay/profitsharing",
      serde_json::json!({ "transaction_id": "4200000001", "out_order_no": "O1", "receivers": "[]" }),
    )
    .await
    .unwrap();
  assert_eq!(map.get("return_code").map(String::as_str), Some("SUCCESS"));

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/payitil/report");
  assert_eq!(captured[1].path, "/secapi/pay/profitsharing");
}

#[tokio::test]
async fn sandbox_mode_rewrites_path_and_uses_sandbox_key() {
  // The mock handles both the sign-key fetch and the sandboxed order call.
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let response_body = Arc::new(Mutex::new(String::new()));
  let state = SandboxMock {
    captured: captured.clone(),
    response_body: response_body.clone(),
  };
  let mut app = Router::new().with_state(state);
  app.fallback(sandbox_mock);
  let server = TestServer::spawn(app).await;
  let base = format!("http://{}", server.addr());

  let config = WechatV2Config::new(APP_ID, MCH_ID, API_KEY)
    .unwrap()
    .base_url(&base)
    .sandbox_sign_key_url(format!("{base}/sandboxnew/pay/getsignkey"))
    .sandbox(true);
  let client = WechatV2Client::new(config).unwrap();
  let resp = client
    .unified_order(&UnifiedOrderRequest {
      out_trade_no: "ORDER_SANDBOX".into(),
      body: "沙箱".into(),
      total_fee: 101,
      spbill_create_ip: "127.0.0.1".into(),
      notify_url: "https://merchant.example.com/notify".into(),
      trade_type: "NATIVE".into(),
      ..UnifiedOrderRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.code_url, "weixin://wxpay/bizpayurl?pr=sandbox");

  let captured = captured.lock().unwrap();
  assert_eq!(captured.len(), 2);
  assert_eq!(captured[0].path, "/sandboxnew/pay/getsignkey");
  assert_eq!(captured[1].path, "/sandboxnew/pay/unifiedorder");
  assert_eq!(
    captured[1].fields.get("sign_type").map(String::as_str),
    Some("MD5")
  );
}

const SANDBOX_KEY: &str = "SANDBOX_SIGN_KEY_0123456789ABCDE";

#[derive(Clone)]
struct SandboxMock {
  captured: Captured,
  response_body: Arc<Mutex<String>>,
}

async fn sandbox_mock(mut req: Request) -> Response {
  let state = req.require_state::<SandboxMock>().unwrap();
  let uri = req.uri().clone();
  let body = req.bytes().await.unwrap();
  let text = String::from_utf8_lossy(&body).into_owned();
  let fields = parse_xml(&text).unwrap();
  state.captured.lock().unwrap().push(CapturedRequest {
    path: uri.path().to_string(),
    fields: fields.clone(),
  });
  let response = if uri.path() == "/sandboxnew/pay/getsignkey" {
    // Verify the request was signed with the production key.
    verify_params(&fields, API_KEY, SignType::Md5).unwrap();
    format!(
      "<xml><return_code>SUCCESS</return_code><mch_id>{MCH_ID}</mch_id><sandbox_signkey>{SANDBOX_KEY}</sandbox_signkey></xml>"
    )
  } else {
    // Verify the request was signed with the sandbox key.
    verify_params(&fields, SANDBOX_KEY, SignType::Md5).unwrap();
    let mut map = BTreeMap::new();
    map.insert("return_code".to_string(), "SUCCESS".to_string());
    map.insert("result_code".to_string(), "SUCCESS".to_string());
    map.insert("trade_type".to_string(), "NATIVE".to_string());
    map.insert(
      "code_url".to_string(),
      "weixin://wxpay/bizpayurl?pr=sandbox".to_string(),
    );
    let sign = sign_params(&map, SignType::Md5, SANDBOX_KEY).unwrap();
    map.insert("sign".to_string(), sign);
    to_xml(&map)
  };
  state.response_body.lock().unwrap().clone_from(&response);
  Response::builder()
    .status(StatusCode::OK)
    .header_str("content-type", "text/xml")
    .body(desirable::Body::from(response))
    .unwrap()
}

#[tokio::test]
async fn canonicalize_matches_wire_format() {
  let mut fields = BTreeMap::new();
  fields.insert("b".into(), "2".into());
  fields.insert("a".into(), "1".into());
  fields.insert("empty".into(), String::new());
  fields.insert("sign".into(), "IGNORED".into());
  assert_eq!(
    canonicalize(&fields, API_KEY),
    "a=1&b=2&key=0123456789ABCDEF0123456789ABCDEF"
  );
}

#[tokio::test]
async fn request_model_validation() {
  let client = client_for("http://127.0.0.1:1");
  assert!(
    client
      .unified_order(&UnifiedOrderRequest::default())
      .await
      .is_err()
  );
  assert!(client.order_query(&OrderQueryRequest::default()).await.is_err());
  assert!(client.close_order(&CloseOrderRequest::default()).await.is_err());
  assert!(client.refund_order(&RefundOrderRequest::default()).await.is_err());
  assert!(client.reverse(&ReverseRequest::default()).await.is_err());
  assert!(
    client
      .profit_sharing(&ProfitSharingRequest::default())
      .await
      .is_err()
  );
  assert!(
    client
      .profit_sharing_return(&ProfitSharingReturnRequest::default())
      .await
      .is_err()
  );
  assert!(client.send_cash_red(&RedPacketRequest::default()).await.is_err());
}

#[tokio::test]
async fn report_execution_status() {
  let response = r"<xml>
<return_code><![CDATA[SUCCESS]]></return_code>
<return_msg><![CDATA[OK]]></return_msg>
<result_code><![CDATA[SUCCESS]]></result_code>
</xml>";
  let (state, captured, _response) = mock_state(response);
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let resp = client
    .report(&rspay_wechat::v2::ReportRequest {
      interface_url: "https://api.mch.weixin.qq.com/pay/unifiedorder".into(),
      execute_time: 100,
      return_code: "SUCCESS".into(),
      return_msg: "OK".into(),
      result_code: "SUCCESS".into(),
      user_ip: "127.0.0.1".into(),
      ..rspay_wechat::v2::ReportRequest::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.return_code, "SUCCESS");
  assert_eq!(resp.result_code, "SUCCESS");

  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[0].path, "/payitil/report");
    assert_eq!(
      captured[0].fields.get("interface_url").map(String::as_str),
      Some("https://api.mch.weixin.qq.com/pay/unifiedorder")
    );
    assert_eq!(
      captured[0].fields.get("execute_time").map(String::as_str),
      Some("100")
    );
    assert_eq!(
      captured[0].fields.get("user_ip").map(String::as_str),
      Some("127.0.0.1")
    );
  }

  let invalid = rspay_wechat::v2::ReportRequest::default();
  assert!(client.report(&invalid).await.is_err());
  let invalid = rspay_wechat::v2::ReportRequest {
    interface_url: "https://example.com".into(),
    return_code: "SUCCESS".into(),
    return_msg: "OK".into(),
    result_code: "SUCCESS".into(),
    user_ip: " ".into(),
    ..rspay_wechat::v2::ReportRequest::default()
  };
  assert!(client.report(&invalid).await.is_err());
}
