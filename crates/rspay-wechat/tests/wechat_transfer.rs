//! Tests for WeChat Pay v3 profit sharing and merchant transfer APIs.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::Response;
use axum::routing::any;
use rspay_core::crypto::{HashAlgorithm, RsaSigner, RsaVerifier};
use rspay_core::{
  Amount, BillChannel, BillRequest, BillType, QueryTransferRequest, SettleRequest, SettleState,
  SettlementChannel, TransferPayee, TransferRequest, TransferState,
};
use rspay_wechat::models::{
  ProfitSharingAddReceiverRequest, ProfitSharingOrderRequest, ProfitSharingReceiver,
  ProfitSharingReturnRequest, ProfitSharingUnfreezeRequest, TransferBatchRequest, TransferDetailInput,
};
use rspay_wechat::{WechatClient, WechatConfig};

const MERCHANT_PRIVATE: &str = include_str!("fixtures/merchant_private.pem");
const MERCHANT_PUBLIC: &str = include_str!("fixtures/merchant_public.pem");
const PLATFORM_PRIVATE: &str = include_str!("fixtures/platform_private.pem");
const PLATFORM_PUBLIC: &str = include_str!("fixtures/platform_public.pem");
const API_V3_KEY: &str = "0123456789ABCDEF0123456789ABCDEF";
const MCH_ID: &str = "1900000001";
const APP_ID: &str = "wx1234567890abcdef";
const SERIAL_NO: &str = "MERCHANT_SERIAL_001";
const PLATFORM_SERIAL: &str = "PLATFORM_SERIAL_001";

type Captured = Arc<Mutex<Vec<CapturedRequest>>>;

#[derive(Debug, Clone)]
struct CapturedRequest {
  method: String,
  path: String,
  body: String,
}

#[derive(Clone)]
struct MockState {
  captured: Captured,
  merchant_verifier: RsaVerifier,
  platform_signer: RsaSigner,
  response_body: Arc<Mutex<String>>,
}

async fn mock_api(
  State(state): State<MockState>,
  method: Method,
  uri: Uri,
  headers: HeaderMap,
  body: Bytes,
) -> Response {
  let body_text = String::from_utf8_lossy(&body).into_owned();
  let path = uri
    .path_and_query()
    .map_or_else(|| uri.path().to_string(), |pq| pq.as_str().to_string());
  let authorization = headers
    .get("authorization")
    .and_then(|v| v.to_str().ok())
    .unwrap_or_default()
    .to_string();
  verify_authorization(
    &state.merchant_verifier,
    method.as_str(),
    &path,
    &body_text,
    &authorization,
  );
  state.captured.lock().unwrap().push(CapturedRequest {
    method: method.as_str().to_string(),
    path,
    body: body_text,
  });

  let response_body = state.response_body.lock().unwrap().clone();
  let timestamp = "1700000000";
  let nonce = "mocknonce";
  let message = format!("{timestamp}\n{nonce}\n{response_body}\n");
  let signature = state
    .platform_signer
    .sign(HashAlgorithm::Sha256, message.as_bytes())
    .unwrap();
  Response::builder()
    .status(StatusCode::OK)
    .header("content-type", "application/json")
    .header("Wechatpay-Timestamp", timestamp)
    .header("Wechatpay-Nonce", nonce)
    .header("Wechatpay-Signature", signature)
    .header("Wechatpay-Serial", PLATFORM_SERIAL)
    .header("Wechatpay-Signature-Type", "WECHATPAY2-SHA256-RSA2048")
    .body(axum::body::Body::from(response_body))
    .unwrap()
}

fn verify_authorization(verifier: &RsaVerifier, method: &str, path: &str, body: &str, header: &str) {
  let rest = header
    .strip_prefix("WECHATPAY2-SHA256-RSA2048 ")
    .unwrap_or_else(|| panic!("unexpected authorization scheme: {header}"));
  let mut fields = HashMap::new();
  for pair in rest.split(',') {
    let (key, value) = pair.split_once('=').unwrap();
    fields.insert(key.to_string(), value.trim_matches('"').to_string());
  }
  assert_eq!(fields.get("mchid").map(String::as_str), Some(MCH_ID));
  assert_eq!(fields.get("serial_no").map(String::as_str), Some(SERIAL_NO));
  let timestamp = fields.get("timestamp").unwrap();
  let nonce = fields.get("nonce_str").unwrap();
  let signature = fields.get("signature").unwrap();
  let message = format!("{method}\n{path}\n{timestamp}\n{nonce}\n{body}\n");
  verifier
    .verify(HashAlgorithm::Sha256, message.as_bytes(), signature)
    .expect("merchant request signature must verify");
}

async fn spawn_mock(state: MockState) -> String {
  let app = Router::new().fallback(any(mock_api)).with_state(state);
  let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
  let addr = listener.local_addr().unwrap();
  tokio::spawn(async move {
    axum::serve(listener, app).await.unwrap();
  });
  format!("http://{addr}")
}

fn setup(response_body: &str) -> (MockState, Captured, Arc<Mutex<String>>) {
  let captured: Captured = Arc::new(Mutex::new(Vec::new()));
  let body = Arc::new(Mutex::new(response_body.to_string()));
  let state = MockState {
    captured: captured.clone(),
    merchant_verifier: RsaVerifier::from_pem(MERCHANT_PUBLIC).unwrap(),
    platform_signer: RsaSigner::from_pem(PLATFORM_PRIVATE).unwrap(),
    response_body: body.clone(),
  };
  (state, captured, body)
}

fn client_for(base_url: &str) -> WechatClient {
  let config = WechatConfig::new(MCH_ID, APP_ID, SERIAL_NO, API_V3_KEY, MERCHANT_PRIVATE)
    .unwrap()
    .base_url(base_url)
    .with_platform_key(PLATFORM_SERIAL, PLATFORM_PUBLIC)
    .unwrap();
  WechatClient::new(config).unwrap()
}

#[tokio::test]
async fn profit_sharing_order_and_query() {
  let (state, captured, body) = setup(
    r#"{"sub_mchid":"1900000109","transaction_id":"4200000001","out_order_no":"PS_001","order_id":"3008450740201411110007820472","state":"PROCESSING","receivers":[{"type":"MERCHANT_ID","account":"1900000109","amount":10,"description":"分账给商户","result":"PENDING"}]}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let request = ProfitSharingOrderRequest {
    appid: APP_ID.into(),
    transaction_id: "4200000001".into(),
    out_order_no: "PS_001".into(),
    receivers: vec![ProfitSharingReceiver {
      receiver_type: "MERCHANT_ID".into(),
      account: "1900000109".into(),
      amount: 10,
      description: "分账给商户".into(),
    }],
    unfreeze_unsplit: Some(false),
  };
  let resp = client.profit_sharing_order(&request).await.unwrap();
  assert_eq!(resp.order_id, "3008450740201411110007820472");
  assert_eq!(resp.state, "PROCESSING");
  assert_eq!(resp.total_shared(), Amount::from_cents(10));

  *body.lock().unwrap() = r#"{"transaction_id":"4200000001","out_order_no":"PS_001","order_id":"3008450740201411110007820472","state":"FINISHED","receivers":[]}"#.to_string();
  let query = client.profit_sharing_query("PS_001", "4200000001").await.unwrap();
  assert_eq!(query.state, "FINISHED");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].method, "POST");
  assert_eq!(captured[0].path, "/v3/profitsharing/orders");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["transaction_id"], "4200000001");
  assert_eq!(sent["receivers"][0]["type"], "MERCHANT_ID");
  assert_eq!(sent["receivers"][0]["amount"], 10);
  assert_eq!(sent["unfreeze_unsplit"], false);
  assert_eq!(captured[1].method, "GET");
  assert_eq!(
    captured[1].path,
    "/v3/profitsharing/orders/PS_001?transaction_id=4200000001"
  );
}

#[tokio::test]
async fn profit_sharing_return_unfreeze_and_receivers() {
  let (state, captured, body) = setup(
    r#"{"order_id":"3008450740201411110007820472","out_order_no":"PS_001","out_return_no":"RET_001","return_id":"RID_001","return_mchid":"1900000109","amount":5,"result":"PROCESSING"}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let ret = ProfitSharingReturnRequest {
    sub_mchid: None,
    order_id: "3008450740201411110007820472".into(),
    out_order_no: "PS_001".into(),
    out_return_no: "RET_001".into(),
    return_mchid: "1900000109".into(),
    amount: 5,
    description: "回退".into(),
  };
  let resp = client.profit_sharing_return(&ret).await.unwrap();
  assert_eq!(resp.return_id, "RID_001");
  assert_eq!(resp.result, "PROCESSING");

  *body.lock().unwrap() = r#"{"transaction_id":"4200000001","out_order_no":"UNFREEZE_001","order_id":"3008450740201411110007820472","state":"PROCESSING"}"#.to_string();
  let unfreeze = client
    .profit_sharing_unfreeze(&ProfitSharingUnfreezeRequest {
      sub_mchid: None,
      transaction_id: "4200000001".into(),
      out_order_no: "UNFREEZE_001".into(),
      description: "解冻剩余资金".into(),
    })
    .await
    .unwrap();
  assert_eq!(unfreeze.out_order_no, "UNFREEZE_001");

  *body.lock().unwrap() =
    r#"{"sub_mchid":"1900000109","type":"MERCHANT_ID","account":"1900000109","relation_type":"STORE"}"#
      .to_string();
  let add = client
    .profit_sharing_add_receiver(&ProfitSharingAddReceiverRequest {
      sub_mchid: Some("1900000109".into()),
      receiver_type: "MERCHANT_ID".into(),
      account: "1900000109".into(),
      name: None,
      relation_type: "STORE".into(),
      custom_relation: None,
    })
    .await
    .unwrap();
  assert_eq!(add.relation_type, "STORE");

  let delete = client
    .profit_sharing_delete_receiver(&ProfitSharingAddReceiverRequest {
      sub_mchid: Some("1900000109".into()),
      receiver_type: "MERCHANT_ID".into(),
      account: "1900000109".into(),
      name: None,
      relation_type: "STORE".into(),
      custom_relation: None,
    })
    .await
    .unwrap();
  assert_eq!(delete.account, "1900000109");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/v3/profitsharing/return-orders");
  assert_eq!(captured[1].path, "/v3/profitsharing/orders/unfreeze");
  assert_eq!(captured[2].path, "/v3/profitsharing/receivers/add");
  assert_eq!(captured[3].path, "/v3/profitsharing/receivers/delete");
}

#[tokio::test]
async fn transfer_batch_and_queries() {
  let (state, captured, body) = setup(
    r#"{"out_batch_no":"BATCH_001","batch_id":"13100000653000950604202105123347","create_time":"2024-01-01T12:00:00+08:00"}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let request = TransferBatchRequest {
    appid: APP_ID.into(),
    out_batch_no: "BATCH_001".into(),
    batch_name: "提现".into(),
    batch_remark: "用户提现".into(),
    total_amount: 100,
    total_num: 1,
    transfer_detail_list: vec![TransferDetailInput {
      out_detail_no: "DETAIL_001".into(),
      transfer_amount: 100,
      transfer_remark: "提现".into(),
      openid: "oUpF8uMuAJO_M2pxb1Q9zNjWeS6o".into(),
      user_name: None,
    }],
    transfer_scene_id: Some("1000".into()),
  };
  let resp = client.transfer_batch(&request).await.unwrap();
  assert_eq!(resp.batch_id, "13100000653000950604202105123347");

  *body.lock().unwrap() = r#"{"transfer_batch":{"mchid":"1900000001","out_batch_no":"BATCH_001","batch_id":"13100000653000950604202105123347","appid":"wx1234567890abcdef","batch_status":"FINISHED","total_amount":100,"total_num":1,"success_amount":100,"success_num":1,"fail_amount":0,"fail_num":0},"transfer_detail_list":[{"detail_id":"D1","out_detail_no":"DETAIL_001","detail_status":"SUCCESS","transfer_amount":100,"transfer_remark":"提现","openid":"oUpF8uMuAJO_M2pxb1Q9zNjWeS6o"}]}"#.to_string();
  let query = client
    .transfer_batch_query("13100000653000950604202105123347")
    .await
    .unwrap();
  assert_eq!(query.transfer_batch.batch_status, "FINISHED");
  assert_eq!(query.transfer_detail_list[0].detail_status, "SUCCESS");

  let by_out = client.transfer_batch_query_by_out_no("BATCH_001").await.unwrap();
  assert_eq!(by_out.transfer_batch.out_batch_no, "BATCH_001");

  *body.lock().unwrap() = r#"{"mchid":"1900000001","out_batch_no":"BATCH_001","batch_id":"13100000653000950604202105123347","out_detail_no":"DETAIL_001","detail_id":"D1","detail_status":"SUCCESS","transfer_amount":100,"transfer_remark":"提现","openid":"oUpF8uMuAJO_M2pxb1Q9zNjWeS6o"}"#.to_string();
  let detail = client
    .transfer_detail_query("13100000653000950604202105123347", "D1")
    .await
    .unwrap();
  assert_eq!(detail.detail_id, "D1");
  let detail2 = client
    .transfer_detail_query_by_out_no("BATCH_001", "DETAIL_001")
    .await
    .unwrap();
  assert_eq!(detail2.out_detail_no, "DETAIL_001");

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/v3/transfer/batches");
  let sent: serde_json::Value = serde_json::from_str(&captured[0].body).unwrap();
  assert_eq!(sent["total_amount"], 100);
  assert_eq!(sent["total_num"], 1);
  assert_eq!(sent["transfer_detail_list"][0]["out_detail_no"], "DETAIL_001");
  assert_eq!(sent["transfer_detail_list"][0]["transfer_amount"], 100);
  assert_eq!(
    captured[1].path,
    "/v3/transfer/batches/batch-id/13100000653000950604202105123347?need_query_detail=false"
  );
  assert_eq!(
    captured[2].path,
    "/v3/transfer/batches/out-batch-no/BATCH_001?need_query_detail=false"
  );
  assert_eq!(
    captured[3].path,
    "/v3/transfer/batches/batch-id/13100000653000950604202105123347/details/detail-id/D1"
  );
  assert_eq!(
    captured[4].path,
    "/v3/transfer/batches/out-batch-no/BATCH_001/details/out-detail-no/DETAIL_001"
  );
}

#[tokio::test]
async fn transfer_batch_validates_totals_locally() {
  let (state, captured, _body) = setup("{}");
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  let mut request = TransferBatchRequest {
    appid: APP_ID.into(),
    out_batch_no: "BATCH_002".into(),
    batch_name: "提现".into(),
    batch_remark: "用户提现".into(),
    total_amount: 100,
    total_num: 1,
    transfer_detail_list: vec![TransferDetailInput {
      out_detail_no: "DETAIL_002".into(),
      transfer_amount: 50,
      transfer_remark: "提现".into(),
      openid: "o1".into(),
      user_name: None,
    }],
    transfer_scene_id: None,
  };
  let err = client.transfer_batch(&request).await.unwrap_err();
  assert!(matches!(err, rspay_core::Error::InvalidParam(_)), "got {err:?}");
  request.total_amount = 50;
  request.total_num = 2;
  let err = client.transfer_batch(&request).await.unwrap_err();
  assert!(matches!(err, rspay_core::Error::InvalidParam(_)), "got {err:?}");
  assert!(captured.lock().unwrap().is_empty(), "no HTTP call should be made");
}

#[tokio::test]
async fn unified_settlement_transfer_and_bill_channels() {
  let (state, captured, body) = setup(
    r#"{"sub_mchid":"1900000109","transaction_id":"4200000001","out_order_no":"PS_U1","order_id":"3008","state":"PROCESSING","receivers":[]}"#,
  );
  let base = spawn_mock(state).await;
  let client = client_for(&base);

  // Unified settle
  let settled = client
    .settle(&SettleRequest {
      trade_no: "4200000001".into(),
      out_settle_no: "PS_U1".into(),
      receivers: vec![rspay_core::SettleReceiver {
        account_type: "MERCHANT_ID".into(),
        account: "1900000109".into(),
        amount: Amount::from_cents(10),
        description: Some("分账".into()),
        name: None,
      }],
      description: None,
      payer_account: None,
      unfreeze_unsplit: Some(false),
      extra: None,
    })
    .await
    .unwrap();
  assert_eq!(settled.out_settle_no, "PS_U1");
  assert_eq!(settled.settle_id.as_deref(), Some("3008"));
  assert_eq!(settled.state, SettleState::Processing);

  // Unified settle query
  *body.lock().unwrap() = r#"{"transaction_id":"4200000001","out_order_no":"PS_U1","order_id":"3008","state":"FINISHED","receivers":[]}"#.to_string();
  let query = client
    .query_settle(&rspay_core::QuerySettleRequest {
      out_settle_no: "PS_U1".into(),
      trade_no: Some("4200000001".into()),
    })
    .await
    .unwrap();
  assert_eq!(query.state, SettleState::Finished);

  // Unified transfer (new transfer-bills API)
  *body.lock().unwrap() = r#"{"out_bill_no":"BILL_U1","transfer_bill_no":"TB_U1","create_time":"2024-01-01T12:00:00+08:00","state":"ACCEPTED"}"#.to_string();
  let transfer = client
    .transfer(&TransferRequest {
      out_bill_no: "BILL_U1".into(),
      amount: Amount::from_cents(100),
      payee: TransferPayee::OpenId {
        openid: "oUpF8uMuAJO_M2pxb1Q9zNjWeS6o".into(),
        name: None,
      },
      description: "提现".into(),
      notify_url: Some("https://merchant.example.com/wechat/notify".into()),
      extra: None,
    })
    .await
    .unwrap();
  assert_eq!(transfer.state, TransferState::Accepted);
  assert_eq!(transfer.bill_id.as_deref(), Some("TB_U1"));

  *body.lock().unwrap() = r#"{"mch_id":"1900000001","out_bill_no":"BILL_U1","transfer_bill_no":"TB_U1","appid":"wx1234567890abcdef","state":"SUCCESS","transfer_amount":100,"transfer_remark":"提现","openid":"oUpF8uMuAJO_M2pxb1Q9zNjWeS6o"}"#.to_string();
  let transfer_query = client
    .query_transfer(&QueryTransferRequest {
      out_bill_no: "BILL_U1".into(),
    })
    .await
    .unwrap();
  assert_eq!(transfer_query.state, TransferState::Success);
  assert_eq!(transfer_query.amount, Some(Amount::from_cents(100)));

  // Bill application
  *body.lock().unwrap() = r#"{"hash_type":"SHA1","hash_value":"deadbeef","download_url":"https://api.mch.weixin.qq.com/v3/billdownload/file?token=abc"}"#.to_string();
  let bill = client
    .apply_bill(&BillRequest {
      bill_date: "2024-01-01".into(),
      bill_type: BillType::Trade,
      account_type: None,
      extra: None,
    })
    .await
    .unwrap();
  assert_eq!(bill.hash_type.as_deref(), Some("SHA1"));
  assert!(bill.download_url.contains("token=abc"));

  let captured = captured.lock().unwrap();
  assert_eq!(captured[0].path, "/v3/profitsharing/orders");
  assert_eq!(
    captured[1].path,
    "/v3/profitsharing/orders/PS_U1?transaction_id=4200000001"
  );
  assert_eq!(captured[2].path, "/v3/fund-app/mch-transfer/transfer-bills");
  assert_eq!(
    captured[3].path,
    "/v3/fund-app/mch-transfer/transfer-bills/out-bill-no/BILL_U1"
  );
  assert_eq!(
    captured[4].path,
    "/v3/bill/tradebill?bill_date=2024-01-01&tar_type=GZIP"
  );
}
