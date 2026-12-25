//! Alipay openapi v2 client.

use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::{FixedOffset, Utc};
use rspay_core::{
  Amount, BillChannel, BillRequest, BillResponse, BillType, ChannelError, ClosePaymentRequest,
  CreatePaymentRequest, CreatePaymentResponse, Error, HttpClient, HttpRequest, NotifyAck, NotifyEvent,
  NotifyRequest, PaymentChannel, PaymentPayload, PaymentQueryResponse, PaymentScene, QueryPaymentRequest,
  QueryRefundRequest, QuerySettleRequest, QueryTransferRequest, RefundQueryResponse, RefundRequest,
  RefundResponse, RefundState, Result, SettleQueryResponse, SettleReceiver, SettleRequest, SettleResponse,
  SettleState, SettlementChannel, TradeState, TransferPayee, TransferQueryResponse, TransferRequest,
  TransferResponse, TransferState,
};
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::config::AlipayConfig;
use crate::models::{
  AcquireCustomsBiz, AcquireCustomsQueryBiz, AlipayNotify, AlipayUploadFile,
  AntMerchantExpandIndirectImageUploadResponse, AntMerchantExpandMccQueryResponse,
  AntMerchantExpandShopReceiptAccountSaveResponse, AntMerchantOrderQueryResponse,
  AntMerchantShopCloseResponse, AntMerchantShopConsultResponse, AntMerchantShopCreateResponse,
  AntMerchantShopModifyResponse, AntMerchantShopPageQueryResponse, AntMerchantShopQueryResponse,
  BillDownloadUrlQueryBiz, BillDownloadUrlQueryResponse, CommerceAirCallcenterTradeApplyResponse,
  CommerceBenefitApplyResponse, CommerceBenefitVerifyResponse, CommerceTransportNfccardSendResponse,
  DataBillAccountLogQueryResponse, DataBillBalanceQueryResponse, DataBillEreceiptApplyResponse,
  DataBillEreceiptQueryResponse, DataDataserviceAdDataQueryResponse, DataServiceAdConversionUploadResponse,
  DataServiceAdPromotepageBatchqueryResponse, DataServiceAdPromotepageDownloadResponse,
  DataServiceAdReportdataQueryResponse, DataServiceXlightTaskQueryResponse, FaceCertifyInitializeResponse,
  FaceCertifyQueryResponse, FaceCertifyVerifyResponse, FaceCheckInitializeResponse, FaceCheckQueryResponse,
  FaceSourceCertifyResponse, FaceVerificationInitializeResponse, FaceVerificationQueryResponse,
  FundAccountQueryBiz, FundAccountQueryResponse, FundAuthOperationCancelBiz, FundAuthOperationCancelResponse,
  FundAuthOperationDetailQueryBiz, FundAuthOperationDetailQueryResponse, FundAuthOrderFreezeBiz,
  FundAuthOrderFreezeResponse, FundAuthOrderUnfreezeBiz, FundAuthOrderUnfreezeResponse,
  FundAuthOrderVoucherCreateBiz, FundAuthOrderVoucherCreateResponse, FundBatchCloseResponse,
  FundBatchCreateResponse, FundBatchDetailQueryResponse, FundTransCommonQueryBiz,
  FundTransCommonQueryResponse, FundTransOrderQueryBiz, FundTransOrderQueryResponse,
  FundTransPagePayResponse, FundTransPayeeBindQueryBiz, FundTransPayeeBindQueryResponse, FundTransRefundBiz,
  FundTransRefundResponse, FundTransUniTransferBiz, FundTransUniTransferResponse,
  IndustryInvoiceApplyCreateResponse, IndustryInvoiceApplyQueryResponse, IndustryInvoiceApplyRetryResponse,
  IndustryInvoiceCompanyQueryResponse, KoubeiTradeItemorderBuyResponse, KoubeiTradeItemorderQueryResponse,
  KoubeiTradeItemorderRefundResponse, KoubeiTradeOrderAggregateConsultResponse,
  KoubeiTradeOrderConsultResponse, KoubeiTradeOrderPrecreateResponse,
  KoubeiTradeTicketTicketcodeCancelResponse, KoubeiTradeTicketTicketcodeDelayResponse,
  KoubeiTradeTicketTicketcodeQueryResponse, KoubeiTradeTicketTicketcodeSendResponse,
  MarketingActivityBatchQueryResponse, MarketingActivityConsultResponse,
  MarketingActivityDeliveryCreateResponse, MarketingActivityDeliveryQueryResponse,
  MarketingActivityDeliveryStopResponse, MarketingActivityOrderVoucherAppendResponse,
  MarketingActivityOrderVoucherCodeCountResponse, MarketingActivityOrderVoucherCodeDepositResponse,
  MarketingActivityOrderVoucherCreateResponse, MarketingActivityOrderVoucherModifyResponse,
  MarketingActivityOrderVoucherQueryResponse, MarketingActivityOrderVoucherRefundResponse,
  MarketingActivityOrderVoucherStopResponse, MarketingActivityOrderVoucherUseResponse,
  MarketingActivityQueryAppBatchQueryResponse, MarketingActivityQueryGoodsBatchQueryResponse,
  MarketingActivityQueryMerchantBatchQueryResponse, MarketingActivityQueryResponse,
  MarketingActivityQueryShopBatchQueryResponse, MarketingActivityQueryUserBatchQueryVoucherResponse,
  MarketingActivityQueryUserQueryVoucherResponse, MarketingActivityVoucherCreateResponse,
  MarketingActivityVoucherModifyResponse, MarketingActivityVoucherPublishResponse,
  MarketingActivityVoucherQueryResponse, MarketingActivityVoucherStopResponse,
  MarketingCampaignCashCreateResponse, MarketingCampaignCashDetailQueryResponse,
  MarketingCampaignCashListQueryResponse, MarketingCampaignCashStatusModifyResponse,
  MarketingCampaignCashTriggerResponse, MarketingCampaignOrderVoucherConsultResponse,
  MarketingCardDeleteResponse, MarketingCardFormTemplateSetResponse, MarketingCardMessageNotifyResponse,
  MarketingCardQueryResponse, MarketingCardTemplateQueryResponse, MarketingCardTemplateResponse,
  MarketingCardUpdateResponse, MarketingMaterialImageUploadResponse, MarketingQipanBehaviorQueryResponse,
  MarketingQipanBoardQueryResponse, MarketingQipanCrowdBatchQueryResponse, MarketingQipanCrowdModifyResponse,
  MarketingQipanCrowdOperationCreateResponse, MarketingQipanCrowdQueryResponse,
  MarketingQipanCrowdTagQueryResponse, MarketingQipanCrowdWithTagCreateResponse,
  MarketingQipanCrowdWithTagQueryResponse, MarketingQipanInsightCityQueryResponse,
  MarketingQipanInsightQueryResponse, MarketingQipanTagBaseBatchQueryResponse,
  MarketingQipanTagQueryResponse, MarketingQipanTrendQueryResponse, MemberDataIsvCreateResponse,
  MerchantItemFileUploadResponse, MerchantQipanCrowdCreateResponse, MerchantQipanCrowdUserAddResponse,
  MerchantQipanCrowdUserDeleteResponse, OcrCommonDetectResponse, OcrMobileInitializeResponse,
  OcrServerDetectResponse, OfflineMaterialImageUploadResponse, OpenAppApiFieldApplyResponse,
  OpenAppApiFieldQueryResponse, OpenAppApiQueryResponse, OpenAppApiSceneQueryResponse,
  OpenAppInfoModifyResponse, OpenAppInfoQueryResponse, OpenAppQrcodeCreateResponse,
  OpenAuthTokenAppInviteCreateResponse, OpenAuthTokenAppQueryResponse, OpenAuthTokenAppResponse,
  OpenFeeAdjustApplyResponse, PayAppMarketingConsultResponse, PayeeInfo, PaymentTradeOrderCreateResponse,
  PcreditHuabeiAuthSettleApplyResponse, PublicCertDownloadResponse, RoyaltyParameter,
  SecurityCustomerRiskSendResponse, SecurityRiskComplaintFileUploadResponse,
  SecurityRiskComplaintInfoBatchqueryResponse, SecurityRiskComplaintInfoQueryResponse,
  SecurityRiskComplaintProcessFinishResponse, SecurityRiskContentSyncDetectResponse,
  SecurityRiskIndustryFarmingQueryResponse, SecurityRiskIndustryNsfQueryResponse,
  SecurityRiskIndustryScalperQueryResponse, SecurityRiskMarketingAwardingQueryResponse,
  SecurityRiskMarketingPurchaseQueryResponse, SystemOauthTokenResponse, TradeAdvanceConsultResponse,
  TradeCancelBiz, TradeCancelResponse, TradeCloseBiz, TradeCloseResponse, TradeCreateBiz,
  TradeCreateResponse, TradeCustomerCreateResponse, TradeCustomsDeclareBiz, TradeCustomsDeclareResponse,
  TradeFastpayRefundQueryResponse, TradeOrderInfoSyncBiz, TradeOrderInfoSyncResponse,
  TradeOrderOnSettleQueryResponse, TradeOrderPayBiz, TradeOrderPayResponse, TradeOrderSettleBiz,
  TradeOrderSettleQueryBiz, TradeOrderSettleQueryResponse, TradeOrderSettleResponse, TradePageBiz,
  TradePageRefundBiz, TradePageRefundResponse, TradePayBiz, TradePayResponse, TradePrecreateBiz,
  TradePrecreateResponse, TradePriceCreateResponse, TradePriceQueryResponse, TradeProductQueryResponse,
  TradeProductResponse, TradeQueryBiz, TradeQueryResponse, TradeRefundBiz, TradeRefundQueryBiz,
  TradeRefundResponse, TradeRelationBatchQueryResponse, TradeRelationResponse, TradeRepaybillQueryResponse,
  TradeRoyaltyRateQueryResponse, TradeSettleConfirmResponse, TradeSubscriptionQueryResponse,
  TradeSubscriptionResponse, UserAgreementExecutionplanModifyResponse, UserAgreementQueryResponse,
  UserAgreementTransferResponse, UserAgreementUnsignResponse, UserAlipaypointBudgetlibQueryResponse,
  UserAlipaypointSendResponse, UserAuthRelationshipQueryResponse, UserAuthZhimaorgIdentityApplyResponse,
  UserCertdocCertverifyConsultResponse, UserCertdocCertverifyPreconsultResponse, UserCertifyOpenInitResponse,
  UserCertifyOpenQueryResponse, UserCharityRecordexistQueryResponse, UserDelOAuthDetailQueryResponse,
  UserDtbankQrcodedataQueryResponse, UserFamilyArchiveInitializeResponse, UserFamilyArchiveQueryResponse,
  UserFamilyShareZmgoInitializeResponse, UserInfoShareResponse, UserTwostageCommonUseResponse,
  ZhimaCreditEpSceneAgreementResponse, ZhimaCreditEpSceneFulfillmentListSyncResponse,
  ZhimaCreditEpSceneFulfillmentSyncResponse, ZhimaCreditEpSceneRatingInitializeResponse,
  ZhimaCreditPayAfterUseAgreementQueryResponse, ZhimaCreditPayAfterUseCreditBizOrderFinishResponse,
  ZhimaCreditPayAfterUseCreditBizOrderQueryResponse, ZhimaCreditPayAfterUseCreditBizOrderResponse,
  ZhimaCreditPeZmgoAgreementQueryResponse, ZhimaCreditPeZmgoAgreementUnsignResponse,
  ZhimaCreditPeZmgoBizoptCloseResponse, ZhimaCreditPeZmgoCumulationSyncResponse,
  ZhimaCreditPeZmgoPaysignApplyResponse, ZhimaCreditPeZmgoPaysignConfirmResponse,
  ZhimaCreditPeZmgoPreorderCreateResponse, ZhimaCreditPeZmgoSettleApplyResponse,
  ZhimaCreditPeZmgoSettleRefundResponse, ZhimaCreditPeZmgoSettleUnfreezeResponse,
  ZhimaCreditScoreGetResponse, ZhimaCustomerJobworthAdapterQueryResponse,
  ZhimaCustomerJobworthAuthPreConsultResponse, ZhimaCustomerJobworthAuthQueryResponse,
  ZhimaCustomerJobworthSceneUseResponse, ZhimaMerchantZmgoCumulateQueryResponse,
  ZhimaMerchantZmgoCumulateSyncResponse, ZhimaMerchantZmgoTemplateCreateResponse,
  ZhimaMerchantZmgoTemplateQueryResponse, ZolozAuthenticationCustomerFtokenQueryResponse,
  ZolozAuthenticationSmilepayInitializeResponse,
};
use crate::sign::{SignType, canonicalize, encode_url_params, sign_params};

/// Alipay API version.
const API_VERSION: &str = "1.0";

/// Alipay openapi v2 client.
///
/// Cloning is cheap: the inner HTTP client and parsed keys are shared.
#[derive(Clone)]
pub struct AlipayClient {
  config: AlipayConfig,
  http: HttpClient,
}

impl std::fmt::Debug for AlipayClient {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("AlipayClient")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl AlipayClient {
  /// Create a client from configuration.
  pub fn new(config: AlipayConfig) -> Result<Self> {
    let http = HttpClient::new(config.timeout)?;
    Ok(Self { config, http })
  }

  /// Replace the underlying HTTP client (useful for custom proxies / tests).
  #[must_use]
  pub fn with_http_client(mut self, http: HttpClient) -> Self {
    self.http = http;
    self
  }

  /// Access the client configuration.
  pub fn config(&self) -> &AlipayConfig {
    &self.config
  }

  // ------------------------------------------------------------------
  // Generic request plumbing
  // ------------------------------------------------------------------

  /// Build the signed public request parameters for an API `method` with a
  /// JSON `biz_content` payload.
  pub fn build_params(
    &self,
    method: &str,
    biz_content: Option<&Value>,
    overrides: &BTreeMap<String, String>,
  ) -> Result<BTreeMap<String, String>> {
    build_v2_params(&self.config, method, biz_content, overrides)
  }

  /// Execute a gateway API call and return the parsed response node together
  /// with the signed request parameters that were sent.
  ///
  /// `response_key` is the top-level response node name, e.g.
  /// `alipay_trade_query_response` (use `error_response` for error payloads).
  pub async fn execute(
    &self,
    method: &str,
    biz_content: Option<&Value>,
    overrides: &BTreeMap<String, String>,
    response_key: &str,
  ) -> Result<(Value, BTreeMap<String, String>)> {
    let params = self.build_params(method, biz_content, overrides)?;
    let body = encode_url_params(&params);
    let request = HttpRequest::post(&self.config.gateway)
      .header("content-type", "application/x-www-form-urlencoded;charset=utf-8")
      .header("accept", "application/json")
      .body(body.into_bytes());
    let response = self.http.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "alipay gateway returned HTTP {}: {}",
        response.status,
        truncate(&response.text(), 512)
      )));
    }
    let text = response.text();
    let parsed = self.parse_response(&text, response_key)?;
    Ok((parsed, params))
  }

  /// Parse and verify a synchronous gateway response body.
  ///
  /// Returns the response node (e.g. the value of `alipay_trade_query_response`)
  /// as a JSON value after verifying its signature and checking the business
  /// code.
  fn parse_response(&self, body: &str, response_key: &str) -> Result<Value> {
    let raw_map: BTreeMap<String, Box<RawValue>> = serde_json::from_str(body)
      .map_err(|e| Error::UnexpectedResponse(format!("invalid alipay response JSON: {e}: {body}")))?;

    let response_raw = raw_map
      .get(response_key)
      .or_else(|| raw_map.get("error_response"))
      .ok_or_else(|| {
        Error::UnexpectedResponse(format!(
          "alipay response missing {response_key}: {}",
          truncate(body, 512)
        ))
      })?;
    let sign = raw_map.get("sign").map(|v| {
      let s: String = serde_json::from_str(v.get()).unwrap_or_default();
      s
    });

    if self.config.verify_sync_response {
      if let Some(cert_sn) = raw_map.get("alipay_cert_sn") {
        let returned: String = serde_json::from_str(cert_sn.get()).unwrap_or_default();
        if let Some(expected) = &self.config.alipay_cert_sn
          && !returned.is_empty()
          && &returned != expected
        {
          return Err(Error::signature(format!(
            "alipay_cert_sn mismatch: response={returned}, configured={expected}"
          )));
        }
      }
      let sign = sign
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| Error::signature("alipay response missing sign"))?;
      // Alipay signs the exact raw JSON text of the response node.
      self
        .config
        .verifier
        .verify(self.config.sign_type.hash(), response_raw.get().as_bytes(), sign)?;
    }

    let value: Value = serde_json::from_str(response_raw.get())?;
    if let Some(code) = value.get("code").and_then(Value::as_str)
      && code != "10000"
    {
      return Err(Error::Channel(channel_error_from_value(&value)));
    }
    Ok(value)
  }

  /// Call an endpoint whose response node has a predictable name derived from
  /// the method (`alipay.trade.query` -> `alipay_trade_query_response`).
  /// Call an endpoint whose response node is named `<method>_response`
  /// (e.g. `alipay.trade.query` -> `alipay_trade_query_response`) and
  /// deserialize it into `T`.
  pub async fn call<T: DeserializeOwned>(
    &self,
    method: &str,
    biz: &Value,
    overrides: &BTreeMap<String, String>,
  ) -> Result<(T, Value)> {
    let response_key = format!("{}_response", method.replace('.', "_"));
    let (value, _) = self.execute(method, Some(biz), overrides, &response_key).await?;
    let typed: T = serde_json::from_value(value.clone())?;
    Ok((typed, value))
  }

  // ------------------------------------------------------------------
  // Business APIs
  // ------------------------------------------------------------------

  /// `alipay.trade.precreate` — generate a QR code for in-person payment.
  pub async fn trade_precreate(&self, biz: &TradePrecreateBiz) -> Result<TradePrecreateResponse> {
    let value = serde_json::to_value(biz)?;
    let overrides = notify_override(&self.config);
    let (resp, _) = self
      .call::<TradePrecreateResponse>("alipay.trade.precreate", &value, &overrides)
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.pay` — pay with a buyer payment barcode (当面付 / 条码支付).
  pub async fn trade_pay(&self, biz: &TradePayBiz) -> Result<TradePayResponse> {
    if biz.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if biz.subject.trim().is_empty() {
      return Err(Error::invalid_param("subject must not be empty"));
    }
    if biz.total_amount.trim().is_empty() {
      return Err(Error::invalid_param("total_amount must not be empty"));
    }
    if biz.auth_code.as_deref().is_none_or(|s| s.trim().is_empty()) {
      return Err(Error::invalid_param("auth_code must not be empty"));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<TradePayResponse>("alipay.trade.pay", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.order.pay` — pay an existing trade order.
  pub async fn trade_order_pay(&self, biz: &TradeOrderPayBiz) -> Result<TradeOrderPayResponse> {
    if biz.trade_no.trim().is_empty() {
      return Err(Error::invalid_param("trade_no must not be empty"));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<TradeOrderPayResponse>("alipay.trade.order.pay", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.orderinfo.sync` — sync order business info (e.g. credit auth).
  pub async fn trade_order_info_sync(
    &self,
    biz: &TradeOrderInfoSyncBiz,
  ) -> Result<TradeOrderInfoSyncResponse> {
    if biz.out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    if biz.trade_no.trim().is_empty() {
      return Err(Error::invalid_param("trade_no must not be empty"));
    }
    if biz.biz_type.trim().is_empty() {
      return Err(Error::invalid_param("biz_type must not be empty"));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<TradeOrderInfoSyncResponse>("alipay.trade.orderinfo.sync", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.customs.declare` — declare a trade to customs (统一收单报关).
  pub async fn trade_customs_declare(
    &self,
    biz: &TradeCustomsDeclareBiz,
  ) -> Result<TradeCustomsDeclareResponse> {
    if biz.out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    if biz.trade_no.trim().is_empty() {
      return Err(Error::invalid_param("trade_no must not be empty"));
    }
    if biz.merchant_customs_code.trim().is_empty() {
      return Err(Error::invalid_param("merchant_customs_code must not be empty"));
    }
    if biz.merchant_customs_name.trim().is_empty() {
      return Err(Error::invalid_param("merchant_customs_name must not be empty"));
    }
    if biz.amount.trim().is_empty() {
      return Err(Error::invalid_param("amount must not be empty"));
    }
    if biz.customs_place.trim().is_empty() {
      return Err(Error::invalid_param("customs_place must not be empty"));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<TradeCustomsDeclareResponse>("alipay.trade.customs.declare", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.create` — create a trade and return its `trade_no`.
  pub async fn trade_create(&self, biz: &TradeCreateBiz) -> Result<TradeCreateResponse> {
    let value = serde_json::to_value(biz)?;
    let overrides = notify_override(&self.config);
    let (resp, _) = self
      .call::<TradeCreateResponse>("alipay.trade.create", &value, &overrides)
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.query` — query the trade state.
  pub async fn trade_query(&self, biz: &TradeQueryBiz) -> Result<TradeQueryResponse> {
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<TradeQueryResponse>("alipay.trade.query", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.close` — close an unpaid trade.
  pub async fn trade_close(&self, biz: &TradeCloseBiz) -> Result<TradeCloseResponse> {
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<TradeCloseResponse>("alipay.trade.close", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.cancel` — cancel (undo) a payment that has not been
  /// settled, or reverse it after settlement.
  ///
  /// Note that Alipay may return `retry_flag = "Y"` with a suggested `action`
  /// (`close` or `refund`); the response fields are exposed for callers to
  /// inspect.
  pub async fn trade_cancel(&self, biz: &TradeCancelBiz) -> Result<TradeCancelResponse> {
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<TradeCancelResponse>("alipay.trade.cancel", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.page.refund` — refund for page-pay / app-pay / wap-pay
  /// orders that were created before the unified trade API.
  pub async fn trade_page_refund(&self, biz: &TradePageRefundBiz) -> Result<TradePageRefundResponse> {
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<TradePageRefundResponse>("alipay.trade.page.refund", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.refund` — refund a paid trade.
  pub async fn trade_refund(&self, biz: &TradeRefundBiz) -> Result<TradeRefundResponse> {
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<TradeRefundResponse>("alipay.trade.refund", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.fastpay.refund.query` — query a refund.
  pub async fn trade_refund_query(
    &self,
    biz: &TradeRefundQueryBiz,
  ) -> Result<TradeFastpayRefundQueryResponse> {
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<TradeFastpayRefundQueryResponse>("alipay.trade.fastpay.refund.query", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.order.settle` — settle (split) a paid trade to one or more
  /// receivers.
  pub async fn trade_order_settle(&self, biz: &TradeOrderSettleBiz) -> Result<TradeOrderSettleResponse> {
    if biz.out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    if biz.trade_no.trim().is_empty() {
      return Err(Error::invalid_param("trade_no must not be empty"));
    }
    if biz.royalty_parameters.is_empty() {
      return Err(Error::invalid_param("royalty_parameters must not be empty"));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<TradeOrderSettleResponse>("alipay.trade.order.settle", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.order.settle.query` — query a settlement request.
  pub async fn trade_order_settle_query(
    &self,
    biz: &TradeOrderSettleQueryBiz,
  ) -> Result<TradeOrderSettleQueryResponse> {
    if biz.out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<TradeOrderSettleQueryResponse>("alipay.trade.order.settle.query", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.fund.trans.uni.transfer` — single transfer to an Alipay account.
  pub async fn fund_trans_uni_transfer(
    &self,
    biz: &FundTransUniTransferBiz,
  ) -> Result<FundTransUniTransferResponse> {
    if biz.out_biz_no.trim().is_empty() {
      return Err(Error::invalid_param("out_biz_no must not be empty"));
    }
    if biz.trans_amount.trim().is_empty() {
      return Err(Error::invalid_param("trans_amount must not be empty"));
    }
    if biz.product_code.trim().is_empty() {
      return Err(Error::invalid_param("product_code must not be empty"));
    }
    if biz.payee_info.identity.trim().is_empty() {
      return Err(Error::invalid_param("payee_info.identity must not be empty"));
    }
    let value = serde_json::to_value(biz)?;
    let overrides = notify_override(&self.config);
    let (resp, _) = self
      .call::<FundTransUniTransferResponse>("alipay.fund.trans.uni.transfer", &value, &overrides)
      .await?;
    Ok(resp)
  }

  /// `alipay.fund.trans.common.query` — query a transfer order.
  pub async fn fund_trans_common_query(
    &self,
    biz: &FundTransCommonQueryBiz,
  ) -> Result<FundTransCommonQueryResponse> {
    if biz.order_id.is_none() && biz.out_biz_no.is_none() {
      return Err(Error::invalid_param(
        "order_id and out_biz_no must not both be empty",
      ));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<FundTransCommonQueryResponse>("alipay.fund.trans.common.query", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.fund.account.query` — query an Alipay user's fund account balance.
  pub async fn fund_account_query(&self, biz: &FundAccountQueryBiz) -> Result<FundAccountQueryResponse> {
    if biz.alipay_user_id.trim().is_empty() {
      return Err(Error::invalid_param("alipay_user_id must not be empty"));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<FundAccountQueryResponse>("alipay.fund.account.query", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.fund.trans.order.query` — query a transfer order (legacy API).
  pub async fn fund_trans_order_query(
    &self,
    biz: &FundTransOrderQueryBiz,
  ) -> Result<FundTransOrderQueryResponse> {
    if biz.out_biz_no.is_none() && biz.order_id.is_none() {
      return Err(Error::invalid_param(
        "out_biz_no and order_id must not both be empty",
      ));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<FundTransOrderQueryResponse>("alipay.fund.trans.order.query", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.fund.trans.refund` — return funds for a transfer order (资金退回).
  pub async fn fund_trans_refund(&self, biz: &FundTransRefundBiz) -> Result<FundTransRefundResponse> {
    if biz.order_id.trim().is_empty() {
      return Err(Error::invalid_param("order_id must not be empty"));
    }
    if biz.out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    if biz.refund_amount.trim().is_empty() {
      return Err(Error::invalid_param("refund_amount must not be empty"));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<FundTransRefundResponse>("alipay.fund.trans.refund", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.fund.trans.payee.bind.query` — query whether a payee account is
  /// bound for transfer.
  pub async fn fund_trans_payee_bind_query(
    &self,
    biz: &FundTransPayeeBindQueryBiz,
  ) -> Result<FundTransPayeeBindQueryResponse> {
    if biz.identity.trim().is_empty() {
      return Err(Error::invalid_param("identity must not be empty"));
    }
    if biz.identity_type.trim().is_empty() {
      return Err(Error::invalid_param("identity_type must not be empty"));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<FundTransPayeeBindQueryResponse>("alipay.fund.trans.payee.bind.query", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.fund.auth.order.freeze` — freeze funds (资金授权冻结) with a
  /// buyer barcode.
  pub async fn fund_auth_order_freeze(
    &self,
    biz: &FundAuthOrderFreezeBiz,
  ) -> Result<FundAuthOrderFreezeResponse> {
    if biz.auth_code.trim().is_empty() {
      return Err(Error::invalid_param("auth_code must not be empty"));
    }
    if biz.auth_code_type.trim().is_empty() {
      return Err(Error::invalid_param("auth_code_type must not be empty"));
    }
    if biz.out_order_no.trim().is_empty() {
      return Err(Error::invalid_param("out_order_no must not be empty"));
    }
    if biz.out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    if biz.order_title.trim().is_empty() {
      return Err(Error::invalid_param("order_title must not be empty"));
    }
    if biz.amount.trim().is_empty() {
      return Err(Error::invalid_param("amount must not be empty"));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<FundAuthOrderFreezeResponse>("alipay.fund.auth.order.freeze", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.fund.auth.order.voucher.create` — create a freeze voucher
  /// (资金授权发码).
  pub async fn fund_auth_order_voucher_create(
    &self,
    biz: &FundAuthOrderVoucherCreateBiz,
  ) -> Result<FundAuthOrderVoucherCreateResponse> {
    if biz.out_order_no.trim().is_empty() {
      return Err(Error::invalid_param("out_order_no must not be empty"));
    }
    if biz.out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    if biz.order_title.trim().is_empty() {
      return Err(Error::invalid_param("order_title must not be empty"));
    }
    if biz.amount.trim().is_empty() {
      return Err(Error::invalid_param("amount must not be empty"));
    }
    if biz.product_code.trim().is_empty() {
      return Err(Error::invalid_param("product_code must not be empty"));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<FundAuthOrderVoucherCreateResponse>(
        "alipay.fund.auth.order.voucher.create",
        &value,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.fund.auth.order.unfreeze` — unfreeze funds (资金授权解冻).
  pub async fn fund_auth_order_unfreeze(
    &self,
    biz: &FundAuthOrderUnfreezeBiz,
  ) -> Result<FundAuthOrderUnfreezeResponse> {
    if biz.auth_no.trim().is_empty() {
      return Err(Error::invalid_param("auth_no must not be empty"));
    }
    if biz.out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    if biz.amount.trim().is_empty() {
      return Err(Error::invalid_param("amount must not be empty"));
    }
    if biz.remark.trim().is_empty() {
      return Err(Error::invalid_param("remark must not be empty"));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<FundAuthOrderUnfreezeResponse>("alipay.fund.auth.order.unfreeze", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.fund.auth.operation.detail.query` — query an authorization
  /// operation (资金授权操作查询).
  pub async fn fund_auth_operation_detail_query(
    &self,
    biz: &FundAuthOperationDetailQueryBiz,
  ) -> Result<FundAuthOperationDetailQueryResponse> {
    if biz.auth_no.is_none() && biz.out_order_no.is_none() && biz.operation_id.is_none() {
      return Err(Error::invalid_param(
        "one of auth_no, out_order_no or operation_id is required",
      ));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<FundAuthOperationDetailQueryResponse>(
        "alipay.fund.auth.operation.detail.query",
        &value,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.fund.auth.operation.cancel` — cancel an authorization operation
  /// (资金授权撤销).
  pub async fn fund_auth_operation_cancel(
    &self,
    biz: &FundAuthOperationCancelBiz,
  ) -> Result<FundAuthOperationCancelResponse> {
    if biz.remark.trim().is_empty() {
      return Err(Error::invalid_param("remark must not be empty"));
    }
    if biz.auth_no.is_none() && biz.out_order_no.is_none() && biz.operation_id.is_none() {
      return Err(Error::invalid_param(
        "one of auth_no, out_order_no or operation_id is required",
      ));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<FundAuthOperationCancelResponse>("alipay.fund.auth.operation.cancel", &value, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// Build a signed v2 gateway redirect URL for an arbitrary `method`.
  ///
  /// Equivalent to gopay's `PageExecute`: signs the request with GET-style
  /// parameters and appends the query string to [`AlipayConfig::gateway`].
  pub fn page_execute(&self, method: &str, biz: &Value) -> Result<String> {
    let overrides = notify_override(&self.config);
    build_redirect_url_with(&self.config, method, biz, &overrides)
  }

  /// Build the signed order string for `alipay.trade.app.pay`.
  pub fn trade_app_pay(&self, biz: &TradePageBiz) -> Result<String> {
    let mut biz = biz.clone();
    biz.product_code = "QUICK_MSECURITY_PAY".to_string();
    let value = serde_json::to_value(&biz)?;
    let overrides = notify_override(&self.config);
    let params = self.build_params("alipay.trade.app.pay", Some(&value), &overrides)?;
    Ok(encode_url_params(&params))
  }

  /// Build the redirect URL for `alipay.trade.wap.pay` (mobile H5).
  pub fn trade_wap_pay(&self, biz: &TradePageBiz) -> Result<String> {
    let mut biz = biz.clone();
    biz.product_code = "QUICK_WAP_WAY".to_string();
    let value = serde_json::to_value(&biz)?;
    self.build_redirect_url("alipay.trade.wap.pay", &value, &notify_override(&self.config))
  }

  /// Build the redirect URL for `alipay.trade.page.pay` (desktop page).
  pub fn trade_page_pay(&self, biz: &TradePageBiz) -> Result<String> {
    let mut biz = biz.clone();
    biz.product_code = "FAST_INSTANT_TRADE_PAY".to_string();
    let value = serde_json::to_value(&biz)?;
    self.build_redirect_url("alipay.trade.page.pay", &value, &notify_override(&self.config))
  }

  fn build_redirect_url(
    &self,
    method: &str,
    biz: &Value,
    overrides: &BTreeMap<String, String>,
  ) -> Result<String> {
    build_redirect_url_with(&self.config, method, biz, overrides)
  }

  // ------------------------------------------------------------------
  // Subscription / Nexus Pay (订阅)
  // ------------------------------------------------------------------

  /// `alipay.trade.product.create` — create a subscription product.
  pub async fn trade_product_create(&self, biz: Value) -> Result<TradeProductResponse> {
    validate_json_fields(&biz, &["name", "description"])?;
    let (resp, _) = self
      .call::<TradeProductResponse>("alipay.trade.product.create", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.product.modify` — modify a subscription product.
  pub async fn trade_product_modify(&self, biz: Value) -> Result<TradeProductResponse> {
    validate_json_fields(&biz, &["product_id"])?;
    let (resp, _) = self
      .call::<TradeProductResponse>("alipay.trade.product.modify", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.product.query` — query subscription products.
  pub async fn trade_product_query(&self, biz: Value) -> Result<TradeProductQueryResponse> {
    let (resp, _) = self
      .call::<TradeProductQueryResponse>("alipay.trade.product.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.price.create` — create a subscription price.
  pub async fn trade_price_create(&self, biz: Value) -> Result<TradePriceCreateResponse> {
    validate_json_fields(&biz, &["unit_amount"])?;
    let (resp, _) = self
      .call::<TradePriceCreateResponse>("alipay.trade.price.create", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.price.query` — query a subscription price.
  pub async fn trade_price_query(&self, biz: Value) -> Result<TradePriceQueryResponse> {
    validate_json_fields(&biz, &["price_id"])?;
    let (resp, _) = self
      .call::<TradePriceQueryResponse>("alipay.trade.price.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.customer.create` — create a subscription customer.
  pub async fn trade_customer_create(&self, biz: Value) -> Result<TradeCustomerCreateResponse> {
    validate_json_fields(&biz, &["name"])?;
    let (resp, _) = self
      .call::<TradeCustomerCreateResponse>("alipay.trade.customer.create", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.subscription.create` — create a subscription.
  pub async fn trade_subscription_create(&self, biz: Value) -> Result<TradeSubscriptionResponse> {
    validate_json_fields(&biz, &["items", "customer_id"])?;
    let (resp, _) = self
      .call::<TradeSubscriptionResponse>("alipay.trade.subscription.create", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.subscription.modify` — modify a subscription.
  pub async fn trade_subscription_modify(&self, biz: Value) -> Result<TradeSubscriptionResponse> {
    validate_json_fields(&biz, &["subscription_id"])?;
    let (resp, _) = self
      .call::<TradeSubscriptionResponse>("alipay.trade.subscription.modify", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.subscription.query` — query subscriptions of a customer.
  pub async fn trade_subscription_query(&self, biz: Value) -> Result<TradeSubscriptionQueryResponse> {
    validate_json_fields(&biz, &["customer_id"])?;
    let (resp, _) = self
      .call::<TradeSubscriptionQueryResponse>("alipay.trade.subscription.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Industry invoice (支付开票)
  // ------------------------------------------------------------------

  /// `alipay.commerce.ec.industryinvoice.invoiceapply.create` — create an
  /// industry invoice application (blue or red invoice).
  pub async fn industry_invoice_apply_create(
    &self,
    biz: Value,
  ) -> Result<IndustryInvoiceApplyCreateResponse> {
    validate_json_fields(
      &biz,
      &[
        "outer_apply_id",
        "invoice_type",
        "invoice_kind",
        "tax_no",
        "trade_list",
        "buyer_name",
        "show_seller_bank_info",
      ],
    )?;
    let product_id = json_str(&biz, "product_id");
    let product_code = json_str(&biz, "product_code");
    if product_id.is_some() == product_code.is_some() {
      return Err(Error::invalid_param(
        "product_id and product_code must choose one",
      ));
    }
    if json_str(&biz, "invoice_type").as_deref() == Some("RED") {
      if json_str(&biz, "invoice_red_reason").is_none() {
        return Err(Error::invalid_param(
          "invoice_red_reason is required when invoice_type is RED",
        ));
      }
      if json_str(&biz, "related_blue_invoice_no").is_none() {
        return Err(Error::invalid_param(
          "related_blue_invoice_no is required when invoice_type is RED",
        ));
      }
    }
    let (resp, _) = self
      .call::<IndustryInvoiceApplyCreateResponse>(
        "alipay.commerce.ec.industryinvoice.invoiceapply.create",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.commerce.ec.industryinvoice.invoiceapply.query` — query an
  /// industry invoice application.
  pub async fn industry_invoice_apply_query(&self, biz: Value) -> Result<IndustryInvoiceApplyQueryResponse> {
    validate_json_fields(&biz, &["tax_no", "product_id"])?;
    let apply_id = json_str(&biz, "invoice_apply_id");
    let outer_apply_id = json_str(&biz, "outer_apply_id");
    if apply_id.is_some() == outer_apply_id.is_some() {
      return Err(Error::invalid_param(
        "invoice_apply_id and outer_apply_id must choose one",
      ));
    }
    let (resp, _) = self
      .call::<IndustryInvoiceApplyQueryResponse>(
        "alipay.commerce.ec.industryinvoice.invoiceapply.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.commerce.ec.industryinvoice.company.query` — query the invoice
  /// products enabled for an enterprise by tax number.
  pub async fn industry_invoice_company_query(
    &self,
    biz: Value,
  ) -> Result<IndustryInvoiceCompanyQueryResponse> {
    validate_json_fields(&biz, &["tax_no"])?;
    let (resp, _) = self
      .call::<IndustryInvoiceCompanyQueryResponse>(
        "alipay.commerce.ec.industryinvoice.company.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.commerce.ec.industryinvoice.invoiceapply.retry` — retry a failed
  /// invoice application.
  pub async fn industry_invoice_apply_retry(&self, biz: Value) -> Result<IndustryInvoiceApplyRetryResponse> {
    validate_json_fields(&biz, &["invoice_apply_id", "product_id", "tax_no"])?;
    let (resp, _) = self
      .call::<IndustryInvoiceApplyRetryResponse>(
        "alipay.commerce.ec.industryinvoice.invoiceapply.retry",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Marketing (营销): cash campaigns, cards, QR code, voucher consult
  // ------------------------------------------------------------------

  /// `alipay.open.app.qrcode.create` — generate a mini-program promotion QR
  /// code.
  pub async fn open_app_qrcode_create(&self, biz: Value) -> Result<OpenAppQrcodeCreateResponse> {
    validate_json_fields(&biz, &["url_param", "query_param", "describe"])?;
    let (resp, _) = self
      .call::<OpenAppQrcodeCreateResponse>("alipay.open.app.qrcode.create", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.campaign.cash.create` — create a cash red packet
  /// campaign.
  pub async fn marketing_campaign_cash_create(
    &self,
    biz: Value,
  ) -> Result<MarketingCampaignCashCreateResponse> {
    validate_json_fields(
      &biz,
      &[
        "coupon_name",
        "prize_type",
        "total_money",
        "total_num",
        "prize_msg",
        "start_time",
        "end_time",
        "merchant_link",
      ],
    )?;
    let (resp, _) = self
      .call::<MarketingCampaignCashCreateResponse>(
        "alipay.marketing.campaign.cash.create",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.campaign.cash.trigger` — trigger a cash red packet
  /// campaign for a user.
  pub async fn marketing_campaign_cash_trigger(
    &self,
    biz: Value,
  ) -> Result<MarketingCampaignCashTriggerResponse> {
    validate_json_fields(
      &biz,
      &["user_id", "crowd_no", "login_id", "order_price", "out_biz_no"],
    )?;
    let (resp, _) = self
      .call::<MarketingCampaignCashTriggerResponse>(
        "alipay.marketing.campaign.cash.trigger",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.campaign.cash.status.modify` — modify a cash campaign
  /// status.
  pub async fn marketing_campaign_cash_status_modify(
    &self,
    biz: Value,
  ) -> Result<MarketingCampaignCashStatusModifyResponse> {
    validate_json_fields(&biz, &["crowd_no", "camp_status"])?;
    let (resp, _) = self
      .call::<MarketingCampaignCashStatusModifyResponse>(
        "alipay.marketing.campaign.cash.status.modify",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.campaign.cash.list.query` — list cash campaigns.
  pub async fn marketing_campaign_cash_list_query(
    &self,
    biz: Value,
  ) -> Result<MarketingCampaignCashListQueryResponse> {
    validate_json_fields(&biz, &["camp_status", "page_size", "page_index"])?;
    let (resp, _) = self
      .call::<MarketingCampaignCashListQueryResponse>(
        "alipay.marketing.campaign.cash.list.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.campaign.cash.detail.query` — query cash campaign
  /// details.
  pub async fn marketing_campaign_cash_detail_query(
    &self,
    biz: Value,
  ) -> Result<MarketingCampaignCashDetailQueryResponse> {
    let (resp, _) = self
      .call::<MarketingCampaignCashDetailQueryResponse>(
        "alipay.marketing.campaign.cash.detail.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.campaign.order.voucher.consult` — consult available
  /// vouchers for an order.
  pub async fn marketing_campaign_order_voucher_consult(
    &self,
    biz: Value,
  ) -> Result<MarketingCampaignOrderVoucherConsultResponse> {
    let (resp, _) = self
      .call::<MarketingCampaignOrderVoucherConsultResponse>(
        "alipay.marketing.campaign.order.voucher.consult",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.card.template.create` — create a marketing card
  /// template.
  pub async fn marketing_card_template_create(&self, biz: Value) -> Result<MarketingCardTemplateResponse> {
    validate_json_fields(&biz, &["request_id", "template_style_info"])?;
    let (resp, _) = self
      .call::<MarketingCardTemplateResponse>("alipay.marketing.card.template.create", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.card.template.modify` — modify a marketing card
  /// template.
  pub async fn marketing_card_template_modify(&self, biz: Value) -> Result<MarketingCardTemplateResponse> {
    validate_json_fields(&biz, &["request_id", "template_id", "template_style_info"])?;
    let (resp, _) = self
      .call::<MarketingCardTemplateResponse>("alipay.marketing.card.template.modify", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.card.template.query` — query a marketing card template.
  pub async fn marketing_card_template_query(
    &self,
    biz: Value,
  ) -> Result<MarketingCardTemplateQueryResponse> {
    validate_json_fields(&biz, &["template_id"])?;
    let (resp, _) = self
      .call::<MarketingCardTemplateQueryResponse>(
        "alipay.marketing.card.template.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.card.update` — update a user's marketing card.
  pub async fn marketing_card_update(&self, biz: Value) -> Result<MarketingCardUpdateResponse> {
    validate_json_fields(
      &biz,
      &["target_card_no", "target_card_no_type", "occur_time", "card_info"],
    )?;
    let (resp, _) = self
      .call::<MarketingCardUpdateResponse>("alipay.marketing.card.update", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.card.query` — query a user's marketing card.
  pub async fn marketing_card_query(&self, biz: Value) -> Result<MarketingCardQueryResponse> {
    validate_json_fields(&biz, &["target_card_no", "target_card_no_type"])?;
    let (resp, _) = self
      .call::<MarketingCardQueryResponse>("alipay.marketing.card.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.card.delete` — delete a user's marketing card.
  pub async fn marketing_card_delete(&self, biz: Value) -> Result<MarketingCardDeleteResponse> {
    validate_json_fields(
      &biz,
      &[
        "out_serial_no",
        "target_card_no",
        "target_card_no_type",
        "reason_code",
      ],
    )?;
    let (resp, _) = self
      .call::<MarketingCardDeleteResponse>("alipay.marketing.card.delete", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Voucher activities, order vouchers & activity delivery (支付券 / 商家券 / 推广计划)
  // ------------------------------------------------------------------

  /// `alipay.marketing.material.image.upload` — upload a marketing image
  /// resource as `multipart/form-data`.
  ///
  /// The public gateway parameters are signed together with `file_key`, then
  /// sent in the query string; the multipart body carries the `file_key`
  /// field and the `file_content` binary part.
  pub async fn marketing_material_image_upload(
    &self,
    file_key: &str,
    file_name: &str,
    file_content: &[u8],
  ) -> Result<MarketingMaterialImageUploadResponse> {
    if file_key.trim().is_empty() {
      return Err(Error::invalid_param("file_key must not be empty"));
    }
    if file_name.trim().is_empty() {
      return Err(Error::invalid_param("file_name must not be empty"));
    }
    if file_content.is_empty() {
      return Err(Error::invalid_param("file_content must not be empty"));
    }
    let mut signed = BTreeMap::new();
    signed.insert("file_key".to_string(), file_key.to_string());
    let params = build_v2_params(
      &self.config,
      "alipay.marketing.material.image.upload",
      None,
      &signed,
    )?;
    let boundary = format!("rspay{}", random_nonce());
    let mut body = Vec::new();
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(b"Content-Disposition: form-data; name=\"file_key\"\r\n\r\n");
    body.extend_from_slice(file_key.as_bytes());
    body.extend_from_slice(b"\r\n");
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(
      format!("Content-Disposition: form-data; name=\"file_content\"; filename=\"{file_name}\"\r\n")
        .as_bytes(),
    );
    body.extend_from_slice(b"Content-Type: application/octet-stream\r\n\r\n");
    body.extend_from_slice(file_content);
    body.extend_from_slice(b"\r\n");
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());

    let separator = if self.config.gateway.contains('?') {
      '&'
    } else {
      '?'
    };
    let url = format!("{}{separator}{}", self.config.gateway, encode_url_params(&params));
    let request = HttpRequest::post(url)
      .header(
        "content-type",
        format!("multipart/form-data; boundary={boundary}"),
      )
      .header("accept", "application/json")
      .body(body);
    let response = self.http.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "alipay gateway returned HTTP {}: {}",
        response.status,
        truncate(&response.text(), 512)
      )));
    }
    let text = response.text();
    let value = self.parse_response(&text, "alipay_marketing_material_image_upload_response")?;
    Ok(serde_json::from_value(value)?)
  }

  /// `alipay.marketing.activity.voucher.create` — create a payment voucher
  /// activity.
  pub async fn marketing_activity_voucher_create(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityVoucherCreateResponse> {
    validate_json_fields(
      &biz,
      &[
        "out_biz_no",
        "activity_base_info",
        "voucher_send_mode_info",
        "voucher_deduct_info",
        "merchant_access_mode",
        "voucher_available_scope_info",
        "voucher_use_rule_info",
        "voucher_customer_guide_info",
        "voucher_display_pattern_info",
        "voucher_budget_supply_info",
      ],
    )?;
    let (resp, _) = self
      .call::<MarketingActivityVoucherCreateResponse>(
        "alipay.marketing.activity.voucher.create",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.voucher.publish` — publish a payment voucher
  /// activity.
  pub async fn marketing_activity_voucher_publish(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityVoucherPublishResponse> {
    validate_json_fields(&biz, &["activity_id", "out_biz_no", "merchant_access_mode"])?;
    let (resp, _) = self
      .call::<MarketingActivityVoucherPublishResponse>(
        "alipay.marketing.activity.voucher.publish",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.voucher.query` — query a payment voucher
  /// activity.
  pub async fn marketing_activity_voucher_query(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityVoucherQueryResponse> {
    validate_json_fields(&biz, &["activity_id", "merchant_access_mode"])?;
    let (resp, _) = self
      .call::<MarketingActivityVoucherQueryResponse>(
        "alipay.marketing.activity.voucher.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.voucher.modify` — modify a payment voucher
  /// activity.
  pub async fn marketing_activity_voucher_modify(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityVoucherModifyResponse> {
    validate_json_fields(
      &biz,
      &["out_biz_no", "merchant_access_mode", "activity_base_info"],
    )?;
    let (resp, _) = self
      .call::<MarketingActivityVoucherModifyResponse>(
        "alipay.marketing.activity.voucher.modify",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.voucher.append` — add voucher quantity to a
  /// payment voucher activity.
  pub async fn marketing_activity_voucher_append(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityVoucherPublishResponse> {
    validate_json_fields(
      &biz,
      &[
        "activity_id",
        "voucher_quantity",
        "out_biz_no",
        "merchant_access_mode",
      ],
    )?;
    let (resp, _) = self
      .call::<MarketingActivityVoucherPublishResponse>(
        "alipay.marketing.activity.voucher.append",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.voucher.stop` — stop a payment voucher
  /// activity.
  pub async fn marketing_activity_voucher_stop(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityVoucherStopResponse> {
    validate_json_fields(&biz, &["activity_id", "out_biz_no", "merchant_access_mode"])?;
    let (resp, _) = self
      .call::<MarketingActivityVoucherStopResponse>(
        "alipay.marketing.activity.voucher.stop",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.ordervoucher.create` — create an order voucher
  /// activity.
  pub async fn marketing_activity_order_voucher_create(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherCreateResponse> {
    validate_json_fields(
      &biz,
      &[
        "out_biz_no",
        "activity_base_info",
        "merchant_access_mode",
        "voucher_send_mode_info",
        "voucher_deduct_info",
        "voucher_available_scope_info",
        "voucher_use_rule_info",
        "voucher_customer_guide_info",
        "voucher_display_pattern_info",
      ],
    )?;
    let (resp, _) = self
      .call::<MarketingActivityOrderVoucherCreateResponse>(
        "alipay.marketing.activity.ordervoucher.create",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.ordervoucher.codedeposit` — deposit voucher
  /// codes into an order voucher activity.
  pub async fn marketing_activity_order_voucher_code_deposit(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherCodeDepositResponse> {
    validate_json_fields(
      &biz,
      &[
        "out_biz_no",
        "activity_id",
        "merchant_access_mode",
        "voucher_codes",
      ],
    )?;
    let (resp, _) = self
      .call::<MarketingActivityOrderVoucherCodeDepositResponse>(
        "alipay.marketing.activity.ordervoucher.codedeposit",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.ordervoucher.modify` — modify an order voucher
  /// activity.
  pub async fn marketing_activity_order_voucher_modify(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherModifyResponse> {
    validate_json_fields(
      &biz,
      &[
        "out_biz_no",
        "activity_id",
        "merchant_access_mode",
        "activity_base_info",
      ],
    )?;
    let (resp, _) = self
      .call::<MarketingActivityOrderVoucherModifyResponse>(
        "alipay.marketing.activity.ordervoucher.modify",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.ordervoucher.stop` — stop an order voucher
  /// activity.
  pub async fn marketing_activity_order_voucher_stop(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherStopResponse> {
    validate_json_fields(&biz, &["out_biz_no", "activity_id", "merchant_access_mode"])?;
    let (resp, _) = self
      .call::<MarketingActivityOrderVoucherStopResponse>(
        "alipay.marketing.activity.ordervoucher.stop",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.ordervoucher.append` — add voucher quantity to
  /// an order voucher activity.
  pub async fn marketing_activity_order_voucher_append(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherAppendResponse> {
    validate_json_fields(
      &biz,
      &[
        "out_biz_no",
        "activity_id",
        "merchant_access_mode",
        "voucher_quantity",
      ],
    )?;
    let (resp, _) = self
      .call::<MarketingActivityOrderVoucherAppendResponse>(
        "alipay.marketing.activity.ordervoucher.append",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.ordervoucher.use` — mark an order voucher code
  /// as used.
  pub async fn marketing_activity_order_voucher_use(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherUseResponse> {
    validate_json_fields(
      &biz,
      &[
        "biz_dt",
        "activity_id",
        "voucher_code",
        "trade_channel",
        "total_fee",
        "out_biz_no",
      ],
    )?;
    let (resp, _) = self
      .call::<MarketingActivityOrderVoucherUseResponse>(
        "alipay.marketing.activity.ordervoucher.use",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.ordervoucher.refund` — refund an order voucher
  /// code.
  pub async fn marketing_activity_order_voucher_refund(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherRefundResponse> {
    validate_json_fields(&biz, &["biz_dt", "activity_id", "voucher_code", "out_biz_no"])?;
    let (resp, _) = self
      .call::<MarketingActivityOrderVoucherRefundResponse>(
        "alipay.marketing.activity.ordervoucher.refund",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.ordervoucher.query` — query an order voucher
  /// activity.
  pub async fn marketing_activity_order_voucher_query(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherQueryResponse> {
    validate_json_fields(&biz, &["activity_id", "merchant_access_mode"])?;
    let (resp, _) = self
      .call::<MarketingActivityOrderVoucherQueryResponse>(
        "alipay.marketing.activity.ordervoucher.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.ordervoucher.codecount` — count the voucher
  /// codes in an order voucher activity.
  pub async fn marketing_activity_order_voucher_code_count(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherCodeCountResponse> {
    validate_json_fields(&biz, &["activity_id", "merchant_access_mode"])?;
    let (resp, _) = self
      .call::<MarketingActivityOrderVoucherCodeCountResponse>(
        "alipay.marketing.activity.ordervoucher.codecount",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.batchquery` — list activities matching the
  /// given filters.
  pub async fn marketing_activity_batch_query(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityBatchQueryResponse> {
    validate_json_fields(&biz, &["page_num", "page_size", "merchant_access_mode"])?;
    let (resp, _) = self
      .call::<MarketingActivityBatchQueryResponse>(
        "alipay.marketing.activity.batchquery",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.consult` — consult whether a user can receive
  /// activities.
  pub async fn marketing_activity_consult(&self, biz: Value) -> Result<MarketingActivityConsultResponse> {
    validate_json_fields(&biz, &["consult_activity_info_list", "merchant_access_mode"])?;
    let (resp, _) = self
      .call::<MarketingActivityConsultResponse>("alipay.marketing.activity.consult", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.query` — query activity details.
  pub async fn marketing_activity_query(&self, biz: Value) -> Result<MarketingActivityQueryResponse> {
    validate_json_fields(&biz, &["activity_id", "merchant_access_mode"])?;
    let (resp, _) = self
      .call::<MarketingActivityQueryResponse>("alipay.marketing.activity.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.merchant.batchquery` — list merchants
  /// available to an activity.
  pub async fn marketing_activity_query_merchant_batch_query(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityQueryMerchantBatchQueryResponse> {
    validate_json_fields(&biz, &["activity_id", "page_num", "page_size"])?;
    let (resp, _) = self
      .call::<MarketingActivityQueryMerchantBatchQueryResponse>(
        "alipay.marketing.activity.merchant.batchquery",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.app.batchquery` — list mini programs available
  /// to an activity.
  pub async fn marketing_activity_query_app_batch_query(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityQueryAppBatchQueryResponse> {
    validate_json_fields(
      &biz,
      &["activity_id", "page_num", "page_size", "merchant_access_mode"],
    )?;
    let (resp, _) = self
      .call::<MarketingActivityQueryAppBatchQueryResponse>(
        "alipay.marketing.activity.app.batchquery",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.shop.batchquery` — list shops available to an
  /// activity.
  pub async fn marketing_activity_query_shop_batch_query(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityQueryShopBatchQueryResponse> {
    validate_json_fields(&biz, &["activity_id", "page_num", "page_size"])?;
    let (resp, _) = self
      .call::<MarketingActivityQueryShopBatchQueryResponse>(
        "alipay.marketing.activity.shop.batchquery",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.goods.batchquery` — list goods available to an
  /// activity.
  pub async fn marketing_activity_query_goods_batch_query(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityQueryGoodsBatchQueryResponse> {
    validate_json_fields(&biz, &["activity_id", "page_num", "page_size"])?;
    let (resp, _) = self
      .call::<MarketingActivityQueryGoodsBatchQueryResponse>(
        "alipay.marketing.activity.goods.batchquery",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.user.batchqueryvoucher` — list a user's
  /// vouchers.
  pub async fn marketing_activity_query_user_batch_query_voucher(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityQueryUserBatchQueryVoucherResponse> {
    validate_json_fields(&biz, &["merchant_access_mode", "page_num", "page_size"])?;
    let (resp, _) = self
      .call::<MarketingActivityQueryUserBatchQueryVoucherResponse>(
        "alipay.marketing.activity.user.batchqueryvoucher",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.user.queryvoucher` — query a user's voucher
  /// detail.
  pub async fn marketing_activity_query_user_query_voucher(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityQueryUserQueryVoucherResponse> {
    let (resp, _) = self
      .call::<MarketingActivityQueryUserQueryVoucherResponse>(
        "alipay.marketing.activity.user.queryvoucher",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.delivery.create` — create an activity delivery
  /// plan.
  pub async fn marketing_activity_delivery_create(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityDeliveryCreateResponse> {
    validate_json_fields(
      &biz,
      &[
        "delivery_booth_code",
        "out_biz_no",
        "delivery_base_info",
        "delivery_play_config",
        "delivery_target_rule",
        "merchant_access_mode",
      ],
    )?;
    let (resp, _) = self
      .call::<MarketingActivityDeliveryCreateResponse>(
        "alipay.marketing.activity.delivery.create",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.delivery.query` — query an activity delivery
  /// plan.
  pub async fn marketing_activity_delivery_query(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityDeliveryQueryResponse> {
    validate_json_fields(&biz, &["delivery_id", "merchant_access_mode"])?;
    let (resp, _) = self
      .call::<MarketingActivityDeliveryQueryResponse>(
        "alipay.marketing.activity.delivery.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.delivery.stop` — stop an activity delivery
  /// plan.
  pub async fn marketing_activity_delivery_stop(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityDeliveryStopResponse> {
    validate_json_fields(&biz, &["delivery_id", "out_biz_no", "merchant_access_mode"])?;
    let (resp, _) = self
      .call::<MarketingActivityDeliveryStopResponse>(
        "alipay.marketing.activity.delivery.stop",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.activity.delivery.changed` — report a delivery plan
  /// status change.
  ///
  /// This API returns the literal body `success` on success rather than a JSON
  /// response node, so it returns `true` when the gateway body contains
  /// `success`.
  pub async fn marketing_activity_delivery_changed(&self, biz: Value) -> Result<bool> {
    validate_json_fields(
      &biz,
      &[
        "event_time",
        "delivery_id",
        "delivery_status",
        "delivery_booth_code",
      ],
    )?;
    if biz.get("delivery_error_msg").is_none_or(Value::is_null) {
      return Err(Error::invalid_param("delivery_error_msg must not be empty"));
    }
    let params = self.build_params(
      "alipay.marketing.activity.delivery.changed",
      Some(&biz),
      &BTreeMap::new(),
    )?;
    let body = encode_url_params(&params);
    let request = HttpRequest::post(&self.config.gateway)
      .header("content-type", "application/x-www-form-urlencoded;charset=utf-8")
      .header("accept", "application/json")
      .body(body.into_bytes());
    let response = self.http.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "alipay gateway returned HTTP {}: {}",
        response.status,
        truncate(&response.text(), 512)
      )));
    }
    Ok(response.text().contains("success"))
  }

  // ------------------------------------------------------------------
  // Legacy MAPI customs (报关 / 报关查询)
  // ------------------------------------------------------------------

  /// `alipay.acquire.customs` — declare customs for a cross-border trade using
  /// the legacy MAPI gateway.
  ///
  /// The legacy endpoint signs flat form parameters with RSA (SHA-1) and
  /// returns an XML document; the raw response body is returned.
  pub async fn acquire_customs(&self, biz: &AcquireCustomsBiz) -> Result<Vec<u8>> {
    validate_acquire_customs(biz)?;
    let mut form = acquire_customs_form(biz);
    form.insert("service".to_string(), "alipay.acquire.customs".to_string());
    self.post_mapi_customs(form).await
  }

  /// `alipay.overseas.acquire.customs.query` — query customs declarations
  /// through the legacy MAPI gateway.
  ///
  /// Returns the raw XML response body.
  pub async fn acquire_customs_query(&self, biz: &AcquireCustomsQueryBiz) -> Result<Vec<u8>> {
    if biz.partner.trim().is_empty() {
      return Err(Error::invalid_param("partner must not be empty"));
    }
    if biz.out_request_nos.trim().is_empty() {
      return Err(Error::invalid_param("out_request_nos must not be empty"));
    }
    let mut form = acquire_customs_query_form(biz);
    form.insert(
      "service".to_string(),
      "alipay.overseas.acquire.customs.query".to_string(),
    );
    self.post_mapi_customs(form).await
  }

  async fn post_mapi_customs(&self, mut form: BTreeMap<String, String>) -> Result<Vec<u8>> {
    form.insert("_input_charset".to_string(), "utf-8".to_string());
    form.remove("sign_type");
    form.remove("sign");
    let sign = sign_params(&self.config.signer, SignType::Rsa, &form)?;
    form.insert("sign_type".to_string(), SignType::Rsa.as_str().to_string());
    form.insert("sign".to_string(), sign);
    let body = encode_url_params(&form);
    let request = HttpRequest::post(&self.config.mapi_gateway)
      .header("content-type", "application/x-www-form-urlencoded;charset=utf-8")
      .body(body.into_bytes());
    let response = self.http.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "alipay MAPI gateway returned HTTP {}: {}",
        response.status,
        truncate(&response.text(), 512)
      )));
    }
    Ok(response.body)
  }

  // ------------------------------------------------------------------
  // Member / user (会员 / 用户授权 / 协议)
  // ------------------------------------------------------------------

  /// `alipay.system.oauth.token` — exchange an authorization `code` or
  /// `refresh_token` for an access token.
  ///
  /// `grant_type` must be `authorization_code` or `refresh_token`; exactly one
  /// of `code` / `refresh_token` is required.
  pub async fn system_oauth_token(&self, biz: Value) -> Result<SystemOauthTokenResponse> {
    validate_json_fields(&biz, &["grant_type"])?;
    let code = json_str(&biz, "code");
    let refresh_token = json_str(&biz, "refresh_token");
    if code.is_none() && refresh_token.is_none() {
      return Err(Error::invalid_param(
        "code and refresh_token are not allowed to be null at the same time",
      ));
    }
    // OAuth token parameters are top-level gateway parameters, not biz_content.
    let mut overrides = BTreeMap::new();
    overrides.insert("notify_url".to_string(), String::new());
    overrides.insert("return_url".to_string(), String::new());
    for key in ["grant_type", "code", "refresh_token"] {
      if let Some(value) = json_str(&biz, key) {
        overrides.insert(key.to_string(), value);
      }
    }
    let (value, _) = self
      .execute(
        "alipay.system.oauth.token",
        None,
        &overrides,
        "alipay_system_oauth_token_response",
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `alipay.open.auth.userauth.relationship.query` — query a user's
  /// authorization relationship.
  pub async fn user_auth_relationship_query(&self, biz: Value) -> Result<UserAuthRelationshipQueryResponse> {
    validate_json_fields(&biz, &["scopes"])?;
    let (resp, _) = self
      .call::<UserAuthRelationshipQueryResponse>(
        "alipay.open.auth.userauth.relationship.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.user.deloauth.detail.query` — query de-authorization details.
  pub async fn user_del_oauth_detail_query(&self, biz: Value) -> Result<UserDelOAuthDetailQueryResponse> {
    validate_json_fields(&biz, &["date", "limit", "offset"])?;
    let (resp, _) = self
      .call::<UserDelOAuthDetailQueryResponse>("alipay.user.deloauth.detail.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.user.info.share` — query the authorized Alipay member profile.
  ///
  /// `auth_token` is the user access token obtained from
  /// [`Self::system_oauth_token`].
  pub async fn user_info_share(&self, auth_token: &str) -> Result<UserInfoShareResponse> {
    if auth_token.trim().is_empty() {
      return Err(Error::invalid_param("auth_token must not be empty"));
    }
    let mut overrides = BTreeMap::new();
    overrides.insert("auth_token".to_string(), auth_token.to_string());
    let (value, _) = self
      .execute(
        "alipay.user.info.share",
        None,
        &overrides,
        "alipay_user_info_share_response",
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `alipay.user.info.auth` — build the user login authorization URL.
  ///
  /// Alipay returns an HTML redirect/JS page for this API rather than JSON; the
  /// raw response body is returned.
  pub async fn user_info_auth(&self, biz: Value) -> Result<Vec<u8>> {
    validate_json_fields(&biz, &["scopes", "state"])?;
    let params = self.build_params("alipay.user.info.auth", Some(&biz), &BTreeMap::new())?;
    let body = encode_url_params(&params);
    let request = HttpRequest::post(&self.config.gateway)
      .header("content-type", "application/x-www-form-urlencoded;charset=utf-8")
      .body(body.into_bytes());
    let response = self.http.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "alipay gateway returned HTTP {}: {}",
        response.status,
        truncate(&response.text(), 512)
      )));
    }
    Ok(response.body)
  }

  /// `alipay.user.certify.open.initialize` — initialize an identity
  /// certification session.
  pub async fn user_certify_open_init(&self, biz: Value) -> Result<UserCertifyOpenInitResponse> {
    validate_json_fields(
      &biz,
      &["outer_order_no", "biz_code", "identity_param", "merchant_config"],
    )?;
    let (resp, _) = self
      .call::<UserCertifyOpenInitResponse>("alipay.user.certify.open.initialize", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.user.certify.open.certify` — build the certification redirect URL
  /// for a `certify_id`.
  pub fn user_certify_open_certify(&self, biz: &Value) -> Result<String> {
    validate_json_fields(biz, &["certify_id"])?;
    let mut overrides = BTreeMap::new();
    overrides.insert("notify_url".to_string(), String::new());
    overrides.insert("return_url".to_string(), String::new());
    build_redirect_url_with(&self.config, "alipay.user.certify.open.certify", biz, &overrides)
  }

  /// `alipay.user.certify.open.query` — query an identity certification result.
  pub async fn user_certify_open_query(&self, biz: Value) -> Result<UserCertifyOpenQueryResponse> {
    validate_json_fields(&biz, &["certify_id"])?;
    let (resp, _) = self
      .call::<UserCertifyOpenQueryResponse>("alipay.user.certify.open.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.user.agreement.page.sign` — build the signed parameter string for
  /// a personal agreement signing page.
  pub fn user_agreement_page_sign(&self, biz: &Value) -> Result<String> {
    validate_json_fields(biz, &["personal_product_code"])?;
    let params = self.build_params("alipay.user.agreement.page.sign", Some(biz), &BTreeMap::new())?;
    Ok(encode_url_params(&params))
  }

  /// `alipay.user.agreement.page.sign` — build the `alipays://` link that opens
  /// the agreement signing page inside the Alipay app (PC-to-QR-code flow).
  pub fn user_agreement_page_sign_qrcode(&self, biz: &Value) -> Result<String> {
    validate_json_fields(biz, &["personal_product_code", "access_params"])?;
    let params = self.build_params("alipay.user.agreement.page.sign", Some(biz), &BTreeMap::new())?;
    let encoded = encode_url_params(&params);
    Ok(format!(
      "alipays://platformapi/startapp?appId=60000157&appClearTop=false&startMultApp=YES&sign_params={encoded}"
    ))
  }

  /// `alipay.user.agreement.page.sign` — build the `alipays://` link that opens
  /// the agreement signing page inside the Alipay app (deprecated alias of
  /// [`Self::user_agreement_page_sign_qrcode`], kept for gopay compatibility).
  pub fn user_agreement_page_sign_in_app(&self, biz: &Value) -> Result<String> {
    self.user_agreement_page_sign_qrcode(biz)
  }

  /// `alipay.user.agreement.unsign` — terminate a personal agreement.
  pub async fn user_agreement_page_unsign(&self, biz: Value) -> Result<UserAgreementUnsignResponse> {
    let (resp, _) = self
      .call::<UserAgreementUnsignResponse>("alipay.user.agreement.unsign", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.user.agreement.query` — query a personal agreement.
  pub async fn user_agreement_query(&self, biz: Value) -> Result<UserAgreementQueryResponse> {
    let (resp, _) = self
      .call::<UserAgreementQueryResponse>("alipay.user.agreement.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.user.agreement.executionplan.modify` — modify the execution plan
  /// of a periodic deduction agreement.
  pub async fn user_agreement_executionplan_modify(
    &self,
    biz: Value,
  ) -> Result<UserAgreementExecutionplanModifyResponse> {
    validate_json_fields(&biz, &["agreement_no", "deduct_time"])?;
    let (resp, _) = self
      .call::<UserAgreementExecutionplanModifyResponse>(
        "alipay.user.agreement.executionplan.modify",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.user.agreement.transfer` — transfer an agreement to the periodic
  /// deduction product.
  pub async fn user_agreement_transfer(&self, biz: Value) -> Result<UserAgreementTransferResponse> {
    validate_json_fields(
      &biz,
      &["agreement_no", "target_product_code", "period_rule_params"],
    )?;
    let (resp, _) = self
      .call::<UserAgreementTransferResponse>("alipay.user.agreement.transfer", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.user.twostage.common.use` — two-stage common use API (e.g. campus
  /// identity).
  pub async fn user_twostage_common_use(&self, biz: Value) -> Result<UserTwostageCommonUseResponse> {
    validate_json_fields(&biz, &["dynamic_id", "sence_no", "pay_pid"])?;
    let (resp, _) = self
      .call::<UserTwostageCommonUseResponse>("alipay.user.twostage.common.use", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.user.auth.zhimaorg.identity.apply` — apply for Zhima organization
  /// identity authorization.
  pub async fn user_auth_zhimaorg_identity_apply(
    &self,
    biz: Value,
  ) -> Result<UserAuthZhimaorgIdentityApplyResponse> {
    validate_json_fields(&biz, &["cert_type", "cert_no", "name"])?;
    let (resp, _) = self
      .call::<UserAuthZhimaorgIdentityApplyResponse>(
        "alipay.user.auth.zhimaorg.identity.apply",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.user.charity.recordexist.query` — query whether a charity donation
  /// record exists.
  pub async fn user_charity_recordexist_query(
    &self,
    biz: Value,
  ) -> Result<UserCharityRecordexistQueryResponse> {
    validate_json_fields(&biz, &["partner_id", "user_id"])?;
    let (resp, _) = self
      .call::<UserCharityRecordexistQueryResponse>(
        "alipay.user.charity.recordexist.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.user.alipaypoint.send` — send Alipay points to a user.
  pub async fn user_alipaypoint_send(&self, biz: Value) -> Result<UserAlipaypointSendResponse> {
    validate_json_fields(&biz, &["budget_code", "partner_biz_no", "point_amount"])?;
    let (resp, _) = self
      .call::<UserAlipaypointSendResponse>("alipay.user.alipaypoint.send", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `koubei.member.data.isv.create` — create an ISV member data record.
  pub async fn member_data_isv_create(&self, biz: Value) -> Result<MemberDataIsvCreateResponse> {
    validate_json_fields(
      &biz,
      &[
        "member_card_id",
        "member_source",
        "member_status",
        "gmt_merber_card_create",
        "parter_id",
      ],
    )?;
    let (resp, _) = self
      .call::<MemberDataIsvCreateResponse>("koubei.member.data.isv.create", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.user.family.archive.query` — query a family archive.
  pub async fn user_family_archive_query(&self, biz: Value) -> Result<UserFamilyArchiveQueryResponse> {
    validate_json_fields(&biz, &["archive_token"])?;
    let (resp, _) = self
      .call::<UserFamilyArchiveQueryResponse>("alipay.user.family.archive.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.user.family.archive.initialize` — initialize a family archive.
  pub async fn user_family_archive_initialize(
    &self,
    biz: Value,
  ) -> Result<UserFamilyArchiveInitializeResponse> {
    validate_json_fields(&biz, &["out_biz_no", "template_id", "redirect_uri"])?;
    let (resp, _) = self
      .call::<UserFamilyArchiveInitializeResponse>(
        "alipay.user.family.archive.initialize",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.user.certdoc.certverify.preconsult` — pre-consult certificate
  /// verification.
  pub async fn user_certdoc_certverify_preconsult(
    &self,
    biz: Value,
  ) -> Result<UserCertdocCertverifyPreconsultResponse> {
    validate_json_fields(&biz, &["user_name", "cert_type", "cert_no"])?;
    let (resp, _) = self
      .call::<UserCertdocCertverifyPreconsultResponse>(
        "alipay.user.certdoc.certverify.preconsult",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.user.certdoc.certverify.consult` — consult certificate
  /// verification result.
  pub async fn user_certdoc_certverify_consult(
    &self,
    biz: Value,
    auth_token: Option<&str>,
  ) -> Result<UserCertdocCertverifyConsultResponse> {
    let mut overrides = BTreeMap::new();
    if let Some(token) = auth_token.filter(|value| !value.trim().is_empty()) {
      overrides.insert("auth_token".to_string(), token.to_string());
    }
    let (resp, _) = self
      .call::<UserCertdocCertverifyConsultResponse>(
        "alipay.user.certdoc.certverify.consult",
        &biz,
        &overrides,
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.user.family.share.zmgo.initialize` — initialize a Zhima Go family
  /// share.
  pub async fn user_family_share_zmgo_initialize(
    &self,
    biz: Value,
  ) -> Result<UserFamilyShareZmgoInitializeResponse> {
    validate_json_fields(&biz, &["user_id", "scene_id", "template_id", "out_request_no"])?;
    let (resp, _) = self
      .call::<UserFamilyShareZmgoInitializeResponse>(
        "alipay.user.family.share.zmgo.initialize",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.user.dtbank.qrcodedata.query` — query bank QR code promotion data.
  pub async fn user_dtbank_qrcodedata_query(&self, biz: Value) -> Result<UserDtbankQrcodedataQueryResponse> {
    validate_json_fields(&biz, &["data_date", "qrcode_id", "qrcode_out_id"])?;
    let (resp, _) = self
      .call::<UserDtbankQrcodedataQueryResponse>(
        "alipay.user.dtbank.qrcodedata.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.user.alipaypoint.budgetlib.query` — query an Alipay point budget
  /// library.
  pub async fn user_alipaypoint_budgetlib_query(
    &self,
    biz: Value,
  ) -> Result<UserAlipaypointBudgetlibQueryResponse> {
    validate_json_fields(&biz, &["budget_code"])?;
    let (resp, _) = self
      .call::<UserAlipaypointBudgetlibQueryResponse>(
        "alipay.user.alipaypoint.budgetlib.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Zhima credit (芝麻信用)
  // ------------------------------------------------------------------

  /// `zhima.credit.score.get` — query a user's Zhima credit score.
  pub async fn zhima_credit_score_get(&self, biz: Value) -> Result<ZhimaCreditScoreGetResponse> {
    validate_json_fields(&biz, &["transaction_id"])?;
    let (resp, _) = self
      .call::<ZhimaCreditScoreGetResponse>("zhima.credit.score.get", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.ep.scene.rating.initialize` — initialize an enterprise
  /// credit scene rating.
  pub async fn zhima_credit_ep_scene_rating_initialize(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditEpSceneRatingInitializeResponse> {
    validate_json_fields(&biz, &["credit_category", "out_order_no", "user_id"])?;
    let (resp, _) = self
      .call::<ZhimaCreditEpSceneRatingInitializeResponse>(
        "zhima.credit.ep.scene.rating.initialize",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.ep.scene.fulfillment.sync` — sync enterprise credit scene
  /// fulfillment.
  pub async fn zhima_credit_ep_scene_fulfillment_sync(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditEpSceneFulfillmentSyncResponse> {
    validate_json_fields(
      &biz,
      &["credit_order_no", "out_order_no", "biz_time", "biz_ext_param"],
    )?;
    let (resp, _) = self
      .call::<ZhimaCreditEpSceneFulfillmentSyncResponse>(
        "zhima.credit.ep.scene.fulfillment.sync",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.ep.scene.agreement.use` — use an enterprise credit scene
  /// agreement.
  pub async fn zhima_credit_ep_scene_agreement_use(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditEpSceneAgreementResponse> {
    validate_json_fields(
      &biz,
      &["rating_order_no", "out_order_no", "biz_time", "provision_code"],
    )?;
    let (resp, _) = self
      .call::<ZhimaCreditEpSceneAgreementResponse>(
        "zhima.credit.ep.scene.agreement.use",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.ep.scene.agreement.cancel` — cancel an enterprise credit
  /// scene agreement.
  pub async fn zhima_credit_ep_scene_agreement_cancel(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditEpSceneAgreementResponse> {
    validate_json_fields(&biz, &["credit_order_no", "out_order_no", "biz_time"])?;
    let (resp, _) = self
      .call::<ZhimaCreditEpSceneAgreementResponse>(
        "zhima.credit.ep.scene.agreement.cancel",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.ep.scene.fulfillmentlist.sync` — sync a list of enterprise
  /// credit scene fulfillments.
  pub async fn zhima_credit_ep_scene_fulfillmentlist_sync(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditEpSceneFulfillmentListSyncResponse> {
    validate_json_fields(&biz, &["credit_order_no", "fulfillment_info_list"])?;
    let (resp, _) = self
      .call::<ZhimaCreditEpSceneFulfillmentListSyncResponse>(
        "zhima.credit.ep.scene.fulfillmentlist.sync",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.pe.zmgo.cumulation.sync` — sync Zhima Go cumulation data.
  pub async fn zhima_credit_pe_zmgo_cumulation_sync(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPeZmgoCumulationSyncResponse> {
    validate_json_fields(
      &biz,
      &[
        "agreement_no",
        "user_id",
        "partner_id",
        "out_biz_no",
        "biz_time",
        "request_from",
        "biz_action",
        "cumulate_data_type",
      ],
    )?;
    let (resp, _) = self
      .call::<ZhimaCreditPeZmgoCumulationSyncResponse>(
        "zhima.credit.pe.zmgo.cumulation.sync",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.merchant.zmgo.cumulate.sync` — sync merchant Zhima Go cumulation
  /// data.
  pub async fn zhima_merchant_zmgo_cumulate_sync(
    &self,
    biz: Value,
  ) -> Result<ZhimaMerchantZmgoCumulateSyncResponse> {
    validate_json_fields(
      &biz,
      &[
        "agreement_id",
        "user_id",
        "provider_pid",
        "out_biz_no",
        "biz_time",
        "biz_action",
        "sub_biz_action",
        "data_type",
      ],
    )?;
    let (resp, _) = self
      .call::<ZhimaMerchantZmgoCumulateSyncResponse>(
        "zhima.merchant.zmgo.cumulate.sync",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.merchant.zmgo.cumulate.query` — query merchant Zhima Go cumulation
  /// data.
  pub async fn zhima_merchant_zmgo_cumulate_query(
    &self,
    biz: Value,
  ) -> Result<ZhimaMerchantZmgoCumulateQueryResponse> {
    validate_json_fields(&biz, &["agreement_id", "user_id", "provider_pid"])?;
    let (resp, _) = self
      .call::<ZhimaMerchantZmgoCumulateQueryResponse>(
        "zhima.merchant.zmgo.cumulate.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.merchant.zmgo.template.create` — create a Zhima Go template.
  pub async fn zhima_merchant_zmgo_template_create(
    &self,
    biz: Value,
  ) -> Result<ZhimaMerchantZmgoTemplateCreateResponse> {
    validate_json_fields(
      &biz,
      &["basic_config", "right_config", "open_config", "settlement_config"],
    )?;
    let (resp, _) = self
      .call::<ZhimaMerchantZmgoTemplateCreateResponse>(
        "zhima.merchant.zmgo.template.create",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.merchant.zmgo.template.query` — query a Zhima Go template.
  pub async fn zhima_merchant_zmgo_template_query(
    &self,
    biz: Value,
  ) -> Result<ZhimaMerchantZmgoTemplateQueryResponse> {
    validate_json_fields(&biz, &["template_no", "partner_id"])?;
    let (resp, _) = self
      .call::<ZhimaMerchantZmgoTemplateQueryResponse>(
        "zhima.merchant.zmgo.template.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.pe.zmgo.settle.apply` — apply for Zhima Go settlement.
  pub async fn zhima_credit_pe_zmgo_settle_apply(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPeZmgoSettleApplyResponse> {
    validate_json_fields(
      &biz,
      &[
        "agreement_id",
        "partner_id",
        "out_request_no",
        "withhold_plan_no",
        "pay_amount",
      ],
    )?;
    let (resp, _) = self
      .call::<ZhimaCreditPeZmgoSettleApplyResponse>(
        "zhima.credit.pe.zmgo.settle.apply",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.pe.zmgo.bizopt.close` — close a Zhima Go business option.
  pub async fn zhima_credit_pe_zmgo_bizopt_close(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPeZmgoBizoptCloseResponse> {
    validate_json_fields(
      &biz,
      &["alipay_user_id", "partner_id", "out_request_no", "template_id"],
    )?;
    let (resp, _) = self
      .call::<ZhimaCreditPeZmgoBizoptCloseResponse>(
        "zhima.credit.pe.zmgo.bizopt.close",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.pe.zmgo.settle.refund` — refund a Zhima Go settlement.
  pub async fn zhima_credit_pe_zmgo_settle_refund(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPeZmgoSettleRefundResponse> {
    validate_json_fields(
      &biz,
      &[
        "agreement_id",
        "partner_id",
        "alipay_user_id",
        "refund_amount",
        "out_request_no",
      ],
    )?;
    let (resp, _) = self
      .call::<ZhimaCreditPeZmgoSettleRefundResponse>(
        "zhima.credit.pe.zmgo.settle.refund",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.pe.zmgo.preorder.create` — create a Zhima Go preorder.
  pub async fn zhima_credit_pe_zmgo_preorder_create(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPeZmgoPreorderCreateResponse> {
    validate_json_fields(&biz, &["partner_id", "template_id", "out_request_no", "biz_time"])?;
    let (resp, _) = self
      .call::<ZhimaCreditPeZmgoPreorderCreateResponse>(
        "zhima.credit.pe.zmgo.preorder.create",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.pe.zmgo.sign.apply` — build the signed parameter string for
  /// the Zhima Go signing page.
  pub fn zhima_credit_pe_zmgo_sign_apply(&self, biz: &Value) -> Result<String> {
    validate_json_fields(biz, &["partner_id", "template_id", "out_request_no"])?;
    let params = self.build_params("zhima.credit.pe.zmgo.sign.apply", Some(biz), &BTreeMap::new())?;
    Ok(encode_url_params(&params))
  }

  /// `zhima.credit.pe.zmgo.agreement.unsign` — terminate a Zhima Go agreement.
  pub async fn zhima_credit_pe_zmgo_agreement_unsign(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPeZmgoAgreementUnsignResponse> {
    validate_json_fields(&biz, &["partner_id", "agreement_id"])?;
    let (resp, _) = self
      .call::<ZhimaCreditPeZmgoAgreementUnsignResponse>(
        "zhima.credit.pe.zmgo.agreement.unsign",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.pe.zmgo.agreement.query` — query a Zhima Go agreement.
  pub async fn zhima_credit_pe_zmgo_agreement_query(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPeZmgoAgreementQueryResponse> {
    validate_json_fields(&biz, &["agreement_id", "alipay_user_id"])?;
    let (resp, _) = self
      .call::<ZhimaCreditPeZmgoAgreementQueryResponse>(
        "zhima.credit.pe.zmgo.agreement.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.pe.zmgo.settle.unfreeze` — unfreeze a Zhima Go settlement.
  pub async fn zhima_credit_pe_zmgo_settle_unfreeze(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPeZmgoSettleUnfreezeResponse> {
    validate_json_fields(
      &biz,
      &[
        "agreement_id",
        "out_request_no",
        "unfreeze_amount",
        "biz_time",
        "alipay_user_id",
      ],
    )?;
    let (resp, _) = self
      .call::<ZhimaCreditPeZmgoSettleUnfreezeResponse>(
        "zhima.credit.pe.zmgo.settle.unfreeze",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.pe.zmgo.paysign.apply` — apply for Zhima Go paysign.
  pub async fn zhima_credit_pe_zmgo_paysign_apply(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPeZmgoPaysignApplyResponse> {
    validate_json_fields(
      &biz,
      &[
        "alipay_user_id",
        "partner_id",
        "template_id",
        "merchant_app_id",
        "out_request_no",
        "biz_time",
        "timeout_express",
      ],
    )?;
    let (resp, _) = self
      .call::<ZhimaCreditPeZmgoPaysignApplyResponse>(
        "zhima.credit.pe.zmgo.paysign.apply",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.pe.zmgo.paysign.confirm` — confirm Zhima Go paysign.
  pub async fn zhima_credit_pe_zmgo_paysign_confirm(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPeZmgoPaysignConfirmResponse> {
    validate_json_fields(
      &biz,
      &[
        "alipay_user_id",
        "partner_id",
        "merchant_app_id",
        "zmgo_opt_no",
        "biz_type",
      ],
    )?;
    let (resp, _) = self
      .call::<ZhimaCreditPeZmgoPaysignConfirmResponse>(
        "zhima.credit.pe.zmgo.paysign.confirm",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.payafteruse.creditagreement.sign` — build the signed
  /// parameter string for the pay-after-use credit agreement signing page.
  pub fn zhima_credit_pay_after_use_agreement_sign(&self, biz: &Value) -> Result<String> {
    validate_json_fields(biz, &["out_agreement_no", "zm_service_id"])?;
    let params = self.build_params(
      "zhima.credit.payafteruse.creditagreement.sign",
      Some(biz),
      &BTreeMap::new(),
    )?;
    Ok(encode_url_params(&params))
  }

  /// `zhima.credit.payafteruse.creditagreement.query` — query a pay-after-use
  /// credit agreement.
  pub async fn zhima_credit_pay_after_use_agreement_query(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPayAfterUseAgreementQueryResponse> {
    let (resp, _) = self
      .call::<ZhimaCreditPayAfterUseAgreementQueryResponse>(
        "zhima.credit.payafteruse.creditagreement.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.payafteruse.creditbizorder.order` — create a pay-after-use
  /// credit order.
  pub async fn zhima_credit_pay_after_use_credit_biz_order(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPayAfterUseCreditBizOrderResponse> {
    validate_json_fields(&biz, &["out_order_no", "credit_agreement_id", "subject"])?;
    let (resp, _) = self
      .call::<ZhimaCreditPayAfterUseCreditBizOrderResponse>(
        "zhima.credit.payafteruse.creditbizorder.order",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.payafteruse.creditbizorder.query` — query a pay-after-use
  /// credit order.
  pub async fn zhima_credit_pay_after_use_credit_biz_order_query(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPayAfterUseCreditBizOrderQueryResponse> {
    let (resp, _) = self
      .call::<ZhimaCreditPayAfterUseCreditBizOrderQueryResponse>(
        "zhima.credit.payafteruse.creditbizorder.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.credit.payafteruse.creditbizorder.finish` — finish a pay-after-use
  /// credit order.
  pub async fn zhima_credit_pay_after_use_credit_biz_order_finish(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPayAfterUseCreditBizOrderFinishResponse> {
    validate_json_fields(&biz, &["out_request_no", "credit_biz_order_id"])?;
    let (resp, _) = self
      .call::<ZhimaCreditPayAfterUseCreditBizOrderFinishResponse>(
        "zhima.credit.payafteruse.creditbizorder.finish",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.customer.jobworth.adapter.query` — query job-worth adapter score.
  pub async fn zhima_customer_jobworth_adapter_query(
    &self,
    biz: Value,
  ) -> Result<ZhimaCustomerJobworthAdapterQueryResponse> {
    let (resp, _) = self
      .call::<ZhimaCustomerJobworthAdapterQueryResponse>(
        "zhima.customer.jobworth.adapter.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.customer.jobworth.scene.use` — report external channel job-worth
  /// data.
  pub async fn zhima_customer_jobworth_scene_use(
    &self,
    biz: Value,
  ) -> Result<ZhimaCustomerJobworthSceneUseResponse> {
    let (resp, _) = self
      .call::<ZhimaCustomerJobworthSceneUseResponse>(
        "zhima.customer.jobworth.scene.use",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.customer.jobworth.authentication.query` — query job-worth identity
  /// authentication.
  pub async fn zhima_customer_jobworth_auth_query(
    &self,
    biz: Value,
  ) -> Result<ZhimaCustomerJobworthAuthQueryResponse> {
    validate_json_fields(
      &biz,
      &[
        "conn_key",
        "once_token",
        "query_type",
        "identity_type",
        "service_id",
      ],
    )?;
    let (resp, _) = self
      .call::<ZhimaCustomerJobworthAuthQueryResponse>(
        "zhima.customer.jobworth.authentication.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zhima.customer.jobworth.authentication.preconsult` — pre-consult
  /// job-worth identity authentication.
  pub async fn zhima_customer_jobworth_auth_preconsult(
    &self,
    biz: Value,
  ) -> Result<ZhimaCustomerJobworthAuthPreConsultResponse> {
    validate_json_fields(
      &biz,
      &[
        "out_agreement_no",
        "once_token",
        "identity_type",
        "query_type",
        "zm_service_id",
      ],
    )?;
    let (resp, _) = self
      .call::<ZhimaCustomerJobworthAuthPreConsultResponse>(
        "zhima.customer.jobworth.authentication.preconsult",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Third-party app auth (ISV 应用授权) & certificate download
  // ------------------------------------------------------------------

  /// `alipay.open.auth.token.app` — exchange an authorization `code` or
  /// `refresh_token` for an `app_auth_token`.
  pub async fn open_auth_token_app(&self, biz: Value) -> Result<OpenAuthTokenAppResponse> {
    validate_json_fields(&biz, &["grant_type"])?;
    let code = json_str(&biz, "code");
    let refresh_token = json_str(&biz, "refresh_token");
    if code.is_none() && refresh_token.is_none() {
      return Err(Error::invalid_param(
        "code and refresh_token are not allowed to be null at the same time",
      ));
    }
    let (resp, _) = self
      .call::<OpenAuthTokenAppResponse>("alipay.open.auth.token.app", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.open.auth.token.app.query` — query the authorization info of an
  /// `app_auth_token`.
  pub async fn open_auth_token_app_query(&self, biz: Value) -> Result<OpenAuthTokenAppQueryResponse> {
    validate_json_fields(&biz, &["app_auth_token"])?;
    let mut overrides = BTreeMap::new();
    if let Some(token) = json_str(&biz, "app_auth_token") {
      overrides.insert("app_auth_token".to_string(), token);
    }
    let (resp, _) = self
      .call::<OpenAuthTokenAppQueryResponse>("alipay.open.auth.token.app.query", &biz, &overrides)
      .await?;
    Ok(resp)
  }

  /// `alipay.open.auth.appauth.invite.create` — ISV invites a merchant to
  /// authorize the app.
  pub async fn open_auth_token_app_invite_create(
    &self,
    biz: Value,
  ) -> Result<OpenAuthTokenAppInviteCreateResponse> {
    validate_json_fields(&biz, &["auth_app_id"])?;
    let (resp, _) = self
      .call::<OpenAuthTokenAppInviteCreateResponse>(
        "alipay.open.auth.appauth.invite.create",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.open.app.alipaycert.download` — download an Alipay public
  /// certificate.
  pub async fn public_cert_download(&self, alipay_cert_sn: &str) -> Result<PublicCertDownloadResponse> {
    if alipay_cert_sn.trim().is_empty() {
      return Err(Error::invalid_param("alipay_cert_sn must not be empty"));
    }
    let biz = json!({ "alipay_cert_sn": alipay_cert_sn });
    let (resp, _) = self
      .call::<PublicCertDownloadResponse>("alipay.open.app.alipaycert.download", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Royalty relation & settlement (分账关系 / 结算)
  // ------------------------------------------------------------------

  /// `alipay.trade.royalty.relation.bind` — bind royalty receivers.
  pub async fn trade_relation_bind(&self, biz: Value) -> Result<TradeRelationResponse> {
    validate_json_fields(&biz, &["receiver_list", "out_request_no"])?;
    let (resp, _) = self
      .call::<TradeRelationResponse>("alipay.trade.royalty.relation.bind", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.royalty.relation.unbind` — unbind royalty receivers.
  pub async fn trade_relation_unbind(&self, biz: Value) -> Result<TradeRelationResponse> {
    validate_json_fields(&biz, &["receiver_list", "out_request_no"])?;
    let (resp, _) = self
      .call::<TradeRelationResponse>("alipay.trade.royalty.relation.unbind", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.royalty.relation.batchquery` — query bound royalty
  /// receivers.
  pub async fn trade_relation_batch_query(&self, biz: Value) -> Result<TradeRelationBatchQueryResponse> {
    validate_json_fields(&biz, &["out_request_no"])?;
    let (resp, _) = self
      .call::<TradeRelationBatchQueryResponse>(
        "alipay.trade.royalty.relation.batchquery",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.settle.confirm` — confirm settlement of a trade.
  pub async fn trade_settle_confirm(&self, biz: Value) -> Result<TradeSettleConfirmResponse> {
    validate_json_fields(&biz, &["out_request_no", "trade_no"])?;
    let (resp, _) = self
      .call::<TradeSettleConfirmResponse>("alipay.trade.settle.confirm", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.order.onsettle.query` — query the unsettled amount of a
  /// trade.
  pub async fn trade_order_onsettle_query(&self, biz: Value) -> Result<TradeOrderOnSettleQueryResponse> {
    validate_json_fields(&biz, &["trade_no"])?;
    let (resp, _) = self
      .call::<TradeOrderOnSettleQueryResponse>("alipay.trade.order.onsettle.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.royalty.rate.query` — query the maximum royalty ratio.
  pub async fn trade_royalty_rate_query(&self, biz: Value) -> Result<TradeRoyaltyRateQueryResponse> {
    validate_json_fields(&biz, &["out_request_no"])?;
    let (resp, _) = self
      .call::<TradeRoyaltyRateQueryResponse>("alipay.trade.royalty.rate.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Risk & marketing consult
  // ------------------------------------------------------------------

  /// `alipay.security.risk.customerrisk.send` — send a customer risk event.
  pub async fn security_customer_risk_send(&self, biz: Value) -> Result<SecurityCustomerRiskSendResponse> {
    validate_json_fields(&biz, &["process_code", "trade_no"])?;
    let (resp, _) = self
      .call::<SecurityCustomerRiskSendResponse>(
        "alipay.security.risk.customerrisk.send",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.pay.app.marketing.consult` — consult app payment marketing info.
  pub async fn pay_app_marketing_consult(&self, biz: Value) -> Result<PayAppMarketingConsultResponse> {
    validate_json_fields(&biz, &["biz_scene", "total_amount", "product_code"])?;
    let (resp, _) = self
      .call::<PayAppMarketingConsultResponse>("alipay.pay.app.marketing.consult", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.merchant.item.file.upload` — upload a merchant item file.
  ///
  /// This method accepts the pre-built `biz_content` JSON (e.g. `file_type`,
  /// `file_content`); callers usually construct the request with
  /// [`Self::execute`] for multipart uploads.
  pub async fn merchant_item_file_upload(&self, biz: Value) -> Result<MerchantItemFileUploadResponse> {
    let (resp, _) = self
      .call::<MerchantItemFileUploadResponse>("alipay.merchant.item.file.upload", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.data.dataservice.bill.downloadurl.query` — apply for a daily bill
  /// and return its temporary download URL.
  pub async fn bill_download_url_query(
    &self,
    biz: &BillDownloadUrlQueryBiz,
  ) -> Result<BillDownloadUrlQueryResponse> {
    if biz.bill_type.trim().is_empty() {
      return Err(Error::invalid_param("bill_type must not be empty"));
    }
    if biz.bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    let value = serde_json::to_value(biz)?;
    let (resp, _) = self
      .call::<BillDownloadUrlQueryResponse>(
        "alipay.data.dataservice.bill.downloadurl.query",
        &value,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// Alias of [`Self::bill_download_url_query`] matching gopay's
  /// `DataBillDownloadUrlQuery` name.
  pub async fn data_bill_download_url_query(
    &self,
    biz: &BillDownloadUrlQueryBiz,
  ) -> Result<BillDownloadUrlQueryResponse> {
    self.bill_download_url_query(biz).await
  }

  /// Download a bill file from the URL returned by [`Self::bill_download_url_query`].
  ///
  /// Alipay bill URLs are pre-signed and must be fetched without request signing.
  pub async fn download_bill(&self, download_url: &str) -> Result<Vec<u8>> {
    download_bill_file(&self.http, download_url).await
  }

  // ------------------------------------------------------------------
  // Face verification / certification / liveness (人脸核身 / 活体检测)
  // ------------------------------------------------------------------

  /// `datadigital.fincloud.generalsaas.face.verification.initialize` — initialize
  /// face verification.
  pub async fn face_verification_initialize(&self, biz: Value) -> Result<FaceVerificationInitializeResponse> {
    validate_json_fields(
      &biz,
      &[
        "outer_order_no",
        "biz_code",
        "identity_type",
        "cert_type",
        "cert_name",
        "cert_no",
      ],
    )?;
    let (resp, _) = self
      .call::<FaceVerificationInitializeResponse>(
        "datadigital.fincloud.generalsaas.face.verification.initialize",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `datadigital.fincloud.generalsaas.face.verification.query` — query face
  /// verification result.
  pub async fn face_verification_query(&self, biz: Value) -> Result<FaceVerificationQueryResponse> {
    validate_json_fields(&biz, &["certify_id"])?;
    let (resp, _) = self
      .call::<FaceVerificationQueryResponse>(
        "datadigital.fincloud.generalsaas.face.verification.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `datadigital.fincloud.generalsaas.face.certify.initialize` — initialize
  /// H5 face certification.
  pub async fn face_certify_initialize(&self, biz: Value) -> Result<FaceCertifyInitializeResponse> {
    validate_json_fields(&biz, &["outer_order_no", "identity_param", "merchant_config"])?;
    let (resp, _) = self
      .call::<FaceCertifyInitializeResponse>(
        "datadigital.fincloud.generalsaas.face.certify.initialize",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `datadigital.fincloud.generalsaas.face.certify.verify` — start H5 face
  /// certification.
  pub async fn face_certify_verify(&self, biz: Value) -> Result<FaceCertifyVerifyResponse> {
    validate_json_fields(&biz, &["certify_id"])?;
    let (resp, _) = self
      .call::<FaceCertifyVerifyResponse>(
        "datadigital.fincloud.generalsaas.face.certify.verify",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `datadigital.fincloud.generalsaas.face.certify.query` — query H5 face
  /// certification record.
  pub async fn face_certify_query(&self, biz: Value) -> Result<FaceCertifyQueryResponse> {
    validate_json_fields(&biz, &["certify_id"])?;
    let (resp, _) = self
      .call::<FaceCertifyQueryResponse>(
        "datadigital.fincloud.generalsaas.face.certify.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `datadigital.fincloud.generalsaas.face.source.certify` — server-side face
  /// certification.
  pub async fn face_source_certify(&self, biz: Value) -> Result<FaceSourceCertifyResponse> {
    validate_json_fields(&biz, &["outer_biz_no", "cert_type", "cert_no", "cert_name"])?;
    let (resp, _) = self
      .call::<FaceSourceCertifyResponse>(
        "datadigital.fincloud.generalsaas.face.source.certify",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `datadigital.fincloud.generalsaas.face.check.initialize` — initialize
  /// liveness detection.
  pub async fn face_check_initialize(&self, biz: Value) -> Result<FaceCheckInitializeResponse> {
    validate_json_fields(&biz, &["outer_order_no", "biz_code"])?;
    let (resp, _) = self
      .call::<FaceCheckInitializeResponse>(
        "datadigital.fincloud.generalsaas.face.check.initialize",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `datadigital.fincloud.generalsaas.face.check.query` — query liveness
  /// detection result.
  pub async fn face_check_query(&self, biz: Value) -> Result<FaceCheckQueryResponse> {
    validate_json_fields(&biz, &["certify_id"])?;
    let (resp, _) = self
      .call::<FaceCheckQueryResponse>(
        "datadigital.fincloud.generalsaas.face.check.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // OCR (文字识别)
  // ------------------------------------------------------------------

  /// `datadigital.fincloud.generalsaas.ocr.server.detect` — server-side OCR.
  pub async fn ocr_server_detect(&self, biz: Value) -> Result<OcrServerDetectResponse> {
    validate_json_fields(&biz, &["ocr_type", "outer_order_no"])?;
    let (resp, _) = self
      .call::<OcrServerDetectResponse>(
        "datadigital.fincloud.generalsaas.ocr.server.detect",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `datadigital.fincloud.generalsaas.ocr.mobile.initialize` — initialize
  /// App-side OCR.
  pub async fn ocr_mobile_initialize(&self, biz: Value) -> Result<OcrMobileInitializeResponse> {
    validate_json_fields(&biz, &["outer_order_no", "biz_code"])?;
    let (resp, _) = self
      .call::<OcrMobileInitializeResponse>(
        "datadigital.fincloud.generalsaas.ocr.mobile.initialize",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `datadigital.fincloud.generalsaas.ocr.common.detect` — general OCR.
  pub async fn ocr_common_detect(&self, biz: Value) -> Result<OcrCommonDetectResponse> {
    validate_json_fields(&biz, &["ocr_type", "outer_order_no", "file_content"])?;
    let (resp, _) = self
      .call::<OcrCommonDetectResponse>(
        "datadigital.fincloud.generalsaas.ocr.common.detect",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Smilepay (刷脸支付)
  // ------------------------------------------------------------------

  /// `zoloz.authentication.smilepay.initialize` — initialize smile-to-pay.
  pub async fn zoloz_authentication_smilepay_initialize(
    &self,
    biz: Value,
  ) -> Result<ZolozAuthenticationSmilepayInitializeResponse> {
    let (resp, _) = self
      .call::<ZolozAuthenticationSmilepayInitializeResponse>(
        "zoloz.authentication.smilepay.initialize",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `zoloz.authentication.customer.ftoken.query` — query smile-to-pay result.
  pub async fn zoloz_authentication_customer_ftoken_query(
    &self,
    biz: Value,
  ) -> Result<ZolozAuthenticationCustomerFtokenQueryResponse> {
    validate_json_fields(&biz, &["ftoken", "biz_type"])?;
    let (resp, _) = self
      .call::<ZolozAuthenticationCustomerFtokenQueryResponse>(
        "zoloz.authentication.customer.ftoken.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Data: balance, account logs & e-receipts (数据 / 余额 / 账务明细 / 电子回单)
  // ------------------------------------------------------------------

  /// `alipay.data.bill.balance.query` — query the merchant account balance.
  pub async fn data_bill_balance_query(&self, biz: Value) -> Result<DataBillBalanceQueryResponse> {
    let (resp, _) = self
      .call::<DataBillBalanceQueryResponse>("alipay.data.bill.balance.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.data.bill.accountlog.query` — query merchant account log entries.
  pub async fn data_bill_account_log_query(&self, biz: Value) -> Result<DataBillAccountLogQueryResponse> {
    let (resp, _) = self
      .call::<DataBillAccountLogQueryResponse>("alipay.data.bill.accountlog.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.data.bill.ereceipt.apply` — apply for an electronic receipt.
  pub async fn data_bill_ereceipt_apply(&self, biz: Value) -> Result<DataBillEreceiptApplyResponse> {
    validate_json_fields(&biz, &["type", "key"])?;
    let (resp, _) = self
      .call::<DataBillEreceiptApplyResponse>("alipay.data.bill.ereceipt.apply", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.data.bill.ereceipt.query` — query an electronic receipt.
  pub async fn data_bill_ereceipt_query(&self, biz: Value) -> Result<DataBillEreceiptQueryResponse> {
    validate_json_fields(&biz, &["file_id"])?;
    let (resp, _) = self
      .call::<DataBillEreceiptQueryResponse>("alipay.data.bill.ereceipt.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Ad (广告投放 / 转化 / 推广页 / 任务广告)
  // ------------------------------------------------------------------

  /// `alipay.data.dataservice.ad.conversion.upload` — upload ad conversion
  /// data.
  pub async fn data_service_ad_conversion_upload(
    &self,
    biz: Value,
  ) -> Result<DataServiceAdConversionUploadResponse> {
    validate_json_fields(&biz, &["biz_token", "conversion_data_list"])?;
    let (resp, _) = self
      .call::<DataServiceAdConversionUploadResponse>(
        "alipay.data.dataservice.ad.conversion.upload",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.data.dataservice.ad.reportdata.query` — query ad delivery data.
  pub async fn data_service_ad_reportdata_query(
    &self,
    biz: Value,
  ) -> Result<DataServiceAdReportdataQueryResponse> {
    validate_json_fields(
      &biz,
      &[
        "biz_token",
        "alipay_pid",
        "query_type",
        "ad_level",
        "start_date",
        "end_date",
        "principal_tag",
      ],
    )?;
    let (resp, _) = self
      .call::<DataServiceAdReportdataQueryResponse>(
        "alipay.data.dataservice.ad.reportdata.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.data.dataservice.ad.promotepage.batchquery` — list self-built
  /// promote pages.
  pub async fn data_service_ad_promotepage_batchquery(
    &self,
    biz: Value,
  ) -> Result<DataServiceAdPromotepageBatchqueryResponse> {
    validate_json_fields(&biz, &["biz_token", "principal_tag", "page_no", "page_size"])?;
    let (resp, _) = self
      .call::<DataServiceAdPromotepageBatchqueryResponse>(
        "alipay.data.dataservice.ad.promotepage.batchquery",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.data.dataservice.ad.promotepage.download` — download promote page
  /// lead data.
  pub async fn data_service_ad_promotepage_download(
    &self,
    biz: Value,
  ) -> Result<DataServiceAdPromotepageDownloadResponse> {
    validate_json_fields(
      &biz,
      &[
        "start_date",
        "end_date",
        "page_no",
        "page_size",
        "biz_token",
        "principal_tag",
        "promote_page_id",
      ],
    )?;
    let (resp, _) = self
      .call::<DataServiceAdPromotepageDownloadResponse>(
        "alipay.data.dataservice.ad.promotepage.download",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.data.dataservice.xlight.task.query` — query task ad completion
  /// status.
  pub async fn data_service_xlight_task_query(
    &self,
    biz: Value,
  ) -> Result<DataServiceXlightTaskQueryResponse> {
    validate_json_fields(&biz, &["biz_id"])?;
    let (resp, _) = self
      .call::<DataServiceXlightTaskQueryResponse>(
        "alipay.data.dataservice.xlight.task.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Special fee rate (特殊费率申请)
  // ------------------------------------------------------------------

  /// `alipay.open.fee.adjust.apply` — apply for a special fee rate.
  ///
  /// Non-file fields are signed as top-level parameters and sent in the query
  /// string; file parts (e.g. `attachment`, `cert_pic`) are sent as
  /// `multipart/form-data`.
  pub async fn open_fee_adjust_apply(
    &self,
    fields: &BTreeMap<String, String>,
    files: &[AlipayUploadFile],
  ) -> Result<OpenFeeAdjustApplyResponse> {
    for key in ["account", "product_code", "application_fee"] {
      if fields.get(key).is_none_or(|value| value.trim().is_empty()) {
        return Err(Error::invalid_param(format!("{key} must not be empty")));
      }
    }
    let value = self
      .upload_v2_multipart("alipay.open.fee.adjust.apply", fields, files)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Risk: consumer complaints & risk recognition (风控 / 投诉)
  // ------------------------------------------------------------------

  /// `alipay.security.risk.complaint.process.finish` — finish processing
  /// consumer complaints.
  pub async fn security_risk_complaint_process_finish(
    &self,
    biz: Value,
  ) -> Result<SecurityRiskComplaintProcessFinishResponse> {
    validate_json_fields(&biz, &["id_list", "process_code"])?;
    let (resp, _) = self
      .call::<SecurityRiskComplaintProcessFinishResponse>(
        "alipay.security.risk.complaint.process.finish",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.security.risk.complaint.file.upload` — upload a complaint
  /// attachment image.
  pub async fn security_risk_complaint_file_upload(
    &self,
    file_name: &str,
    file_content: &[u8],
  ) -> Result<SecurityRiskComplaintFileUploadResponse> {
    if file_name.trim().is_empty() {
      return Err(Error::invalid_param("file_name must not be empty"));
    }
    if file_content.is_empty() {
      return Err(Error::invalid_param("file_content must not be empty"));
    }
    let files = [AlipayUploadFile::new(
      "file_content",
      file_name,
      file_content.to_vec(),
    )];
    let value = self
      .upload_v2_multipart(
        "alipay.security.risk.complaint.file.upload",
        &BTreeMap::new(),
        &files,
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `alipay.security.risk.complaint.info.query` — query consumer complaint
  /// details.
  pub async fn security_risk_complaint_info_query(
    &self,
    biz: Value,
  ) -> Result<SecurityRiskComplaintInfoQueryResponse> {
    validate_json_fields(&biz, &["complaint_ids"])?;
    let (resp, _) = self
      .call::<SecurityRiskComplaintInfoQueryResponse>(
        "alipay.security.risk.complaint.info.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.security.risk.complaint.info.batchquery` — list consumer
  /// complaints.
  pub async fn security_risk_complaint_info_batchquery(
    &self,
    biz: Value,
  ) -> Result<SecurityRiskComplaintInfoBatchqueryResponse> {
    let (resp, _) = self
      .call::<SecurityRiskComplaintInfoBatchqueryResponse>(
        "alipay.security.risk.complaint.info.batchquery",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.security.risk.marketing.awarding.query` — marketing risk check
  /// for awarding.
  pub async fn security_risk_marketing_awarding_query(
    &self,
    biz: Value,
  ) -> Result<SecurityRiskMarketingAwardingQueryResponse> {
    validate_risk_query_fields(&biz)?;
    let (resp, _) = self
      .call::<SecurityRiskMarketingAwardingQueryResponse>(
        "alipay.security.risk.marketing.awarding.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.security.risk.marketing.purchase.query` — marketing risk check
  /// for panic buying.
  pub async fn security_risk_marketing_purchase_query(
    &self,
    biz: Value,
  ) -> Result<SecurityRiskMarketingPurchaseQueryResponse> {
    validate_risk_query_fields(&biz)?;
    let (resp, _) = self
      .call::<SecurityRiskMarketingPurchaseQueryResponse>(
        "alipay.security.risk.marketing.purchase.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.security.risk.industry.scalper.query` — industry risk check for
  /// scalpers.
  pub async fn security_risk_industry_scalper_query(
    &self,
    biz: Value,
  ) -> Result<SecurityRiskIndustryScalperQueryResponse> {
    validate_risk_query_fields(&biz)?;
    let (resp, _) = self
      .call::<SecurityRiskIndustryScalperQueryResponse>(
        "alipay.security.risk.industry.scalper.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.security.risk.industry.farming.query` — industry risk check for
  /// brushing/farming.
  pub async fn security_risk_industry_farming_query(
    &self,
    biz: Value,
  ) -> Result<SecurityRiskIndustryFarmingQueryResponse> {
    validate_risk_query_fields(&biz)?;
    let (resp, _) = self
      .call::<SecurityRiskIndustryFarmingQueryResponse>(
        "alipay.security.risk.industry.farming.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.security.risk.industry.nsf.query` — industry risk check for
  /// pay-after-use defaults.
  pub async fn security_risk_industry_nsf_query(
    &self,
    biz: Value,
  ) -> Result<SecurityRiskIndustryNsfQueryResponse> {
    validate_risk_query_fields(&biz)?;
    let (resp, _) = self
      .call::<SecurityRiskIndustryNsfQueryResponse>(
        "alipay.security.risk.industry.nsf.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.security.risk.content.sync.detect` — synchronous content risk
  /// detection.
  pub async fn security_risk_content_sync_detect(
    &self,
    biz: Value,
  ) -> Result<SecurityRiskContentSyncDetectResponse> {
    validate_json_fields(
      &biz,
      &["request_id", "products", "channel", "content_type", "data_list"],
    )?;
    let (resp, _) = self
      .call::<SecurityRiskContentSyncDetectResponse>(
        "alipay.security.risk.content.sync.detect",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Commerce (交通 NFC / 航司电话订票 / 游戏营销权益)
  // ------------------------------------------------------------------

  /// `alipay.commerce.transport.nfccard.send` — sync an NFC card record.
  pub async fn commerce_transport_nfccard_send(
    &self,
    biz: Value,
  ) -> Result<CommerceTransportNfccardSendResponse> {
    validate_json_fields(&biz, &["issue_org_no", "card_no", "card_status"])?;
    let (resp, _) = self
      .call::<CommerceTransportNfccardSendResponse>(
        "alipay.commerce.transport.nfccard.send",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.commerce.air.callcenter.trade.apply` — apply for an airline
  /// call-center trade.
  pub async fn commerce_air_callcenter_trade_apply(
    &self,
    biz: Value,
  ) -> Result<CommerceAirCallcenterTradeApplyResponse> {
    validate_json_fields(
      &biz,
      &[
        "scene_code",
        "op_code",
        "channel",
        "target_id",
        "target_id_type",
        "trade_apply_params",
      ],
    )?;
    let (resp, _) = self
      .call::<CommerceAirCallcenterTradeApplyResponse>(
        "alipay.commerce.air.callcenter.trade.apply",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.commerce.operation.gamemarketing.benefit.apply` — apply for a
  /// game-marketing benefit.
  pub async fn commerce_benefit_apply(&self, biz: Value) -> Result<CommerceBenefitApplyResponse> {
    validate_json_fields(&biz, &["activity_code", "trade_no", "user_account", "platform"])?;
    let (resp, _) = self
      .call::<CommerceBenefitApplyResponse>(
        "alipay.commerce.operation.gamemarketing.benefit.apply",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.commerce.operation.gamemarketing.benefit.verify` — verify a
  /// game-marketing benefit.
  pub async fn commerce_benefit_verify(&self, biz: Value) -> Result<CommerceBenefitVerifyResponse> {
    validate_json_fields(
      &biz,
      &["activity_code", "voucher_code", "user_account", "trade_no"],
    )?;
    let (resp, _) = self
      .call::<CommerceBenefitVerifyResponse>(
        "alipay.commerce.operation.gamemarketing.benefit.verify",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Ant merchant shop (蚂蚁店铺)
  // ------------------------------------------------------------------

  /// `ant.merchant.expand.shop.modify` — modify an Ant merchant shop.
  pub async fn ant_merchant_shop_modify(&self, biz: Value) -> Result<AntMerchantShopModifyResponse> {
    let (resp, _) = self
      .call::<AntMerchantShopModifyResponse>("ant.merchant.expand.shop.modify", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `ant.merchant.expand.shop.create` — create an Ant merchant shop.
  pub async fn ant_merchant_shop_create(&self, biz: Value) -> Result<AntMerchantShopCreateResponse> {
    validate_json_fields(
      &biz,
      &[
        "business_address",
        "shop_category",
        "store_id",
        "shop_type",
        "ip_role_id",
        "shop_name",
      ],
    )?;
    let (resp, _) = self
      .call::<AntMerchantShopCreateResponse>("ant.merchant.expand.shop.create", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `ant.merchant.expand.shop.consult` — consult before creating an Ant
  /// merchant shop.
  pub async fn ant_merchant_shop_consult(&self, biz: Value) -> Result<AntMerchantShopConsultResponse> {
    validate_json_fields(
      &biz,
      &[
        "business_address",
        "shop_category",
        "store_id",
        "shop_type",
        "ip_role_id",
        "shop_name",
      ],
    )?;
    let (resp, _) = self
      .call::<AntMerchantShopConsultResponse>("ant.merchant.expand.shop.consult", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `ant.merchant.expand.order.query` — query a merchant applyment order.
  pub async fn ant_merchant_order_query(&self, biz: Value) -> Result<AntMerchantOrderQueryResponse> {
    validate_json_fields(&biz, &["order_id"])?;
    let (resp, _) = self
      .call::<AntMerchantOrderQueryResponse>("ant.merchant.expand.order.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `ant.merchant.expand.shop.query` — query an Ant merchant shop.
  pub async fn ant_merchant_shop_query(&self, biz: Value) -> Result<AntMerchantShopQueryResponse> {
    let (resp, _) = self
      .call::<AntMerchantShopQueryResponse>("ant.merchant.expand.shop.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `ant.merchant.expand.shop.page.query` — page through Ant merchant shops.
  pub async fn ant_merchant_shop_page_query(&self, biz: Value) -> Result<AntMerchantShopPageQueryResponse> {
    validate_json_fields(&biz, &["ip_role_id", "page_num", "page_size"])?;
    let (resp, _) = self
      .call::<AntMerchantShopPageQueryResponse>("ant.merchant.expand.shop.page.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `ant.merchant.expand.shop.close` — close an Ant merchant shop.
  pub async fn ant_merchant_shop_close(&self, biz: Value) -> Result<AntMerchantShopCloseResponse> {
    let (resp, _) = self
      .call::<AntMerchantShopCloseResponse>("ant.merchant.expand.shop.close", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `ant.merchant.expand.indirect.image.upload` — upload an indirect merchant
  /// image.
  pub async fn ant_merchant_expand_indirect_image_upload(
    &self,
    image_type: &str,
    file_name: &str,
    image_content: &[u8],
  ) -> Result<AntMerchantExpandIndirectImageUploadResponse> {
    if image_type.trim().is_empty() {
      return Err(Error::invalid_param("image_type must not be empty"));
    }
    if file_name.trim().is_empty() {
      return Err(Error::invalid_param("file_name must not be empty"));
    }
    if image_content.is_empty() {
      return Err(Error::invalid_param("image_content must not be empty"));
    }
    let mut fields = BTreeMap::new();
    fields.insert("image_type".to_string(), image_type.to_string());
    let files = [AlipayUploadFile::new(
      "image_content",
      file_name,
      image_content.to_vec(),
    )];
    let value = self
      .upload_v2_multipart("ant.merchant.expand.indirect.image.upload", &fields, &files)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `ant.merchant.expand.mcc.query` — query MCC information.
  pub async fn ant_merchant_expand_mcc_query(&self, biz: Value) -> Result<AntMerchantExpandMccQueryResponse> {
    let (resp, _) = self
      .call::<AntMerchantExpandMccQueryResponse>("ant.merchant.expand.mcc.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `ant.merchant.expand.shop.receiptaccount.save` — add a receipt account to
  /// a shop.
  pub async fn ant_merchant_expand_shop_receipt_account_save(
    &self,
    biz: Value,
  ) -> Result<AntMerchantExpandShopReceiptAccountSaveResponse> {
    validate_json_fields(&biz, &["shop_id", "receipt_account_id"])?;
    let (resp, _) = self
      .call::<AntMerchantExpandShopReceiptAccountSaveResponse>(
        "ant.merchant.expand.shop.receiptaccount.save",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Koubei (口碑) trade & ticket codes
  // ------------------------------------------------------------------

  /// `koubei.trade.order.aggregate.consult` — aggregate order consult.
  pub async fn koubei_trade_order_aggregate_consult(
    &self,
    biz: Value,
  ) -> Result<KoubeiTradeOrderAggregateConsultResponse> {
    validate_json_fields(&biz, &["shop_id", "total_amount"])?;
    let (resp, _) = self
      .call::<KoubeiTradeOrderAggregateConsultResponse>(
        "koubei.trade.order.aggregate.consult",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `koubei.trade.order.precreate` — precreate a koubei order.
  pub async fn koubei_trade_order_precreate(&self, biz: Value) -> Result<KoubeiTradeOrderPrecreateResponse> {
    validate_json_fields(&biz, &["request_id", "biz_type"])?;
    let (resp, _) = self
      .call::<KoubeiTradeOrderPrecreateResponse>("koubei.trade.order.precreate", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `koubei.trade.itemorder.buy` — buy koubei items.
  pub async fn koubei_trade_itemorder_buy(&self, biz: Value) -> Result<KoubeiTradeItemorderBuyResponse> {
    validate_json_fields(
      &biz,
      &[
        "out_order_no",
        "subject",
        "biz_product",
        "biz_scene",
        "shop_id",
        "buyer_id",
        "total_amount",
        "item_order_details",
      ],
    )?;
    let (resp, _) = self
      .call::<KoubeiTradeItemorderBuyResponse>("koubei.trade.itemorder.buy", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `koubei.trade.order.consult` — consult a koubei order.
  pub async fn koubei_trade_order_consult(&self, biz: Value) -> Result<KoubeiTradeOrderConsultResponse> {
    validate_json_fields(&biz, &["request_id", "user_id", "total_amount", "shop_id"])?;
    let (resp, _) = self
      .call::<KoubeiTradeOrderConsultResponse>("koubei.trade.order.consult", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `koubei.trade.itemorder.refund` — refund a koubei item order.
  pub async fn koubei_trade_itemorder_refund(
    &self,
    biz: Value,
  ) -> Result<KoubeiTradeItemorderRefundResponse> {
    validate_json_fields(&biz, &["order_no", "out_request_no", "refund_infos"])?;
    let (resp, _) = self
      .call::<KoubeiTradeItemorderRefundResponse>("koubei.trade.itemorder.refund", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `koubei.trade.itemorder.query` — query a koubei item order.
  pub async fn koubei_trade_itemorder_query(&self, biz: Value) -> Result<KoubeiTradeItemorderQueryResponse> {
    validate_json_fields(&biz, &["order_no"])?;
    let (resp, _) = self
      .call::<KoubeiTradeItemorderQueryResponse>("koubei.trade.itemorder.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `koubei.trade.ticket.ticketcode.send` — callback after ticket code send.
  pub async fn koubei_trade_ticket_ticketcode_send(
    &self,
    biz: Value,
  ) -> Result<KoubeiTradeTicketTicketcodeSendResponse> {
    validate_json_fields(
      &biz,
      &[
        "request_id",
        "isv_ma_list",
        "send_order_no",
        "send_token",
        "order_no",
      ],
    )?;
    let (resp, _) = self
      .call::<KoubeiTradeTicketTicketcodeSendResponse>(
        "koubei.trade.ticket.ticketcode.send",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `koubei.trade.ticket.ticketcode.delay` — extend a ticket code's validity.
  pub async fn koubei_trade_ticket_ticketcode_delay(
    &self,
    biz: Value,
  ) -> Result<KoubeiTradeTicketTicketcodeDelayResponse> {
    validate_json_fields(
      &biz,
      &["request_id", "end_date", "ticket_code", "code_type", "order_no"],
    )?;
    let (resp, _) = self
      .call::<KoubeiTradeTicketTicketcodeDelayResponse>(
        "koubei.trade.ticket.ticketcode.delay",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `koubei.trade.ticket.ticketcode.query` — query a ticket code.
  pub async fn koubei_trade_ticket_ticketcode_query(
    &self,
    biz: Value,
  ) -> Result<KoubeiTradeTicketTicketcodeQueryResponse> {
    validate_json_fields(&biz, &["ticket_code", "shop_id"])?;
    let (resp, _) = self
      .call::<KoubeiTradeTicketTicketcodeQueryResponse>(
        "koubei.trade.ticket.ticketcode.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `koubei.trade.ticket.ticketcode.cancel` — cancel a ticket code redemption.
  pub async fn koubei_trade_ticket_ticketcode_cancel(
    &self,
    biz: Value,
  ) -> Result<KoubeiTradeTicketTicketcodeCancelResponse> {
    validate_json_fields(&biz, &["request_id", "request_biz_no", "ticket_code"])?;
    let (resp, _) = self
      .call::<KoubeiTradeTicketTicketcodeCancelResponse>(
        "koubei.trade.ticket.ticketcode.cancel",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Qipan (棋盘密云: crowds, tags & analysis)
  // ------------------------------------------------------------------

  /// `alipay.merchant.qipan.crowd.create` — create a crowd from a user list.
  pub async fn merchant_qipan_crowd_create(&self, biz: Value) -> Result<MerchantQipanCrowdCreateResponse> {
    validate_json_fields(&biz, &["crowd_name", "external_crowd_code", "user_list"])?;
    let (resp, _) = self
      .call::<MerchantQipanCrowdCreateResponse>("alipay.merchant.qipan.crowd.create", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.merchant.qipan.crowduser.add` — add users to a crowd.
  pub async fn merchant_qipan_crowd_user_add(&self, biz: Value) -> Result<MerchantQipanCrowdUserAddResponse> {
    validate_json_fields(&biz, &["crowd_code", "user_list"])?;
    let (resp, _) = self
      .call::<MerchantQipanCrowdUserAddResponse>(
        "alipay.merchant.qipan.crowduser.add",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.merchant.qipan.crowduser.delete` — remove users from a crowd.
  pub async fn merchant_qipan_crowd_user_delete(
    &self,
    biz: Value,
  ) -> Result<MerchantQipanCrowdUserDeleteResponse> {
    validate_json_fields(&biz, &["crowd_code", "user_list"])?;
    let (resp, _) = self
      .call::<MerchantQipanCrowdUserDeleteResponse>(
        "alipay.merchant.qipan.crowduser.delete",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.qipan.tagbase.batchquery` — list base crowd tags.
  pub async fn marketing_qipan_tag_base_batch_query(
    &self,
  ) -> Result<MarketingQipanTagBaseBatchQueryResponse> {
    let (value, _) = self
      .execute(
        "alipay.marketing.qipan.tagbase.batchquery",
        None,
        &BTreeMap::new(),
        "alipay_marketing_qipan_tagbase_batchquery_response",
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `alipay.marketing.qipan.tag.query` — query tag selection values.
  pub async fn marketing_qipan_tag_query(&self, biz: Value) -> Result<MarketingQipanTagQueryResponse> {
    validate_json_fields(&biz, &["tag_code"])?;
    let (resp, _) = self
      .call::<MarketingQipanTagQueryResponse>("alipay.marketing.qipan.tag.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.qipan.crowdoperation.create` — create a crowd by
  /// operation pool.
  pub async fn marketing_qipan_crowd_operation_create(
    &self,
    biz: Value,
  ) -> Result<MarketingQipanCrowdOperationCreateResponse> {
    validate_json_fields(&biz, &["crowd_name", "operation_pool_list"])?;
    let (resp, _) = self
      .call::<MarketingQipanCrowdOperationCreateResponse>(
        "alipay.marketing.qipan.crowdoperation.create",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.qipan.crowdtag.query` — list crowd selection tags.
  pub async fn marketing_qipan_crowd_tag_query(&self) -> Result<MarketingQipanCrowdTagQueryResponse> {
    let (value, _) = self
      .execute(
        "alipay.marketing.qipan.crowdtag.query",
        None,
        &BTreeMap::new(),
        "alipay_marketing_qipan_crowdtag_query_response",
      )
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  /// `alipay.marketing.qipan.crowdwithtag.create` — create a crowd from tags.
  pub async fn marketing_qipan_crowd_with_tag_create(
    &self,
    biz: Value,
  ) -> Result<MarketingQipanCrowdWithTagCreateResponse> {
    validate_json_fields(&biz, &["crowd_name", "apply_channel_list", "select_tag_list"])?;
    let (resp, _) = self
      .call::<MarketingQipanCrowdWithTagCreateResponse>(
        "alipay.marketing.qipan.crowdwithtag.create",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.qipan.crowdwithtag.query` — estimate a tag-based crowd
  /// size.
  pub async fn marketing_qipan_crowd_with_tag_query(
    &self,
    biz: Value,
  ) -> Result<MarketingQipanCrowdWithTagQueryResponse> {
    validate_json_fields(&biz, &["crowd_id"])?;
    let (resp, _) = self
      .call::<MarketingQipanCrowdWithTagQueryResponse>(
        "alipay.marketing.qipan.crowdwithtag.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.merchant.qipan.crowd.batchquery` — list crowds.
  pub async fn marketing_qipan_crowd_batch_query(
    &self,
    biz: Value,
  ) -> Result<MarketingQipanCrowdBatchQueryResponse> {
    let (resp, _) = self
      .call::<MarketingQipanCrowdBatchQueryResponse>(
        "alipay.merchant.qipan.crowd.batchquery",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.merchant.qipan.crowd.query` — query crowd details.
  pub async fn marketing_qipan_crowd_query(&self, biz: Value) -> Result<MarketingQipanCrowdQueryResponse> {
    let (resp, _) = self
      .call::<MarketingQipanCrowdQueryResponse>("alipay.merchant.qipan.crowd.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.merchant.qipan.crowd.modify` — modify a crowd.
  pub async fn marketing_qipan_crowd_modify(&self, biz: Value) -> Result<MarketingQipanCrowdModifyResponse> {
    validate_json_fields(&biz, &["crowd_code"])?;
    let (resp, _) = self
      .call::<MarketingQipanCrowdModifyResponse>("alipay.merchant.qipan.crowd.modify", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.merchant.qipan.board.query` — query board analysis.
  pub async fn marketing_qipan_board_query(&self, biz: Value) -> Result<MarketingQipanBoardQueryResponse> {
    validate_json_fields(&biz, &["scene_code"])?;
    let (resp, _) = self
      .call::<MarketingQipanBoardQueryResponse>("alipay.merchant.qipan.board.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.merchant.qipan.insight.query` — query portrait analysis.
  pub async fn marketing_qipan_insight_query(
    &self,
    biz: Value,
  ) -> Result<MarketingQipanInsightQueryResponse> {
    let (resp, _) = self
      .call::<MarketingQipanInsightQueryResponse>(
        "alipay.merchant.qipan.insight.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.merchant.qipan.behavior.query` — query behavior analysis.
  pub async fn marketing_qipan_behavior_query(
    &self,
    biz: Value,
  ) -> Result<MarketingQipanBehaviorQueryResponse> {
    validate_json_fields(&biz, &["scene_code", "request_params"])?;
    let (resp, _) = self
      .call::<MarketingQipanBehaviorQueryResponse>(
        "alipay.merchant.qipan.behavior.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.merchant.qipan.trend.query` — query trend analysis.
  pub async fn marketing_qipan_trend_query(&self, biz: Value) -> Result<MarketingQipanTrendQueryResponse> {
    validate_json_fields(&biz, &["index_key", "request_params"])?;
    let (resp, _) = self
      .call::<MarketingQipanTrendQueryResponse>("alipay.merchant.qipan.trend.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.merchant.qipan.insightcity.query` — query city of residence
  /// analysis.
  pub async fn marketing_qipan_insight_city_query(
    &self,
    biz: Value,
  ) -> Result<MarketingQipanInsightCityQueryResponse> {
    let (resp, _) = self
      .call::<MarketingQipanInsightCityQueryResponse>(
        "alipay.merchant.qipan.insightcity.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// Upload a file through an openapi v2 multipart endpoint.
  ///
  /// Non-file fields and the public gateway parameters are signed as top-level
  /// parameters and sent in the query string; the multipart body carries the
  /// text fields and the binary file parts.
  async fn upload_v2_multipart(
    &self,
    method: &str,
    fields: &BTreeMap<String, String>,
    files: &[AlipayUploadFile],
  ) -> Result<Value> {
    let params = build_v2_params(&self.config, method, None, fields)?;
    let boundary = format!("rspay{}", random_nonce());
    let mut body = Vec::new();
    for (key, value) in fields {
      body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
      body.extend_from_slice(format!("Content-Disposition: form-data; name=\"{key}\"\r\n\r\n").as_bytes());
      body.extend_from_slice(value.as_bytes());
      body.extend_from_slice(b"\r\n");
    }
    for file in files {
      body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
      body.extend_from_slice(
        format!(
          "Content-Disposition: form-data; name=\"{}\"; filename=\"{}\"\r\n",
          file.field, file.file_name
        )
        .as_bytes(),
      );
      body.extend_from_slice(b"Content-Type: application/octet-stream\r\n\r\n");
      body.extend_from_slice(&file.content);
      body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());

    let separator = if self.config.gateway.contains('?') {
      '&'
    } else {
      '?'
    };
    let url = format!("{}{separator}{}", self.config.gateway, encode_url_params(&params));
    let request = HttpRequest::post(url)
      .header(
        "content-type",
        format!("multipart/form-data; boundary={boundary}"),
      )
      .header("accept", "application/json")
      .body(body);
    let response = self.http.send(request).await?;
    if !response.is_success() {
      return Err(Error::UnexpectedResponse(format!(
        "alipay gateway returned HTTP {}: {}",
        response.status,
        truncate(&response.text(), 512)
      )));
    }
    let text = response.text();
    let response_key = format!("{}_response", method.replace('.', "_"));
    self.parse_response(&text, &response_key)
  }

  // ------------------------------------------------------------------
  // Third-party app dev (第三方应用开发: 敏感字段 / 应用信息)
  // ------------------------------------------------------------------

  /// `alipay.open.app.api.query` — query the sensitive response fields an app
  /// can apply for.
  ///
  /// Requires an `app_auth_token` (passed as the top-level gateway parameter
  /// and removed from `biz_content`).
  pub async fn open_app_api_query(&self, biz: Value) -> Result<OpenAppApiQueryResponse> {
    let token = json_str(&biz, "app_auth_token")
      .ok_or_else(|| Error::invalid_param("app_auth_token must not be empty"))?;
    let mut overrides = BTreeMap::new();
    overrides.insert("app_auth_token".to_string(), token);
    let mut biz = biz;
    if let Some(map) = biz.as_object_mut() {
      map.remove("app_auth_token");
    }
    let (resp, _) = self
      .call::<OpenAppApiQueryResponse>("alipay.open.app.api.query", &biz, &overrides)
      .await?;
    Ok(resp)
  }

  /// `alipay.open.app.api.field.apply` — apply for a user sensitive field.
  pub async fn open_app_api_field_apply(&self, biz: Value) -> Result<OpenAppApiFieldApplyResponse> {
    validate_json_fields(&biz, &["auth_field_apply"])?;
    let (resp, _) = self
      .call::<OpenAppApiFieldApplyResponse>("alipay.open.app.api.field.apply", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.open.app.api.scene.query` — query the usage scenes of an API
  /// field.
  pub async fn open_app_api_scene_query(&self, biz: Value) -> Result<OpenAppApiSceneQueryResponse> {
    validate_json_fields(&biz, &["field_name", "api_name"])?;
    let (resp, _) = self
      .call::<OpenAppApiSceneQueryResponse>("alipay.open.app.api.scene.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.open.app.api.field.query` — query user sensitive field apply
  /// records.
  pub async fn open_app_api_field_query(&self, biz: Value) -> Result<OpenAppApiFieldQueryResponse> {
    let (resp, _) = self
      .call::<OpenAppApiFieldQueryResponse>("alipay.open.app.api.field.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.open.appinfo.modify` — modify application info (e.g. openid
  /// config).
  pub async fn open_app_info_modify(&self, biz: Value) -> Result<OpenAppInfoModifyResponse> {
    validate_json_fields(&biz, &["open_id_config"])?;
    let (resp, _) = self
      .call::<OpenAppInfoModifyResponse>("alipay.open.appinfo.modify", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.open.appinfo.query` — query application info.
  pub async fn open_app_info_query(&self, biz: Value) -> Result<OpenAppInfoQueryResponse> {
    let (resp, _) = self
      .call::<OpenAppInfoQueryResponse>("alipay.open.appinfo.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Marketing card extras (会员卡开卡表单 / 消息通知) & offline material upload
  // ------------------------------------------------------------------

  /// `alipay.marketing.card.formtemplate.set` — configure the member card
  /// opening form template.
  pub async fn marketing_card_form_template_set(
    &self,
    biz: Value,
  ) -> Result<MarketingCardFormTemplateSetResponse> {
    validate_json_fields(&biz, &["template_id", "fields"])?;
    let (resp, _) = self
      .call::<MarketingCardFormTemplateSetResponse>(
        "alipay.marketing.card.formtemplate.set",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.marketing.card.message.notify` — send a member card message
  /// notification.
  pub async fn marketing_card_message_notify(
    &self,
    biz: Value,
  ) -> Result<MarketingCardMessageNotifyResponse> {
    validate_json_fields(&biz, &["target_card_no", "target_card_no_type", "occur_time"])?;
    let (resp, _) = self
      .call::<MarketingCardMessageNotifyResponse>(
        "alipay.marketing.card.message.notify",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.offline.material.image.upload` — upload an offline store photo or
  /// video (multipart).
  pub async fn offline_material_image_upload(
    &self,
    image_type: &str,
    image_name: &str,
    file_name: &str,
    image_content: &[u8],
  ) -> Result<OfflineMaterialImageUploadResponse> {
    if image_type.trim().is_empty() {
      return Err(Error::invalid_param("image_type must not be empty"));
    }
    if image_name.trim().is_empty() {
      return Err(Error::invalid_param("image_name must not be empty"));
    }
    if file_name.trim().is_empty() {
      return Err(Error::invalid_param("file_name must not be empty"));
    }
    if image_content.is_empty() {
      return Err(Error::invalid_param("image_content must not be empty"));
    }
    let mut fields = BTreeMap::new();
    fields.insert("image_type".to_string(), image_type.to_string());
    fields.insert("image_name".to_string(), image_name.to_string());
    let files = [AlipayUploadFile::new(
      "image_content",
      file_name,
      image_content.to_vec(),
    )];
    let value = self
      .upload_v2_multipart("alipay.offline.material.image.upload", &fields, &files)
      .await?;
    Ok(serde_json::from_value(value)?)
  }

  // ------------------------------------------------------------------
  // Fund batch transfer & fund trans app/page pay (批次转账 / 现金红包支付)
  // ------------------------------------------------------------------

  /// `alipay.fund.batch.create` — create a batch transfer order.
  pub async fn fund_batch_create(&self, biz: Value) -> Result<FundBatchCreateResponse> {
    validate_json_fields(
      &biz,
      &[
        "out_batch_no",
        "product_code",
        "biz_scene",
        "order_title",
        "total_trans_amount",
        "total_count",
        "trans_order_list",
      ],
    )?;
    let (resp, _) = self
      .call::<FundBatchCreateResponse>("alipay.fund.batch.create", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.fund.batch.close` — close a batch transfer order.
  pub async fn fund_batch_close(&self, biz: Value) -> Result<FundBatchCloseResponse> {
    validate_json_fields(&biz, &["biz_scene"])?;
    let (resp, _) = self
      .call::<FundBatchCloseResponse>("alipay.fund.batch.close", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.fund.batch.detail.query` — query batch transfer details.
  pub async fn fund_batch_detail_query(&self, biz: Value) -> Result<FundBatchDetailQueryResponse> {
    validate_json_fields(&biz, &["biz_scene"])?;
    let (resp, _) = self
      .call::<FundBatchDetailQueryResponse>("alipay.fund.batch.detail.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.fund.trans.app.pay` — build the signed order string for cash
  /// red packet App payment.
  pub fn fund_trans_app_pay(&self, biz: &Value) -> Result<String> {
    validate_json_fields(biz, &["out_biz_no", "trans_amount", "product_code", "biz_scene"])?;
    let mut overrides = BTreeMap::new();
    overrides.insert("notify_url".to_string(), String::new());
    overrides.insert("return_url".to_string(), String::new());
    let params = self.build_params("alipay.fund.trans.app.pay", Some(biz), &overrides)?;
    Ok(encode_url_params(&params))
  }

  /// `alipay.fund.trans.page.pay` — create a cash red packet page payment.
  pub async fn fund_trans_page_pay(&self, biz: Value) -> Result<FundTransPagePayResponse> {
    validate_json_fields(&biz, &["out_biz_no", "trans_amount", "product_code", "biz_scene"])?;
    let (resp, _) = self
      .call::<FundTransPagePayResponse>("alipay.fund.trans.page.pay", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.fund.auth.order.app.freeze` — build the signed order string for
  /// App fund authorization freeze.
  pub fn fund_auth_order_app_freeze(&self, biz: &Value) -> Result<String> {
    validate_json_fields(
      biz,
      &[
        "out_order_no",
        "out_request_no",
        "order_title",
        "amount",
        "product_code",
      ],
    )?;
    let mut overrides = BTreeMap::new();
    overrides.insert("notify_url".to_string(), String::new());
    overrides.insert("return_url".to_string(), String::new());
    let params = self.build_params("alipay.fund.auth.order.app.freeze", Some(biz), &overrides)?;
    Ok(encode_url_params(&params))
  }

  // ------------------------------------------------------------------
  // Trade extras: advance consult, Huabei settle, Mybank order, repaybill, ad data
  // ------------------------------------------------------------------

  /// `alipay.trade.advance.consult` — consult order advance/credit info.
  pub async fn trade_advance_consult(&self, biz: Value) -> Result<TradeAdvanceConsultResponse> {
    let (resp, _) = self
      .call::<TradeAdvanceConsultResponse>("alipay.trade.advance.consult", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.pcredit.huabei.auth.settle.apply` — apply for Huabei light-member
  /// settlement.
  pub async fn pcredit_huabei_auth_settle_apply(
    &self,
    biz: Value,
  ) -> Result<PcreditHuabeiAuthSettleApplyResponse> {
    validate_json_fields(
      &biz,
      &["agreement_no", "pay_amount", "out_request_no", "alipay_user_id"],
    )?;
    let (resp, _) = self
      .call::<PcreditHuabeiAuthSettleApplyResponse>(
        "alipay.pcredit.huabei.auth.settle.apply",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `alipay.data.dataservice.ad.data.query` — query ad delivery data (legacy
  /// v2 endpoint).
  pub async fn data_dataservice_ad_data_query(
    &self,
    biz: Value,
  ) -> Result<DataDataserviceAdDataQueryResponse> {
    validate_json_fields(
      &biz,
      &[
        "query_type",
        "biz_token",
        "ad_level",
        "start_date",
        "end_date",
        "outer_id_list",
      ],
    )?;
    let (resp, _) = self
      .call::<DataDataserviceAdDataQueryResponse>(
        "alipay.data.dataservice.ad.data.query",
        &biz,
        &BTreeMap::new(),
      )
      .await?;
    Ok(resp)
  }

  /// `mybank.payment.trade.order.create` — create a MYbank omnichannel
  /// acquiring order.
  pub async fn payment_trade_order_create(&self, biz: Value) -> Result<PaymentTradeOrderCreateResponse> {
    validate_json_fields(
      &biz,
      &[
        "partner_id",
        "out_trade_no",
        "recon_related_no",
        "pd_code",
        "ev_code",
        "total_amount",
        "currency_code",
        "goods_info",
        "seller_id",
        "pay_type",
        "pay_date",
      ],
    )?;
    let (resp, _) = self
      .call::<PaymentTradeOrderCreateResponse>("mybank.payment.trade.order.create", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  /// `alipay.trade.repaybill.query` — query a repayment bill.
  pub async fn trade_repaybill_query(&self, biz: Value) -> Result<TradeRepaybillQueryResponse> {
    let (resp, _) = self
      .call::<TradeRepaybillQueryResponse>("alipay.trade.repaybill.query", &biz, &BTreeMap::new())
      .await?;
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Notify handling
  // ------------------------------------------------------------------
  /// Verify an asynchronous notification body (form-urlencoded) and return
  /// the decoded parameters.
  ///
  /// Both `sign` and `sign_type` are excluded from the signing content, as
  /// required by Alipay.
  pub fn verify_notify_params(&self, body: &[u8]) -> Result<BTreeMap<String, String>> {
    verify_notify_params_with(&self.config, body)
  }

  /// Verify a notification and parse it into the typed [`AlipayNotify`]
  /// (gopay `ParseNotifyResult` parity).
  ///
  /// `fund_bill_list` and `voucher_detail_list` JSON strings are expanded into
  /// typed vectors; every url-decoded parameter is kept in `raw`.
  pub fn parse_notify(&self, body: &[u8]) -> Result<AlipayNotify> {
    parse_notify_with(&self.config, body)
  }

  /// Verify a notification and translate it into a unified [`NotifyEvent`].
  pub fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    verify_notify_with(&self.config, request)
  }
}

/// Build the signed public request parameters for an API `method` with a
/// JSON `biz_content` payload.
pub(crate) fn build_v2_params(
  config: &AlipayConfig,
  method: &str,
  biz_content: Option<&Value>,
  overrides: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>> {
  let mut params = BTreeMap::new();
  params.insert("app_id".to_string(), config.app_id.clone());
  params.insert("method".to_string(), method.to_string());
  params.insert("format".to_string(), "JSON".to_string());
  params.insert("charset".to_string(), config.charset.clone());
  params.insert("sign_type".to_string(), config.sign_type.as_str().to_string());
  params.insert("version".to_string(), API_VERSION.to_string());
  params.insert("timestamp".to_string(), shanghai_timestamp());

  if let Some(token) = &config.app_auth_token {
    params.insert("app_auth_token".to_string(), token.clone());
  }
  if let Some(sn) = &config.app_cert_sn {
    params.insert("app_cert_sn".to_string(), sn.clone());
  }
  if let Some(sn) = &config.alipay_root_cert_sn {
    params.insert("alipay_root_cert_sn".to_string(), sn.clone());
  }
  if let Some(url) = &config.notify_url {
    params.insert("notify_url".to_string(), url.clone());
  }
  if let Some(url) = &config.return_url {
    params.insert("return_url".to_string(), url.clone());
  }
  for (key, value) in overrides {
    if value.is_empty() {
      params.remove(key);
    } else {
      params.insert(key.clone(), value.clone());
    }
  }
  if let Some(biz) = biz_content {
    params.insert("biz_content".to_string(), serde_json::to_string(biz)?);
  }

  let sign = sign_params(&config.signer, config.sign_type, &params)?;
  params.insert("sign".to_string(), sign);
  Ok(params)
}

/// Build a signed v2 gateway URL for browser redirects / page pay.
pub(crate) fn build_redirect_url_with(
  config: &AlipayConfig,
  method: &str,
  biz: &Value,
  overrides: &BTreeMap<String, String>,
) -> Result<String> {
  let params = build_v2_params(config, method, Some(biz), overrides)?;
  let query = encode_url_params(&params);
  let separator = if config.gateway.contains('?') { '&' } else { '?' };
  Ok(format!("{}{separator}{query}", config.gateway))
}

/// Download a bill file from a pre-signed Alipay bill URL.
pub(crate) async fn download_bill_file(http: &HttpClient, download_url: &str) -> Result<Vec<u8>> {
  if download_url.trim().is_empty() {
    return Err(Error::invalid_param("download_url must not be empty"));
  }
  let request = HttpRequest::get(download_url).header("accept", "*/*");
  let response = http.send(request).await?;
  if !response.is_success() {
    return Err(Error::UnexpectedResponse(format!(
      "alipay bill download returned HTTP {}",
      response.status
    )));
  }
  Ok(response.body)
}

/// Verify an asynchronous notification body (form-urlencoded) and return the
/// decoded parameters. Shared by the v2 and v3 clients.
pub(crate) fn verify_notify_params_with(
  config: &AlipayConfig,
  body: &[u8],
) -> Result<BTreeMap<String, String>> {
  let mut params = BTreeMap::new();
  for (key, value) in form_urlencoded::parse(body) {
    params.insert(key.into_owned(), value.into_owned());
  }
  let sign = params
    .get("sign")
    .cloned()
    .filter(|s| !s.is_empty())
    .ok_or_else(|| Error::signature("alipay notify missing sign parameter"))?;
  let sign_type = match params.get("sign_type") {
    Some(value) if !value.is_empty() => SignType::parse(value)?,
    _ => config.sign_type,
  };
  let mut sign_params_map = params.clone();
  sign_params_map.remove("sign");
  sign_params_map.remove("sign_type");
  let content = canonicalize(&sign_params_map);
  config
    .verifier
    .verify(sign_type.hash(), content.as_bytes(), &sign)?;
  Ok(params)
}

/// Verify a notification and parse it into the typed [`AlipayNotify`].
pub(crate) fn parse_notify_with(config: &AlipayConfig, body: &[u8]) -> Result<AlipayNotify> {
  let params = verify_notify_params_with(config, body)?;
  // JSON-string list fields are decoded separately so the scalar map can be
  // deserialized directly into `AlipayNotify`.
  let mut scalars = params.clone();
  let fund_bill_list = scalars.remove("fund_bill_list").unwrap_or_default();
  let voucher_detail_list = scalars.remove("voucher_detail_list").unwrap_or_default();
  let mut notify: AlipayNotify = serde_json::from_value(serde_json::to_value(&scalars)?)?;
  if !fund_bill_list.is_empty() {
    notify.fund_bill_list = serde_json::from_str(&fund_bill_list)?;
  }
  if !voucher_detail_list.is_empty() {
    notify.voucher_detail_list = serde_json::from_str(&voucher_detail_list)?;
  }
  notify.raw = params;
  Ok(notify)
}

/// Verify a notification and translate it into a unified [`NotifyEvent`].
pub(crate) fn verify_notify_with(config: &AlipayConfig, request: &NotifyRequest) -> Result<NotifyEvent> {
  let params = verify_notify_params_with(config, &request.body)?;
  let raw = serde_json::to_value(&params)?;
  let trade_status = params.get("trade_status").cloned().unwrap_or_default();
  let state = match trade_status.as_str() {
    "TRADE_SUCCESS" | "TRADE_FINISHED" => TradeState::Paid,
    "WAIT_BUYER_PAY" => TradeState::Pending,
    "TRADE_CLOSED" => TradeState::Closed,
    other => TradeState::Unknown(other.to_string()),
  };
  let total_amount = params
    .get("total_amount")
    .filter(|s| !s.is_empty())
    .map(|s| Amount::from_yuan_str(s))
    .transpose()?;
  Ok(NotifyEvent {
    channel: "alipay".to_string(),
    event_type: trade_status,
    out_trade_no: params.get("out_trade_no").cloned().unwrap_or_default(),
    trade_no: params.get("trade_no").cloned(),
    state,
    total_amount,
    notify_id: params.get("notify_id").cloned(),
    raw,
  })
}

/// Convert a non-10000 / non-2xx response object into a [`ChannelError`].
pub(crate) fn channel_error_from_value(value: &Value) -> ChannelError {
  let code = value.get("code").and_then(Value::as_str).unwrap_or("unknown");
  let msg = value
    .get("msg")
    .or_else(|| value.get("message"))
    .and_then(Value::as_str)
    .unwrap_or("");
  let sub_code = value.get("sub_code").and_then(Value::as_str).map(str::to_string);
  let sub_msg = value.get("sub_msg").and_then(Value::as_str).map(str::to_string);
  ChannelError::new(code, msg).with_sub(sub_code, sub_msg)
}

pub(crate) fn shanghai_timestamp() -> String {
  let tz = FixedOffset::east_opt(8 * 3600).expect("valid +08:00 offset");
  Utc::now()
    .with_timezone(&tz)
    .format("%Y-%m-%d %H:%M:%S")
    .to_string()
}

pub(crate) fn truncate(s: &str, max: usize) -> String {
  if s.chars().count() <= max {
    s.to_string()
  } else {
    let prefix: String = s.chars().take(max).collect();
    format!("{prefix}...")
  }
}

pub(crate) fn json_str(value: &Value, key: &str) -> Option<String> {
  value
    .get(key)
    .and_then(Value::as_str)
    .map(str::trim)
    .filter(|s| !s.is_empty())
    .map(str::to_string)
}

fn validate_risk_query_fields(biz: &Value) -> Result<()> {
  validate_json_fields(
    biz,
    &[
      "role",
      "risk_type",
      "service",
      "merchant_scene",
      "scene",
      "business_code",
      "channel",
    ],
  )
}

pub(crate) fn validate_json_fields(body: &Value, required: &[&str]) -> Result<()> {
  let Some(map) = body.as_object() else {
    return Err(Error::invalid_param("biz_content must be a JSON object"));
  };
  for key in required {
    match map.get(*key) {
      None | Some(Value::Null) => {
        return Err(Error::invalid_param(format!("{key} must not be empty")));
      }
      Some(Value::String(value)) if value.trim().is_empty() => {
        return Err(Error::invalid_param(format!("{key} must not be empty")));
      }
      Some(Value::Array(values)) if values.is_empty() => {
        return Err(Error::invalid_param(format!("{key} must not be empty")));
      }
      _ => {}
    }
  }
  Ok(())
}

fn random_nonce() -> String {
  use rand::RngExt;
  const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
  let mut rng = rand::rng();
  (0..24)
    .map(|_| CHARSET[rng.random_range(0..CHARSET.len())] as char)
    .collect()
}

fn validate_acquire_customs(biz: &AcquireCustomsBiz) -> Result<()> {
  for (name, value) in [
    ("partner", biz.partner.as_str()),
    ("out_request_no", biz.out_request_no.as_str()),
    ("trade_no", biz.trade_no.as_str()),
    ("merchant_customs_code", biz.merchant_customs_code.as_str()),
    ("merchant_customs_name", biz.merchant_customs_name.as_str()),
    ("amount", biz.amount.as_str()),
    ("customs_place", biz.customs_place.as_str()),
  ] {
    if value.trim().is_empty() {
      return Err(Error::invalid_param(format!("{name} must not be empty")));
    }
  }
  Ok(())
}

fn push_optional_scalar(form: &mut BTreeMap<String, String>, key: &str, value: &Value) {
  match value {
    Value::String(text) if text.trim().is_empty() => {}
    Value::String(text) => {
      form.insert(key.to_string(), text.clone());
    }
    Value::Bool(flag) => {
      form.insert(key.to_string(), flag.to_string());
    }
    Value::Number(number) => {
      form.insert(key.to_string(), number.to_string());
    }
    _ => {}
  }
}

fn acquire_customs_form(biz: &AcquireCustomsBiz) -> BTreeMap<String, String> {
  let mut form = BTreeMap::new();
  for (key, value) in [
    ("partner", biz.partner.as_str()),
    ("out_request_no", biz.out_request_no.as_str()),
    ("trade_no", biz.trade_no.as_str()),
    ("merchant_customs_code", biz.merchant_customs_code.as_str()),
    ("merchant_customs_name", biz.merchant_customs_name.as_str()),
    ("amount", biz.amount.as_str()),
    ("customs_place", biz.customs_place.as_str()),
  ] {
    form.insert(key.to_string(), value.to_string());
  }
  for (key, value) in [
    ("buyer_name", &biz.buyer_name),
    ("buyer_id", &biz.buyer_id),
    ("buyer_phone", &biz.buyer_phone),
  ] {
    if let Some(value) = value {
      push_optional_scalar(&mut form, key, &Value::String(value.clone()));
    }
  }
  for (key, value) in &biz.extra {
    push_optional_scalar(&mut form, key, value);
  }
  form
}

fn acquire_customs_query_form(biz: &AcquireCustomsQueryBiz) -> BTreeMap<String, String> {
  let mut form = BTreeMap::new();
  form.insert("partner".to_string(), biz.partner.clone());
  form.insert("out_request_nos".to_string(), biz.out_request_nos.clone());
  for (key, value) in &biz.extra {
    push_optional_scalar(&mut form, key, value);
  }
  form
}

/// Per-request overrides: notify_url from the request replaces the config default.
pub(crate) fn notify_override(config: &AlipayConfig) -> BTreeMap<String, String> {
  let mut map = BTreeMap::new();
  if let Some(url) = &config.notify_url {
    map.insert("notify_url".to_string(), url.clone());
  }
  if let Some(url) = &config.return_url {
    map.insert("return_url".to_string(), url.clone());
  }
  map
}

/// Merge channel-specific `extra` fields into a business JSON object.
pub(crate) fn merge_extra(biz: &mut Value, extra: Option<&Value>) {
  if let (Some(Value::Object(extra_map)), Value::Object(biz_map)) = (extra, biz) {
    for (key, value) in extra_map {
      biz_map.insert(key.clone(), value.clone());
    }
  }
}

/// Build the business payload shared by App / H5 / Page payments.
pub(crate) fn page_biz(request: &CreatePaymentRequest, product_code: &str) -> Value {
  let mut biz = json!({
    "out_trade_no": request.out_trade_no,
    "total_amount": request.amount.to_yuan_string(),
    "subject": request.subject,
    "product_code": product_code,
  });
  if let Some(body) = &request.body {
    biz["body"] = json!(body);
  }
  if let Some(timeout) = &request.timeout_express {
    biz["timeout_express"] = json!(timeout);
  }
  merge_extra(&mut biz, request.extra.as_ref());
  biz
}

#[async_trait]
impl PaymentChannel for AlipayClient {
  fn name(&self) -> &'static str {
    "alipay"
  }

  async fn create_payment(&self, request: &CreatePaymentRequest) -> Result<CreatePaymentResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.subject.trim().is_empty() {
      return Err(Error::invalid_param("subject must not be empty"));
    }
    if request.amount.cents() <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }

    let mut overrides = notify_override(&self.config);
    if let Some(url) = &request.notify_url {
      overrides.insert("notify_url".to_string(), url.clone());
    }
    if let Some(url) = &request.return_url {
      overrides.insert("return_url".to_string(), url.clone());
    }

    match &request.scene {
      PaymentScene::Native => {
        let mut biz = json!({
          "out_trade_no": request.out_trade_no,
          "total_amount": request.amount.to_yuan_string(),
          "subject": request.subject,
        });
        if let Some(body) = &request.body {
          biz["body"] = json!(body);
        }
        if let Some(timeout) = &request.timeout_express {
          biz["timeout_express"] = json!(timeout);
        }
        merge_extra(&mut biz, request.extra.as_ref());
        let (resp, raw) = self
          .call::<TradePrecreateResponse>("alipay.trade.precreate", &biz, &overrides)
          .await?;
        let qr_code = resp.qr_code.filter(|s| !s.is_empty()).ok_or_else(|| {
          Error::UnexpectedResponse("alipay precreate response missing qr_code".to_string())
        })?;
        Ok(CreatePaymentResponse {
          out_trade_no: resp.out_trade_no.unwrap_or_else(|| request.out_trade_no.clone()),
          payload: PaymentPayload::QrCode { code_url: qr_code },
          raw: Some(raw),
        })
      }
      PaymentScene::Jsapi { openid } => {
        let mut biz = json!({
          "out_trade_no": request.out_trade_no,
          "total_amount": request.amount.to_yuan_string(),
          "subject": request.subject,
          "buyer_id": openid,
        });
        if let Some(body) = &request.body {
          biz["body"] = json!(body);
        }
        if let Some(timeout) = &request.timeout_express {
          biz["timeout_express"] = json!(timeout);
        }
        merge_extra(&mut biz, request.extra.as_ref());
        let (resp, raw) = self
          .call::<TradeCreateResponse>("alipay.trade.create", &biz, &overrides)
          .await?;
        let trade_no = resp.trade_no.filter(|s| !s.is_empty()).ok_or_else(|| {
          Error::UnexpectedResponse("alipay trade.create response missing trade_no".to_string())
        })?;
        Ok(CreatePaymentResponse {
          out_trade_no: resp.out_trade_no.unwrap_or_else(|| request.out_trade_no.clone()),
          payload: PaymentPayload::SdkParams {
            params: json!({ "trade_no": trade_no }),
          },
          raw: Some(raw),
        })
      }
      PaymentScene::App => {
        let biz = page_biz(request, "QUICK_MSECURITY_PAY");
        let params = self.build_params("alipay.trade.app.pay", Some(&biz), &overrides)?;
        let order_str = encode_url_params(&params);
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams {
            params: json!({ "order_str": order_str }),
          },
          raw: None,
        })
      }
      PaymentScene::H5 => {
        let biz = page_biz(request, "QUICK_WAP_WAY");
        let url = self.build_redirect_url("alipay.trade.wap.pay", &biz, &overrides)?;
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::RedirectUrl { url },
          raw: None,
        })
      }
      PaymentScene::Page => {
        let biz = page_biz(request, "FAST_INSTANT_TRADE_PAY");
        let url = self.build_redirect_url("alipay.trade.page.pay", &biz, &overrides)?;
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::RedirectUrl { url },
          raw: None,
        })
      }
    }
  }

  async fn query_payment(&self, request: &QueryPaymentRequest) -> Result<PaymentQueryResponse> {
    if request.out_trade_no.is_none() && request.trade_no.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    let biz = TradeQueryBiz {
      out_trade_no: request.out_trade_no.clone(),
      trade_no: request.trade_no.clone(),
    };
    let resp = self.trade_query(&biz).await?;
    let state = match resp.trade_status.as_deref().unwrap_or_default() {
      "TRADE_SUCCESS" | "TRADE_FINISHED" => TradeState::Paid,
      "WAIT_BUYER_PAY" => TradeState::Pending,
      "TRADE_CLOSED" => TradeState::Closed,
      other => TradeState::Unknown(other.to_string()),
    };
    let total_amount = resp
      .total_amount
      .as_deref()
      .filter(|s| !s.is_empty())
      .map(Amount::from_yuan_str)
      .transpose()?;
    let raw = serde_json::to_value(&resp)?;
    Ok(PaymentQueryResponse {
      out_trade_no: resp.out_trade_no.unwrap_or_default(),
      trade_no: resp.trade_no,
      state,
      total_amount,
      payer: resp.buyer_user_id.or(resp.buyer_logon_id),
      paid_at: resp.send_pay_date,
      raw: Some(raw),
    })
  }

  async fn close_payment(&self, request: &ClosePaymentRequest) -> Result<()> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    let biz = TradeCloseBiz {
      out_trade_no: request.out_trade_no.clone(),
    };
    self.trade_close(&biz).await?;
    Ok(())
  }

  async fn refund(&self, request: &RefundRequest) -> Result<RefundResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    if request.refund_amount.cents() <= 0 {
      return Err(Error::invalid_param("refund_amount must be positive"));
    }
    let mut biz = json!({
      "out_trade_no": request.out_trade_no,
      "out_request_no": request.out_refund_no,
      "refund_amount": request.refund_amount.to_yuan_string(),
    });
    if let Some(total) = request.total_amount {
      biz["total_amount"] = json!(total.to_yuan_string());
    }
    if let Some(reason) = &request.reason {
      biz["refund_reason"] = json!(reason);
    }
    merge_extra(&mut biz, request.extra.as_ref());
    let (resp, raw) = self
      .call::<TradeRefundResponse>("alipay.trade.refund", &biz, &BTreeMap::new())
      .await?;
    let refund_amount = resp
      .refund_fee
      .as_deref()
      .filter(|s| !s.is_empty())
      .map(Amount::from_yuan_str)
      .transpose()?
      .unwrap_or(request.refund_amount);
    Ok(RefundResponse {
      out_trade_no: resp.out_trade_no.unwrap_or_else(|| request.out_trade_no.clone()),
      out_refund_no: request.out_refund_no.clone(),
      refund_id: resp.trade_no.clone(),
      state: RefundState::Success,
      refund_amount,
      raw: Some(raw),
    })
  }

  async fn query_refund(&self, request: &QueryRefundRequest) -> Result<RefundQueryResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.out_refund_no.trim().is_empty() {
      return Err(Error::invalid_param("out_refund_no must not be empty"));
    }
    let biz = TradeRefundQueryBiz {
      out_trade_no: request.out_trade_no.clone(),
      out_request_no: request.out_refund_no.clone(),
    };
    let resp = self.trade_refund_query(&biz).await?;
    let state = match resp.refund_status.as_deref() {
      Some("REFUND_SUCCESS") => RefundState::Success,
      Some(other) => RefundState::Unknown(other.to_string()),
      None => RefundState::Processing,
    };
    let refund_amount = resp
      .refund_amount
      .as_deref()
      .filter(|s| !s.is_empty())
      .map(Amount::from_yuan_str)
      .transpose()?;
    let raw = serde_json::to_value(&resp)?;
    Ok(RefundQueryResponse {
      out_trade_no: resp.out_trade_no.unwrap_or_else(|| request.out_trade_no.clone()),
      out_refund_no: resp
        .out_request_no
        .unwrap_or_else(|| request.out_refund_no.clone()),
      refund_id: resp.trade_no,
      state,
      refund_amount,
      raw: Some(raw),
    })
  }

  fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    AlipayClient::verify_notify(self, request)
  }

  fn notify_ack(&self) -> NotifyAck {
    NotifyAck::alipay_success()
  }

  fn notify_failure_ack(&self, reason: &str) -> NotifyAck {
    let _ = reason;
    NotifyAck::alipay_failure()
  }
}

/// Map an Alipay `out_request_no` settlement query to the unified response.
pub(crate) fn alipay_settle_state(detail_states: &[Option<String>]) -> SettleState {
  if detail_states.is_empty() {
    return SettleState::Processing;
  }
  if detail_states.iter().any(|s| s.as_deref() == Some("FAIL")) {
    return SettleState::Failed;
  }
  if detail_states.iter().all(|s| s.as_deref() == Some("SUCCESS")) {
    return SettleState::Finished;
  }
  SettleState::Processing
}

#[async_trait]
impl SettlementChannel for AlipayClient {
  fn name(&self) -> &'static str {
    "alipay"
  }

  async fn settle(&self, request: &SettleRequest) -> Result<SettleResponse> {
    if request.trade_no.trim().is_empty() {
      return Err(Error::invalid_param("trade_no must not be empty"));
    }
    if request.out_settle_no.trim().is_empty() {
      return Err(Error::invalid_param("out_settle_no must not be empty"));
    }
    if request.receivers.is_empty() {
      return Err(Error::invalid_param("receivers must not be empty"));
    }
    let payer = request
      .payer_account
      .clone()
      .ok_or_else(|| Error::invalid_param("payer_account is required for alipay settlements"))?;
    let royalty_parameters = request
      .receivers
      .iter()
      .map(|receiver: &SettleReceiver| RoyaltyParameter {
        royalty_type: Some("transfer".to_string()),
        trans_out: payer.clone(),
        trans_out_type: Some("userId".to_string()),
        trans_in_type: Some(receiver.account_type.clone()),
        trans_in: receiver.account.clone(),
        amount: Some(receiver.amount.to_yuan_string()),
        desc: receiver.description.clone(),
      })
      .collect();
    let mut biz = TradeOrderSettleBiz {
      out_request_no: request.out_settle_no.clone(),
      trade_no: request.trade_no.clone(),
      royalty_parameters,
      operator_id: None,
      extend_info: None,
    };
    if let Some(extra) = &request.extra {
      if let Some(operator_id) = extra.get("operator_id").and_then(Value::as_str) {
        biz.operator_id = Some(operator_id.to_string());
      }
      biz.extend_info = Some(extra.clone());
    }
    let resp = self.trade_order_settle(&biz).await?;
    Ok(SettleResponse {
      out_settle_no: request.out_settle_no.clone(),
      settle_id: resp.settle_no.clone().or_else(|| resp.trade_no.clone()),
      state: SettleState::Processing,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_settle(&self, request: &QuerySettleRequest) -> Result<SettleQueryResponse> {
    if request.out_settle_no.trim().is_empty() {
      return Err(Error::invalid_param("out_settle_no must not be empty"));
    }
    let resp = self
      .trade_order_settle_query(&TradeOrderSettleQueryBiz {
        out_request_no: request.out_settle_no.clone(),
        trade_no: request.trade_no.clone(),
      })
      .await?;
    let states: Vec<Option<String>> = resp
      .royalty_detail_list
      .iter()
      .map(|detail| detail.state.clone())
      .collect();
    Ok(SettleQueryResponse {
      out_settle_no: resp
        .out_request_no
        .clone()
        .unwrap_or_else(|| request.out_settle_no.clone()),
      settle_id: None,
      state: alipay_settle_state(&states),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn transfer(&self, request: &TransferRequest) -> Result<TransferResponse> {
    if request.out_bill_no.trim().is_empty() {
      return Err(Error::invalid_param("out_bill_no must not be empty"));
    }
    if request.amount.cents() <= 0 {
      return Err(Error::invalid_param("amount must be positive"));
    }
    let payee_info = match &request.payee {
      TransferPayee::AlipayAccount {
        identity,
        identity_type,
        name,
      } => PayeeInfo {
        identity: identity.clone(),
        identity_type: identity_type.clone(),
        name: name.clone(),
      },
      TransferPayee::OpenId { openid, name } => PayeeInfo {
        identity: openid.clone(),
        identity_type: "ALIPAY_OPEN_ID".to_string(),
        name: name.clone(),
      },
      TransferPayee::BankCard { .. } => {
        return Err(Error::invalid_param(
          "alipay.fund.trans.uni.transfer requires an Alipay account; use BankCard transfer APIs instead",
        ));
      }
    };
    let biz = FundTransUniTransferBiz {
      out_biz_no: request.out_bill_no.clone(),
      trans_amount: request.amount.to_yuan_string(),
      product_code: "TRANS_ACCOUNT_NO_PWD".to_string(),
      biz_scene: Some("DIRECT_TRANSFER".to_string()),
      payee_info,
      order_title: Some(request.description.clone()),
      remark: None,
      business_params: request.extra.clone(),
    };
    let resp = self.fund_trans_uni_transfer(&biz).await?;
    let state = match resp.status.as_deref() {
      Some("SUCCESS") => TransferState::Success,
      Some("FAIL") => TransferState::Failed,
      Some("DEALING" | "PROCESSING") => TransferState::Processing,
      Some(other) => TransferState::Unknown(other.to_string()),
      None => TransferState::Accepted,
    };
    Ok(TransferResponse {
      out_bill_no: resp
        .out_biz_no
        .clone()
        .unwrap_or_else(|| request.out_bill_no.clone()),
      bill_id: resp.order_id.clone(),
      state,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_transfer(&self, request: &QueryTransferRequest) -> Result<TransferQueryResponse> {
    if request.out_bill_no.trim().is_empty() {
      return Err(Error::invalid_param("out_bill_no must not be empty"));
    }
    let resp = self
      .fund_trans_common_query(&FundTransCommonQueryBiz {
        product_code: "TRANS_ACCOUNT_NO_PWD".to_string(),
        biz_scene: Some("DIRECT_TRANSFER".to_string()),
        order_id: None,
        out_biz_no: Some(request.out_bill_no.clone()),
      })
      .await?;
    let state = match resp.status.as_deref() {
      Some("SUCCESS") => TransferState::Success,
      Some("FAIL") => TransferState::Failed,
      Some("DEALING" | "PROCESSING") => TransferState::Processing,
      Some(other) => TransferState::Unknown(other.to_string()),
      None => TransferState::Accepted,
    };
    let amount = resp
      .trans_amount
      .as_deref()
      .filter(|s| !s.is_empty())
      .map(Amount::from_yuan_str)
      .transpose()?;
    Ok(TransferQueryResponse {
      out_bill_no: resp
        .out_biz_no
        .clone()
        .unwrap_or_else(|| request.out_bill_no.clone()),
      bill_id: resp.order_id.clone(),
      state,
      amount,
      raw: serde_json::to_value(&resp).ok(),
    })
  }
}

#[async_trait]
impl BillChannel for AlipayClient {
  fn name(&self) -> &'static str {
    "alipay"
  }

  async fn apply_bill(&self, request: &BillRequest) -> Result<BillResponse> {
    if request.bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    let bill_type = match &request.bill_type {
      BillType::Trade => "trade",
      BillType::FundFlow => "signcustomer",
      BillType::ProfitShare => "trade_alt",
      BillType::Other(other) => other.as_str(),
    };
    let resp = self
      .bill_download_url_query(&BillDownloadUrlQueryBiz {
        bill_type: bill_type.to_string(),
        bill_date: request.bill_date.clone(),
      })
      .await?;
    let download_url = resp
      .bill_download_url
      .clone()
      .filter(|s| !s.is_empty())
      .ok_or_else(|| {
        Error::UnexpectedResponse("alipay bill response missing bill_download_url".to_string())
      })?;
    Ok(BillResponse {
      download_url,
      hash_type: None,
      hash_value: None,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn download_bill(&self, download_url: &str) -> Result<Vec<u8>> {
    AlipayClient::download_bill(self, download_url).await
  }
}
