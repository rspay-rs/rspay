//! Integration tests for extended CMBpay APIs: encrypted envelopes, additional
//! business endpoints and the bill record (对账文件) protocol.

use std::sync::{Arc, Mutex};

use desirable::http::StatusCode;
use desirable::test::TestServer;
use desirable::{Request, Response, Router};
use rspay_cmbpay::crypto::{
  build_sign_string, load_private_key_hex, load_public_key_base64, sign_base64, sm2_decrypt_der_base64,
  sm4_decrypt_base64, verify_base64, verify_hex,
};
use rspay_cmbpay::{
  BillRecordReq, CancelReq, CloudPayReq, CmbpayClient, CmbpayConfig, EcnySubwalletPayReq,
  EcnyUnifiedOrderReq, EcnyUnifiedPaymentReq, Encryptor, MiniAppOrderReq, OpenIdQryReq, OrderQrCodeApplyReq,
  PapQueryReq, PayReq, QrCodeApplyReq, ServPayReq, StatementUrlReq, ZfbAppReq, ZfbNativeReq, ZfbWapReq,
};
use rspay_core::{BillChannel, BillRequest, BillType, Error};

const MERCHANT_PRIVATE_HEX: &str = include_str!("fixtures/sm2_private.hex");
const MERCHANT_PUBLIC_B64: &str = include_str!("fixtures/sm2_public.b64");
const CMB_PRIVATE_HEX: &str = include_str!("fixtures/cmb_private.hex");
const CMB_PUBLIC_B64: &str = include_str!("fixtures/cmb_public.b64");

const APP_ID: &str = "cmb_app";
const APP_SECRET: &str = "cmb_secret";
const MER_ID: &str = "MER_001";

#[derive(Clone)]
struct MockState {
  captured: Arc<Mutex<Vec<CapturedRequest>>>,
  response_body: Arc<Mutex<String>>,
  bill_response: Arc<Mutex<serde_json::Value>>,
  cmb_signer: sm2::dsa::SigningKey,
}

#[derive(Debug, Clone)]
struct CapturedRequest {
  path: String,
  appid: String,
  body: String,
}

async fn mock_api(mut req: Request) -> Response {
  let state = req.require_state::<MockState>().unwrap();
  let uri = req.uri().clone();
  let method = req.method().clone();
  let headers = req.hyper().headers().clone();
  let body = req.bytes().await.unwrap();
  let text = String::from_utf8_lossy(&body).into_owned();
  let path = uri.path().to_string();

  if method == desirable::http::Method::GET {
    return Response::builder()
      .status(StatusCode::OK)
      .header_str("content-type", "text/csv")
      .body(desirable::Body::from(
        "merchantNo,billDate,amount\nMER_001,2026-07-10,100\n",
      ))
      .unwrap();
  }

  let header = |name: &str| {
    headers
      .get(name)
      .and_then(|v| v.to_str().ok())
      .unwrap_or_default()
      .to_string()
  };
  if path.ends_with("/adapter") {
    let wrapper: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert!(wrapper["requestBody"]["merchantNo"].is_string());
    let timestamp = header("timestamp");
    let appid = header("appid");
    let sign_value = header("sign");
    let apisign = header("apisign");
    let merchant_verifier = load_public_key_base64(MERCHANT_PUBLIC_B64).unwrap();
    verify_base64(&merchant_verifier, &text, &sign_value).unwrap();
    let apisign_input = format!("appid={appid}&secret={APP_SECRET}&sign={sign_value}&timestamp={timestamp}");
    verify_hex(&merchant_verifier, &apisign_input, &apisign).unwrap();
    assert_eq!(header("verify"), "SM3withSM2");
    assert_eq!(header("channel"), "AP");
    assert_eq!(header("funcCode"), "BILLRECORD_GET_FORAPI");
    assert_eq!(header("sysCode"), "AP");
    assert_eq!(header("content-type"), "application/json");

    state.captured.lock().unwrap().push(CapturedRequest {
      path,
      appid,
      body: text,
    });
    let response = state.bill_response.lock().unwrap().clone();
    return Response::builder()
      .status(StatusCode::OK)
      .header_str("content-type", "application/json")
      .body(desirable::Body::from(response.to_string()))
      .unwrap();
  }

  let envelope: serde_json::Value = serde_json::from_str(&text).unwrap();
  let body_sign = envelope["sign"].as_str().unwrap_or_default();
  let timestamp = header("timestamp");
  let appid = header("appid");
  let apisign = header("apisign");
  let expected_header = rspay_cmbpay::header_sign(APP_ID, APP_SECRET, body_sign, &timestamp);
  assert_eq!(apisign, expected_header, "CMB header apisign mismatch");
  let mut params = std::collections::BTreeMap::new();
  for (k, v) in envelope.as_object().unwrap() {
    if k == "sign" {
      continue;
    }
    let value = match v {
      serde_json::Value::String(s) => s.clone(),
      other => other.to_string(),
    };
    params.insert(k.clone(), value);
  }
  let merchant_verifier = load_public_key_base64(MERCHANT_PUBLIC_B64).unwrap();
  verify_base64(&merchant_verifier, &build_sign_string(&params), body_sign).unwrap();

  state.captured.lock().unwrap().push(CapturedRequest {
    path,
    appid,
    body: text,
  });

  let mut response: serde_json::Value = serde_json::from_str(&state.response_body.lock().unwrap()).unwrap();
  let mut sign_params = std::collections::BTreeMap::new();
  if let Some(object) = response.as_object() {
    for (k, v) in object {
      if k == "sign" {
        continue;
      }
      let value = match v {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
      };
      sign_params.insert(k.clone(), value);
    }
  }
  let response_sign = sign_base64(&state.cmb_signer, &build_sign_string(&sign_params)).unwrap();
  response["sign"] = serde_json::json!(response_sign);
  Response::builder()
    .status(StatusCode::OK)
    .header_str("content-type", "application/json")
    .body(desirable::Body::from(response.to_string()))
    .unwrap()
}

async fn spawn_mock(state: MockState) -> String {
  let mut app = Router::new().with_state(state);
  app.fallback(mock_api);
  let server = TestServer::spawn(app).await;
  format!("http://{}", server.addr())
}

fn client_for(base_url: &str, bill_check_host: Option<&str>) -> CmbpayClient {
  let mut config = CmbpayConfig::new(APP_ID, APP_SECRET, MER_ID, MERCHANT_PRIVATE_HEX, CMB_PUBLIC_B64)
    .unwrap()
    .host(base_url);
  if let Some(host) = bill_check_host {
    config = config.bill_check_host(host);
  }
  CmbpayClient::new(config).unwrap()
}

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;
type ResponseBody = Arc<Mutex<String>>;

fn mock_state(
  response: &serde_json::Value,
  bill_response: serde_json::Value,
) -> (MockState, Captured, ResponseBody) {
  let captured = Arc::new(Mutex::new(Vec::new()));
  let response_body = Arc::new(Mutex::new(response.to_string()));
  let state = MockState {
    captured: captured.clone(),
    response_body: response_body.clone(),
    bill_response: Arc::new(Mutex::new(bill_response)),
    cmb_signer: load_private_key_hex(CMB_PRIVATE_HEX).unwrap(),
  };
  (state, captured, response_body)
}

fn ok_response(biz: &serde_json::Value) -> serde_json::Value {
  serde_json::json!({
    "returnCode": "SUCCESS",
    "respCode": "SUCCESS",
    "biz_content": biz
  })
}

#[tokio::test]
async fn encrypted_pay_carries_sm2_envelope() {
  let (state, captured, _response) = mock_state(
    &ok_response(&serde_json::json!({
      "merId": MER_ID,
      "orderId": "ORDER_ENC",
      "cmbOrderId": "CMB_ENC",
      "tradeState": "S"
    })),
    serde_json::json!({}),
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base, None);

  let encryptor = Encryptor::new();
  let terminal_cipher = encryptor.encrypt("{\"location\":\"+37.12/-121.213\"}").unwrap();
  assert_eq!(
    encryptor.decrypt(&terminal_cipher).unwrap(),
    "{\"location\":\"+37.12/-121.213\"}"
  );
  let resp = client
    .pay_encrypted(
      &PayReq {
        mer_id: MER_ID.into(),
        order_id: "ORDER_ENC".into(),
        user_id: "0001".into(),
        auth_code: "134650123456789012".into(),
        txn_amt: "1".into(),
        encrypt_terminal_info: Some(terminal_cipher),
        ..PayReq::default()
      },
      &encryptor,
    )
    .await
    .unwrap();
  assert_eq!(resp.biz_content.cmb_order_id, "CMB_ENC");
  assert_eq!(resp.biz_content.trade_state, "S");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/polypay/v1.0/mchorders/pay");
  let envelope: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  let encrypt_key = envelope["encryptKey"].as_str().expect("encryptKey present");
  // The bank (fixture private key) can open the envelope to recover the SM4 key
  // and decrypt the sensitive field.
  let cmb_signer = load_private_key_hex(CMB_PRIVATE_HEX).unwrap();
  let sm4_key = sm2_decrypt_der_base64(&cmb_signer, encrypt_key).unwrap();
  assert_eq!(sm4_key.len(), 16);
  let biz: serde_json::Value = serde_json::from_str(envelope["biz_content"].as_str().unwrap()).unwrap();
  let cipher = biz["encryptTerminalInfo"].as_str().unwrap();
  let plain = sm4_decrypt_base64(&sm4_key, cipher).unwrap();
  assert_eq!(
    String::from_utf8(plain).unwrap(),
    "{\"location\":\"+37.12/-121.213\"}"
  );
}

#[tokio::test]
async fn qr_code_apply_encrypted_and_with_key() {
  let (state, captured, _response) = mock_state(
    &ok_response(&serde_json::json!({
      "merId": MER_ID,
      "orderId": "ORDER_Q",
      "qrCode": "https://qr.cmbchina.com/enc",
      "cmbOrderId": "CMB_Q",
      "txnTime": "20260710120000"
    })),
    serde_json::json!({}),
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base, None);
  let encryptor = Encryptor::with_key(b"0123456789abcdef").unwrap();
  assert!(Encryptor::with_key(b"short").is_err());
  let cipher = encryptor.encrypt("6225880123456789").unwrap();
  let resp = client
    .qr_code_apply_encrypted(
      &QrCodeApplyReq {
        mer_id: MER_ID.into(),
        order_id: "ORDER_Q".into(),
        user_id: "0001".into(),
        notify_url: "https://merchant.example.com/cmb/notify".into(),
        txn_amt: "100".into(),
        encrypt_identity: Some(cipher),
        ..QrCodeApplyReq::default()
      },
      &encryptor,
    )
    .await
    .unwrap();
  assert_eq!(resp.biz_content.qr_code, "https://qr.cmbchina.com/enc");
  let captured = captured.lock().unwrap();
  let envelope: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  let encrypt_key = envelope["encryptKey"].as_str().unwrap();
  let cmb_signer = load_private_key_hex(CMB_PRIVATE_HEX).unwrap();
  assert_eq!(
    sm2_decrypt_der_base64(&cmb_signer, encrypt_key).unwrap(),
    b"0123456789abcdef"
  );
  assert!(envelope.get("sign").is_some());
}

#[tokio::test]
async fn extended_payment_endpoints() {
  let (state, captured, response) = mock_state(&ok_response(&serde_json::json!({})), serde_json::json!({}));
  let base = spawn_mock(state).await;
  let client = client_for(&base, None);
  let set_response = |biz: serde_json::Value| {
    *response.lock().unwrap() = ok_response(&biz).to_string();
  };

  set_response(serde_json::json!({"orderId": "S1", "payInfo": "alipay://pay", "cmbOrderId": "CMB_S1"}));
  let resp = client
    .serv_pay(&ServPayReq {
      mer_id: MER_ID.into(),
      order_id: "S1".into(),
      user_id: "0001".into(),
      notify_url: "https://merchant.example.com/cmb/notify".into(),
      txn_amt: "1".into(),
      ..ServPayReq::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.biz_content.pay_info, "alipay://pay");

  set_response(
    serde_json::json!({"orderId": "Z1", "qrCode": "https://qr.alipay.com/native", "cmbOrderId": "CMB_Z1"}),
  );
  let resp = client
    .zfb_native(&ZfbNativeReq {
      mer_id: MER_ID.into(),
      order_id: "Z1".into(),
      notify_url: "https://merchant.example.com/cmb/notify".into(),
      txn_amt: "1".into(),
      ..ZfbNativeReq::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.biz_content.qr_code, "https://qr.alipay.com/native");

  set_response(
    serde_json::json!({"merId": MER_ID, "orderId": "OQ1", "qrCode": "https://qr.cmbchina.com/oq"}),
  );
  let resp = client
    .order_qr_code_apply(&OrderQrCodeApplyReq {
      mer_id: MER_ID.into(),
      order_id: "OQ1".into(),
      user_id: "0001".into(),
      notify_url: "https://merchant.example.com/cmb/notify".into(),
      txn_amt: "1".into(),
      ..OrderQrCodeApplyReq::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.biz_content.qr_code, "https://qr.cmbchina.com/oq");

  set_response(serde_json::json!({
    "orderId": "M1",
    "cmbOrderId": "CMB_M1",
    "encryptedTradeInfo": "enc",
    "cmbMiniAppId": "gh_123"
  }));
  let resp = client
    .mini_app_order(&MiniAppOrderReq {
      mer_id: MER_ID.into(),
      order_id: "M1".into(),
      trade_type: "JSAPI".into(),
      user_id: "0001".into(),
      body: "mini".into(),
      notify_url: "https://merchant.example.com/cmb/notify".into(),
      txn_amt: "1".into(),
      spbill_create_ip: "127.0.0.1".into(),
      ..MiniAppOrderReq::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.biz_content.cmb_mini_app_id, "gh_123");

  set_response(serde_json::json!({"orderId": "C1", "cmbOrderId": "CMB_C1", "tn": "UP_TN_1"}));
  let resp = client
    .cloud_pay(&CloudPayReq {
      mer_id: MER_ID.into(),
      order_id: "C1".into(),
      trade_scene: "ONLINE".into(),
      user_id: "0001".into(),
      body: "cloud".into(),
      notify_url: "https://merchant.example.com/cmb/notify".into(),
      txn_amt: "1".into(),
      ..CloudPayReq::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.biz_content.tn, "UP_TN_1");

  set_response(serde_json::json!({"orderId": "E1", "cmbOrderId": "CMB_E1", "qrCode": "ecny://qr"}));
  let ecny_order = EcnyUnifiedOrderReq {
    mer_id: MER_ID.into(),
    order_id: "E1".into(),
    user_id: "0001".into(),
    notify_url: "https://merchant.example.com/cmb/notify".into(),
    currency_code: "156".into(),
    transaction_type: "TT01".into(),
    txn_amt: "1".into(),
    terminal_no: "T1".into(),
    terminal_ip: "127.0.0.1".into(),
    goods_name: "ecny".into(),
    trade_place: "SH".into(),
    order_time_expire: "2026-07-10T12:00:00".into(),
    ..EcnyUnifiedOrderReq::default()
  };
  let resp = client.ecny_unified_order(&ecny_order).await.unwrap();
  assert_eq!(resp.biz_content.qr_code, "ecny://qr");
  set_response(serde_json::json!({"orderId": "E1", "cmbOrderId": "CMB_E1", "contractResp": "ok"}));
  let resp = client.ecny_contract_unified_order(&ecny_order).await.unwrap();
  assert_eq!(resp.biz_content.contract_resp, "ok");

  set_response(serde_json::json!({"orderId": "E2", "cmbOrderId": "CMB_E2", "tradeState": "S"}));
  let resp = client
    .ecny_unified_payment(&EcnyUnifiedPaymentReq {
      mer_id: MER_ID.into(),
      order_id: "E2".into(),
      user_id: "0001".into(),
      notify_url: "https://merchant.example.com/cmb/notify".into(),
      currency_code: "156".into(),
      transaction_type: "TT01".into(),
      txn_amt: "1".into(),
      terminal_no: "T1".into(),
      terminal_ip: "127.0.0.1".into(),
      goods_name: "ecny".into(),
      trade_place: "SH".into(),
      order_time_expire: "2026-07-10T12:00:00".into(),
      auth_code: "6220000000000000000".into(),
      ..EcnyUnifiedPaymentReq::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.biz_content.trade_state, "S");

  set_response(serde_json::json!({"orderId": "E3", "cmbOrderId": "CMB_E3", "tradeState": "P"}));
  let subwallet = EcnySubwalletPayReq {
    mer_id: MER_ID.into(),
    order_id: "E3".into(),
    user_id: "0001".into(),
    currency_code: "156".into(),
    txn_amt: "1".into(),
    debtor_agent_id: "01000000".into(),
    authentic_code: "AC00".into(),
    authentic_info: "PROTOCOL_1".into(),
    goods_name: "ecny".into(),
    scene_id: "SCENE".into(),
    ..EcnySubwalletPayReq::default()
  };
  let resp = client.ecny_subwallet_pay(&subwallet).await.unwrap();
  assert_eq!(resp.biz_content.trade_state, "P");
  set_response(serde_json::json!({"orderId": "E3", "cmbOrderId": "CMB_E3", "contractResp": "c"}));
  let resp = client.ecny_contract_subwallet_pay(&subwallet).await.unwrap();
  assert_eq!(resp.biz_content.contract_resp, "c");

  set_response(serde_json::json!({"orderId": "A1", "cmbOrderId": "CMB_A1", "orderStr": "alipay_sdk=1"}));
  let resp = client
    .zfb_app(&ZfbAppReq {
      mer_id: MER_ID.into(),
      order_id: "A1".into(),
      user_id: "0001".into(),
      txn_amt: "1".into(),
      notify_url: "https://merchant.example.com/cmb/notify".into(),
      product_code: "QUICK_MSECURITY_PAY".into(),
      subject: "app".into(),
      ..ZfbAppReq::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.biz_content.order_str, "alipay_sdk=1");

  set_response(serde_json::json!({"orderId": "W1", "cmbOrderId": "CMB_W1", "formData": "<form></form>"}));
  let resp = client
    .zfb_wap(&ZfbWapReq {
      mer_id: MER_ID.into(),
      order_id: "W1".into(),
      user_id: "0001".into(),
      txn_amt: "1".into(),
      notify_url: "https://merchant.example.com/cmb/notify".into(),
      product_code: "QUICK_WAP_WAY".into(),
      quit_url: "https://merchant.example.com/quit".into(),
      subject: "wap".into(),
      ..ZfbWapReq::default()
    })
    .await
    .unwrap();
  assert_eq!(resp.biz_content.form_data, "<form></form>");

  set_response(serde_json::json!({"orderId": "P1", "cmbOrderId": "CMB_P1", "tradeState": "S"}));
  let resp = client
    .pap_query(&PapQueryReq {
      mer_id: MER_ID.into(),
      order_id: Some("P1".into()),
      cmb_order_id: None,
      user_id: "0001".into(),
    })
    .await
    .unwrap();
  assert_eq!(resp.biz_content.trade_state, "S");

  set_response(serde_json::json!({"openId": "openid_1", "subOpenId": "sub_1"}));
  let resp = client
    .open_id_query(&OpenIdQryReq {
      mer_id: MER_ID.into(),
      sub_app_id: Some("wx_app".into()),
      auth_code: "AUTH_CODE".into(),
    })
    .await
    .unwrap();
  assert_eq!(resp.biz_content.open_id, "openid_1");

  set_response(
    serde_json::json!({"merId": MER_ID, "fileDownloadUrl": "https://dl.cmbchina.com/20260710.csv"}),
  );
  let resp = client
    .statement_url(&StatementUrlReq {
      mer_id: MER_ID.into(),
      bill_date: "20260710".into(),
      bill_type: Some("zip".into()),
      url_type: None,
    })
    .await
    .unwrap();
  assert_eq!(
    resp.biz_content.file_download_url,
    "https://dl.cmbchina.com/20260710.csv"
  );

  set_response(serde_json::json!({"merId": MER_ID, "orderId": "X1", "cmbOrderId": "CMB_X1"}));
  let resp = client
    .cancel(&CancelReq {
      mer_id: MER_ID.into(),
      order_id: Some("X1".into()),
      cmb_order_id: None,
      user_id: "0001".into(),
    })
    .await
    .unwrap();
  assert_eq!(resp.biz_content.cmb_order_id, "CMB_X1");

  let captured = captured.lock().unwrap();
  let paths: Vec<&str> = captured.iter().map(|r| r.path.as_str()).collect();
  assert_eq!(
    paths,
    vec![
      "/polypay/v1.0/mchorders/servpay",
      "/polypay/v1.0/mchorders/zfbqrcode",
      "/polypay/v1.0/mchorders/orderqrcodeapply",
      "/polypay/v1.0/mchorders/MiniAppOrderApply",
      "/polypay/v1.0/mchorders/cloudpay",
      "/polypay/v1.0/mchorders/ecny/unifiedOrder",
      "/polypay/v1.0/mchorders/ecny/contractUnifiedOrder",
      "/polypay/v1.0/mchorders/ecny/unifiedPayment",
      "/polypay/v1.0/mchorders/ecny/subwalletpay",
      "/polypay/v1.0/mchorders/ecny/contractsubwalletpay",
      "/polypay/v1.0/mchorders/zfbapp",
      "/polypay/v1.0/mchorders/zfbwap",
      "/polypay/v1.0/mchorders/paporderquery",
      "/polypay/v1.0/mchorders/openidqrybyac",
      "/polypay/v1.0/mchorders/statementurl",
      "/polypay/v1.0/mchorders/cancel",
    ]
  );
}

#[tokio::test]
async fn bill_record_protocol_and_status_helpers() {
  let bill_response = serde_json::json!({
    "code": "SUC000000",
    "data": {
      "merchantNo": MER_ID,
      "billType": "JH_JZ",
      "downloadUrl": "https://dl.cmbchina.com/bill.csv",
      "settleStatus": "S",
      "billDate": "2026-07-10"
    },
    "message": "success",
    "timestamp": "2026-07-10 10:35:00"
  });
  let (state, captured, _response) = mock_state(&ok_response(&serde_json::json!({})), bill_response);
  let base = spawn_mock(state).await;
  let client = client_for(&base, None);

  // No bill check host configured → config error.
  let err = client
    .bill_record(
      None,
      &BillRecordReq {
        merchant_no: MER_ID.into(),
        bill_date: "2026-07-10".into(),
        bill_type: "JH_JZ".into(),
      },
    )
    .await
    .unwrap_err();
  assert!(matches!(err, Error::Config(_)));

  let resp = client
    .bill_record(
      Some(&format!("{base}/bill/check")),
      &BillRecordReq {
        merchant_no: MER_ID.into(),
        bill_date: "2026-07-10".into(),
        bill_type: "JH_JZ".into(),
      },
    )
    .await
    .unwrap();
  assert!(resp.is_bill_ready());
  assert!(!resp.is_bill_not_generated());
  assert!(!resp.is_no_bill());
  assert!(!resp.is_bill_empty());
  let data = resp.data.as_ref().unwrap();
  assert_eq!(data.download_url, "https://dl.cmbchina.com/bill.csv");
  assert_eq!(data.settle_status_desc(), "全部清分");

  {
    let captured = captured.lock().unwrap();
    assert_eq!(captured[0].path, "/bill/check/adapter");
    assert_eq!(captured[0].appid, APP_ID);
    let wrapper: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
    assert_eq!(wrapper["requestBody"]["merchantNo"], MER_ID);
    assert_eq!(wrapper["requestBody"]["billDate"], "2026-07-10");
    assert_eq!(wrapper["requestBody"]["billType"], "JH_JZ");
  }

  // Status code helpers.
  let mut status = rspay_cmbpay::BillRecordResp {
    code: "PMS05V0".into(),
    ..Default::default()
  };
  assert!(status.is_bill_not_generated());
  status.code = "PMS0RV1".into();
  assert!(status.is_no_bill());
  status.code = "PMS0RT2".into();
  assert!(status.is_bill_empty());
  let data = rspay_cmbpay::BillRecordData {
    settle_status: "T".into(),
    ..Default::default()
  };
  assert_eq!(data.settle_status_desc(), "部分清分");
  let data = rspay_cmbpay::BillRecordData {
    settle_status: "F".into(),
    ..Default::default()
  };
  assert_eq!(data.settle_status_desc(), "未清分");
  let data = rspay_cmbpay::BillRecordData::default();
  assert_eq!(data.settle_status_desc(), "未知状态");
}

#[tokio::test]
async fn bill_record_error_codes_map_to_channel_errors() {
  for (code, expected) in [
    ("PMS05V0", "not generated"),
    ("PMS0RV0", "not generated"),
    ("PMS05V1", "no bill"),
    ("PMS0RV1", "no bill"),
    ("PMS0RT2", "empty"),
    ("E0001", "failed"),
  ] {
    let bill_response = serde_json::json!({
      "code": code,
      "message": "msg",
      "timestamp": "2026-07-10 10:35:00"
    });
    let (state, _captured, _response) = mock_state(&ok_response(&serde_json::json!({})), bill_response);
    let base = spawn_mock(state).await;
    let client = client_for(&base, Some(&format!("{base}/bill/check")));
    let err = client
      .bill_record(
        None,
        &BillRecordReq {
          merchant_no: MER_ID.into(),
          bill_date: "2026-07-10".into(),
          bill_type: "JH_JZ".into(),
        },
      )
      .await
      .unwrap_err();
    let channel = err.as_channel_error().expect("expected channel error");
    assert_eq!(channel.code, code);
    assert!(
      channel.message.contains(expected),
      "code={code} message={} expected={expected}",
      channel.message
    );
  }
}

#[tokio::test]
async fn bill_channel_trait_apply_and_download() {
  let bill_response = serde_json::json!({
    "code": "SUC000000",
    "data": {
      "merchantNo": MER_ID,
      "billType": "JH_JZ",
      "downloadUrl": "placeholder",
      "settleStatus": "S",
      "billDate": "2026-07-10"
    },
    "message": "success",
    "timestamp": "2026-07-10 10:35:00"
  });
  let (state, _captured, _response) = mock_state(&ok_response(&serde_json::json!({})), bill_response);
  let base = spawn_mock(state).await;
  let client = client_for(&base, Some(&format!("{base}/bill/check")));

  let bill = client
    .apply_bill(&BillRequest {
      bill_date: "2026-07-10".into(),
      bill_type: BillType::Trade,
      account_type: None,
      extra: None,
    })
    .await
    .unwrap();
  assert_eq!(bill.download_url, "placeholder");

  let data = client
    .download_bill(&format!("{base}/files/bill.csv"))
    .await
    .unwrap();
  let text = String::from_utf8(data).unwrap();
  assert!(text.contains("MER_001,2026-07-10,100"));

  let err = client
    .apply_bill(&BillRequest {
      bill_date: "2026-07-10".into(),
      bill_type: BillType::FundFlow,
      account_type: None,
      extra: None,
    })
    .await
    .unwrap_err();
  assert!(matches!(err, Error::InvalidParam(_)));
}

#[tokio::test]
async fn system_error_and_comm_fail_helpers() {
  let (state, _captured, _response) = mock_state(
    &serde_json::json!({
      "returnCode": "SUCCESS",
      "respCode": "FAIL",
      "errCode": "SYSTERM_ERROR",
      "respMsg": "系统内部错误"
    }),
    serde_json::json!({}),
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base, None);
  let err = client
    .order_query(&rspay_cmbpay::OrderQueryReq {
      mer_id: MER_ID.into(),
      order_id: Some("ORDER_SYS".into()),
      cmb_order_id: None,
      user_id: "0001".into(),
      ..rspay_cmbpay::OrderQueryReq::default()
    })
    .await
    .unwrap_err();
  let channel = err.as_channel_error().expect("expected channel error");
  assert_eq!(channel.code, "SYSTERM_ERROR");
  assert!(rspay_cmbpay::is_system_error(&err));
  assert!(!rspay_cmbpay::is_system_error(&Error::invalid_param("x")));

  // PubResp helpers.
  let comm_fail = rspay_cmbpay::PubResp {
    return_code: "FAIL".into(),
    resp_code: String::new(),
    err_code: String::new(),
    ..Default::default()
  };
  assert!(comm_fail.is_comm_fail());
  assert!(!comm_fail.is_success());
  let sys = rspay_cmbpay::PubResp {
    return_code: "SUCCESS".into(),
    resp_code: "FAIL".into(),
    err_code: "SYSTERM_ERROR".into(),
    ..Default::default()
  };
  assert!(sys.is_system_error());
  assert!(!sys.is_comm_fail());
  let ok = rspay_cmbpay::PubResp {
    return_code: "SUCCESS".into(),
    resp_code: "SUCCESS".into(),
    ..Default::default()
  };
  assert!(ok.is_success());
  assert!(!ok.is_comm_fail());
  assert!(!ok.is_system_error());
}

#[tokio::test]
async fn parse_notify_data_fills_typed_fields_and_raw() {
  let client = client_for("http://127.0.0.1:1", None);
  let cmb_signer = load_private_key_hex(CMB_PRIVATE_HEX).unwrap();
  let mut fields = std::collections::BTreeMap::new();
  fields.insert("merId".to_string(), MER_ID.to_string());
  fields.insert("orderId".to_string(), "ORDER_TYPED".to_string());
  fields.insert("cmbOrderId".to_string(), "CMB_TYPED".to_string());
  fields.insert("txnAmt".to_string(), "250".to_string());
  fields.insert("tradeState".to_string(), "S".to_string());
  fields.insert("payType".to_string(), "WX".to_string());
  fields.insert("currencyCode".to_string(), "156".to_string());
  fields.insert("customExtField".to_string(), "ext".to_string());
  let sign = sign_base64(&cmb_signer, &build_sign_string(&fields)).unwrap();
  fields.insert("sign".to_string(), sign);
  let mut serializer = form_urlencoded::Serializer::new(String::new());
  for (k, v) in &fields {
    serializer.append_pair(k, v);
  }
  let body = serializer.finish();

  let data = client.parse_notify_data(body.as_bytes()).unwrap();
  assert_eq!(data.mer_id, MER_ID);
  assert_eq!(data.order_id, "ORDER_TYPED");
  assert_eq!(data.cmb_order_id, "CMB_TYPED");
  assert_eq!(data.txn_amt, "250");
  assert_eq!(data.pay_type, "WX");
  assert!(data.is_pay_success());
  assert_eq!(data.raw.get("customExtField").map(String::as_str), Some("ext"));

  // Tampered notification fails signature verification.
  let tampered = body.replace("txnAmt=250", "txnAmt=1");
  assert!(matches!(
    client.parse_notify_data(tampered.as_bytes()),
    Err(Error::Signature(_))
  ));
}
