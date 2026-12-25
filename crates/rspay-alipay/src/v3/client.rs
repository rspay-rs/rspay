//! Alipay OpenAPI v3 client.

use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::Utc;
use rand::RngExt;
use rspay_core::{
  Amount, BillChannel, BillRequest, BillResponse, BillType, ClosePaymentRequest, CreatePaymentRequest,
  CreatePaymentResponse, Error, HttpClient, HttpRequest, NotifyAck, NotifyEvent, NotifyRequest,
  PaymentChannel, PaymentPayload, PaymentQueryResponse, PaymentScene, QueryPaymentRequest,
  QueryRefundRequest, QuerySettleRequest, QueryTransferRequest, RefundQueryResponse, RefundRequest,
  RefundResponse, RefundState, Result, SettleQueryResponse, SettleRequest, SettleResponse, SettleState,
  SettlementChannel, TradeState, TransferPayee, TransferQueryResponse, TransferRequest, TransferResponse,
  TransferState,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::client::{
  alipay_settle_state, build_redirect_url_with, build_v2_params, download_bill_file, json_str, merge_extra,
  notify_override, page_biz, truncate, validate_json_fields, verify_notify_params_with, verify_notify_with,
};
use crate::config::AlipayConfig;
use crate::models::{AlipayNotify, TradePageBiz};
use crate::v3::models::{
  AdAgentreportdataQueryResponse, AdConsumehistoryQueryResponse, AdConversionUploadResponse,
  AdPromotepageBatchqueryResponse, AdPromotepageDownloadResponse, AdReportdataQueryResponse,
  AntMerchantExpandIndirectImageUploadResponse, AntMerchantExpandMccQueryResponse,
  AntMerchantExpandShopReceiptAccountSaveResponse, AntMerchantOrderQueryResponse,
  AntMerchantShopCloseResponse, AntMerchantShopCreateResponse, AntMerchantShopModifyResponse,
  AntMerchantShopPageQueryResponse, AntMerchantShopQueryResponse, BankCardCheckResponse,
  BillDownloadUrlQueryRequest, BillDownloadUrlQueryResponse, DataBillEreceiptApplyResponse,
  DataBillEreceiptQueryResponse, ErrorResponse, FaceCertifyInitializeResponse, FaceCertifyQueryResponse,
  FaceCertifyVerifyResponse, FaceCheckInitializeResponse, FaceCheckQueryResponse, FaceSourceCertifyResponse,
  FaceVerificationInitializeResponse, FaceVerificationQueryResponse, FundAccountQueryResponse,
  FundAccountbookCreateResponse, FundAccountbookNotifyQueryResponse, FundAccountbookNotifySubscribeResponse,
  FundAccountbookNotifyUnsubscribeResponse, FundAccountbookQueryResponse,
  FundAuthOperationDetailQueryResponse, FundAuthOrderFreezeResponse, FundAuthOrderUnfreezeResponse,
  FundAuthOrderVoucherCreateResponse, FundQuotaQueryResponse, FundTransCommonQueryRequest,
  FundTransCommonQueryResponse, FundTransMultistepQueryResponse, FundTransMultistepTransferResponse,
  FundTransOrderQueryResponse, FundTransPayResponse, FundTransPayeeBindQueryResponse,
  FundTransRefundResponse, FundTransToaccountTransferResponse, FundTransUniTransferRequest,
  FundTransUniTransferResponse, IDCardTwoMetaCheckResponse, MarketingActivityBatchQueryResponse,
  MarketingActivityConsultResponse, MarketingActivityDeliveryCreateResponse,
  MarketingActivityDeliveryQueryResponse, MarketingActivityDeliveryStopResponse,
  MarketingActivityOrderVoucherAppendResponse, MarketingActivityOrderVoucherCodeCountResponse,
  MarketingActivityOrderVoucherCodeDepositResponse, MarketingActivityOrderVoucherCreateResponse,
  MarketingActivityOrderVoucherModifyResponse, MarketingActivityOrderVoucherQueryResponse,
  MarketingActivityOrderVoucherRefundResponse, MarketingActivityOrderVoucherStopResponse,
  MarketingActivityOrderVoucherUseResponse, MarketingActivityQueryAppBatchQueryResponse,
  MarketingActivityQueryGoodsBatchQueryResponse, MarketingActivityQueryResponse,
  MarketingActivityQueryShopBatchQueryResponse, MarketingActivityQueryUserBatchQueryVoucherResponse,
  MarketingActivityQueryUserQueryVoucherResponse, MarketingCampaignCashCreateResponse,
  MarketingCampaignCashDetailQueryResponse, MarketingCampaignCashListQueryResponse,
  MarketingCampaignCashStatusModifyResponse, MarketingCampaignCashTriggerResponse,
  MarketingCampaignOrderVoucherConsultResponse, MarketingCardDeleteResponse,
  MarketingCardFormTemplateSetResponse, MarketingCardMessageNotifyResponse, MarketingCardQueryResponse,
  MarketingCardTemplateCreateResponse, MarketingCardTemplateModifyResponse,
  MarketingCardTemplateQueryResponse, MarketingCardUpdateResponse, MarketingMaterialImageUploadResponse,
  MarketingQipanCrowdBatchQueryResponse, MarketingQipanCrowdModifyResponse, MarketingQipanCrowdQueryResponse,
  MarketingQipanTagBaseBatchQueryResponse, MarketingQipanTagQueryResponse, MerchantItemFileUploadResponse,
  MerchantQipanCrowdCreateResponse, MerchantQipanCrowdSpreadResponse, MerchantQipanCrowdUserAddResponse,
  MerchantQipanCrowdUserDeleteResponse, MerchantQipanGreyBlackCrowdCreateResponse,
  MerchantQipanGreyBlackCrowdUserAddResponse, MerchantQipanGreyBlackCrowdUserDeleteResponse,
  MobilePhoneNumberDecryptionResponse, MobileThreeMetaDetailCheckResponse,
  MobileThreeMetaSimpleCheckResponse, OcrMobileInitializeResponse, OcrServerDetectResponse,
  OfflineMaterialImageUploadResponse, OpenAuthAppAesGetResponse, OpenAuthAppAesSetResponse,
  OpenAuthTokenAppQueryResponse, OpenAuthTokenAppResponse, OpenMiniBaseinfoModifyResponse,
  OpenMiniBaseinfoNameCheckResponse, OpenMiniBaseinfoQueryResponse, OpenMiniCategoryQueryResponse,
  OpenMiniExperienceCancelResponse, OpenMiniExperienceCreateResponse, OpenMiniExperienceQueryResponse,
  OpenMiniQrcodeBindResponse, OpenMiniQrcodeQueryResponse, OpenMiniQrcodeUnbindResponse,
  OpenMiniTemplateUsageQueryResponse, OpenMiniTipsDeliveryBatchqueryResponse,
  OpenMiniTipsDeliveryCreateResponse, OpenMiniTipsDeliveryModifyResponse, OpenMiniTipsDeliveryQueryResponse,
  OpenMiniTipsStatisticQueryResponse, OpenMiniVersionAuditApplyResponse,
  OpenMiniVersionAuditedCancelResponse, OpenMiniVersionBuildQueryResponse, OpenMiniVersionDeleteResponse,
  OpenMiniVersionDetailQueryResponse, OpenMiniVersionGrayCancelResponse, OpenMiniVersionGrayOnlineResponse,
  OpenMiniVersionListQueryResponse, OpenMiniVersionOfflineResponse, OpenMiniVersionOnlineResponse,
  OpenMiniVersionRollbackResponse, OpenMiniVersionUploadResponse, PayeeInfo,
  ProductLandinginfoCreateOrModifyResponse, ProductLandinginfoQueryResponse, RoyaltyParameter,
  SystemOauthTokenResponse, TradeCancelRequest, TradeCancelResponse, TradeCloseRequest, TradeCloseResponse,
  TradeCreateRequest, TradeCreateResponse, TradeFastPayRefundQueryRequest, TradeFastPayRefundQueryResponse,
  TradeOrderInfoSyncResponse, TradeOrderOnSettleQueryResponse, TradeOrderSettleQueryRequest,
  TradeOrderSettleQueryResponse, TradeOrderSettleRequest, TradeOrderSettleResponse, TradePayRequest,
  TradePayResponse, TradePrecreateRequest, TradePrecreateResponse, TradeQueryRequest, TradeQueryResponse,
  TradeRefundRequest, TradeRefundResponse, TradeRelationBatchQueryResponse, TradeRelationResponse,
  TradeRoyaltyRateQueryResponse, UserAgreementQueryResponse, UserAgreementUnsignResponse,
  UserAuthRelationshipQueryResponse, UserCertifyOpenInitializeResponse, UserCertifyOpenQueryResponse,
  UserDelOauthDetailQueryResponse, UserInfoShareResponse, XlightTaskQueryResponse,
  ZhimaCreditPayAfterUseAgreementQueryResponse, ZhimaCreditPayAfterUseAgreementTransferResponse,
  ZhimaCreditPayAfterUseCreditBizOrderFinishResponse, ZhimaCreditPayAfterUseCreditBizOrderQueryResponse,
  ZhimaCreditPayAfterUseCreditBizOrderResponse, ZmGoAgreementQueryResponse, ZmGoAgreementUnsignResponse,
  ZmGoCumulateQueryResponse, ZmGoCumulateSyncResponse, ZmGoPreorderCreateResponse, ZmGoSettleApplyResponse,
  ZmGoSettleRefundResponse, ZmGoTemplateCreateResponse, ZmGoTemplateQueryResponse,
  ZolozAuthenticationCustomerFtokenQueryResponse, ZolozAuthenticationSmilepayInitializeResponse,
};
use crate::v3::sign::{
  Authorization, HEADER_APP_AUTH_TOKEN, HEADER_AUTHORIZATION, HEADER_NONCE, HEADER_REQUEST_ID,
  HEADER_SDK_VERSION, HEADER_SIGNATURE, HEADER_TIMESTAMP, authorization_header, verify_response,
};

// ----------------------------------------------------------------------------
// Endpoint paths
// ----------------------------------------------------------------------------

/// `POST /v3/alipay/trade/pay`
pub const PATH_TRADE_PAY: &str = "/v3/alipay/trade/pay";
/// `POST /v3/alipay/trade/precreate`
pub const PATH_TRADE_PRECREATE: &str = "/v3/alipay/trade/precreate";
/// `POST /v3/alipay/trade/create`
pub const PATH_TRADE_CREATE: &str = "/v3/alipay/trade/create";
/// `POST /v3/alipay/trade/query`
pub const PATH_TRADE_QUERY: &str = "/v3/alipay/trade/query";
/// `POST /v3/alipay/trade/close`
pub const PATH_TRADE_CLOSE: &str = "/v3/alipay/trade/close";
/// `POST /v3/alipay/trade/cancel`
pub const PATH_TRADE_CANCEL: &str = "/v3/alipay/trade/cancel";
/// `POST /v3/alipay/trade/refund`
pub const PATH_TRADE_REFUND: &str = "/v3/alipay/trade/refund";
/// `POST /v3/alipay/trade/fastpay/refund/query`
pub const PATH_TRADE_FASTPAY_REFUND_QUERY: &str = "/v3/alipay/trade/fastpay/refund/query";
/// `POST /v3/alipay/trade/order/settle`
pub const PATH_TRADE_ORDER_SETTLE: &str = "/v3/alipay/trade/order/settle";
/// `GET /v3/alipay/trade/order/settle/query`
pub const PATH_TRADE_ORDER_SETTLE_QUERY: &str = "/v3/alipay/trade/order/settle/query";
/// `POST /v3/alipay/fund/trans/uni/transfer`
pub const PATH_FUND_TRANS_UNI_TRANSFER: &str = "/v3/alipay/fund/trans/uni/transfer";
/// `GET /v3/alipay/fund/trans/common/query`
pub const PATH_FUND_TRANS_COMMON_QUERY: &str = "/v3/alipay/fund/trans/common/query";
/// `GET /v3/alipay/data/dataservice/bill/downloadurl/query`
pub const PATH_BILL_DOWNLOAD_URL_QUERY: &str = "/v3/alipay/data/dataservice/bill/downloadurl/query";
/// `POST /v3/alipay/marketing/ordervoucher/activity`
pub const PATH_MARKETING_ORDERVOUCHER_ACTIVITY: &str = "/v3/alipay/marketing/ordervoucher/activity";
/// `POST /v3/alipay/marketing/activity/consult`
pub const PATH_MARKETING_ACTIVITY_CONSULT: &str = "/v3/alipay/marketing/activity/consult";
/// `GET /v3/alipay/marketing/activity/ordervoucher/query`
pub const PATH_MARKETING_ACTIVITY_ORDERVOUCHER_QUERY: &str =
  "/v3/alipay/marketing/activity/ordervoucher/query";
/// `POST /v3/alipay/marketing/activity/batchquery`
pub const PATH_MARKETING_ACTIVITY_BATCH_QUERY: &str = "/v3/alipay/marketing/activity/batchquery";
/// `GET /v3/alipay/marketing/activity/ordervoucher/user/batchqueryvoucher`
pub const PATH_MARKETING_ACTIVITY_USER_BATCH_QUERY_VOUCHER: &str =
  "/v3/alipay/marketing/activity/ordervoucher/user/batchqueryvoucher";
/// `GET /v3/alipay/marketing/activity/ordervoucher/user/voucher`
pub const PATH_MARKETING_ACTIVITY_USER_QUERY_VOUCHER: &str =
  "/v3/alipay/marketing/activity/ordervoucher/user/voucher";
/// `POST /v3/alipay/marketing/delivery`
pub const PATH_MARKETING_DELIVERY: &str = "/v3/alipay/marketing/delivery";
/// `POST /v3/alipay/marketing/material/image`
pub const PATH_MARKETING_MATERIAL_IMAGE: &str = "/v3/alipay/marketing/material/image";
/// `POST /v3/alipay/marketing/campaign/cash/create`
pub const PATH_MARKETING_CAMPAIGN_CASH_CREATE: &str = "/v3/alipay/marketing/campaign/cash/create";
/// `POST /v3/alipay/marketing/campaign/cash/trigger`
pub const PATH_MARKETING_CAMPAIGN_CASH_TRIGGER: &str = "/v3/alipay/marketing/campaign/cash/trigger";
/// `POST /v3/alipay/marketing/campaign/cash/status/modify`
pub const PATH_MARKETING_CAMPAIGN_CASH_STATUS_MODIFY: &str =
  "/v3/alipay/marketing/campaign/cash/status/modify";
/// `GET /v3/alipay/marketing/campaign/cash/list/query`
pub const PATH_MARKETING_CAMPAIGN_CASH_LIST_QUERY: &str = "/v3/alipay/marketing/campaign/cash/list/query";
/// `GET /v3/alipay/marketing/campaign/cash/detail/query`
pub const PATH_MARKETING_CAMPAIGN_CASH_DETAIL_QUERY: &str = "/v3/alipay/marketing/campaign/cash/detail/query";
/// `POST /v3/alipay/marketing/campaign/order/voucher/consult`
pub const PATH_MARKETING_CAMPAIGN_ORDER_VOUCHER_CONSULT: &str =
  "/v3/alipay/marketing/campaign/order/voucher/consult";
/// `POST /v3/alipay/marketing/card/template/create`
pub const PATH_MARKETING_CARD_TEMPLATE_CREATE: &str = "/v3/alipay/marketing/card/template/create";
/// `GET /v3/alipay/marketing/card/template/query`
pub const PATH_MARKETING_CARD_TEMPLATE_QUERY: &str = "/v3/alipay/marketing/card/template/query";
/// `POST /v3/alipay/marketing/card/template/modify`
pub const PATH_MARKETING_CARD_TEMPLATE_MODIFY: &str = "/v3/alipay/marketing/card/template/modify";
/// `POST /v3/alipay/marketing/card/formtemplate/set`
pub const PATH_MARKETING_CARD_FORM_TEMPLATE_SET: &str = "/v3/alipay/marketing/card/formtemplate/set";
/// `POST /v3/alipay/marketing/card/query`
pub const PATH_MARKETING_CARD_QUERY: &str = "/v3/alipay/marketing/card/query";
/// `POST /v3/alipay/marketing/card/update`
pub const PATH_MARKETING_CARD_UPDATE: &str = "/v3/alipay/marketing/card/update";
/// `DELETE /v3/alipay/marketing/card/delete`
pub const PATH_MARKETING_CARD_DELETE: &str = "/v3/alipay/marketing/card/delete";
/// `POST /v3/alipay/marketing/card/message/notify`
pub const PATH_MARKETING_CARD_MESSAGE_NOTIFY: &str = "/v3/alipay/marketing/card/message/notify";
/// `POST /v3/alipay/offline/material/image/upload`
pub const PATH_OFFLINE_MATERIAL_IMAGE_UPLOAD: &str = "/v3/alipay/offline/material/image/upload";
/// `POST /v3/alipay/merchant/item/file/upload`
pub const PATH_MERCHANT_ITEM_FILE_UPLOAD: &str = "/v3/alipay/merchant/item/file/upload";
/// `POST /v3/alipay/system/oauth/token`
pub const PATH_SYSTEM_OAUTH_TOKEN: &str = "/v3/alipay/system/oauth/token";
/// `POST /v3/alipay/user/certify/open/initialize`
pub const PATH_USER_CERTIFY_OPEN_INITIALIZE: &str = "/v3/alipay/user/certify/open/initialize";
/// `GET /v3/alipay/user/certify/open/query`
pub const PATH_USER_CERTIFY_OPEN_QUERY: &str = "/v3/alipay/user/certify/open/query";
/// `POST /v3/alipay/user/info/share`
pub const PATH_USER_INFO_SHARE: &str = "/v3/alipay/user/info/share";
/// `GET /v3/alipay/open/auth/userauth/relationship/query`
pub const PATH_USER_AUTH_RELATIONSHIP_QUERY: &str = "/v3/alipay/open/auth/userauth/relationship/query";
/// `POST /v3/alipay/user/deloauth/detail/query`
pub const PATH_USER_DELOAUTH_DETAIL_QUERY: &str = "/v3/alipay/user/deloauth/detail/query";
/// `GET /v3/alipay/user/agreement/query`
pub const PATH_USER_AGREEMENT_QUERY: &str = "/v3/alipay/user/agreement/query";
/// `POST /v3/alipay/user/agreement/unsign`
pub const PATH_USER_AGREEMENT_UNSIGN: &str = "/v3/alipay/user/agreement/unsign";
/// `POST /v3/alipay/trade/royalty/relation/bind`
pub const PATH_TRADE_ROYALTY_RELATION_BIND: &str = "/v3/alipay/trade/royalty/relation/bind";
/// `POST /v3/alipay/trade/royalty/relation/unbind`
pub const PATH_TRADE_ROYALTY_RELATION_UNBIND: &str = "/v3/alipay/trade/royalty/relation/unbind";
/// `POST /v3/alipay/trade/royalty/relation/batchquery`
pub const PATH_TRADE_ROYALTY_RELATION_BATCH_QUERY: &str = "/v3/alipay/trade/royalty/relation/batchquery";
/// `GET /v3/alipay/trade/royalty/rate/query`
pub const PATH_TRADE_ROYALTY_RATE_QUERY: &str = "/v3/alipay/trade/royalty/rate/query";
/// `GET /v3/alipay/trade/order/onsettle/query`
pub const PATH_TRADE_ORDER_ONSETTLE_QUERY: &str = "/v3/alipay/trade/order/onsettle/query";
/// `POST /v3/alipay/trade/orderinfo/sync`
pub const PATH_TRADE_ORDERINFO_SYNC: &str = "/v3/alipay/trade/orderinfo/sync";
/// `POST /v3/alipay/fund/auth/operation/detail/query`
pub const PATH_FUND_AUTH_OPERATION_DETAIL_QUERY: &str = "/v3/alipay/fund/auth/operation/detail/query";
/// `POST /v3/alipay/fund/auth/order/freeze`
pub const PATH_FUND_AUTH_ORDER_FREEZE: &str = "/v3/alipay/fund/auth/order/freeze";
/// `POST /v3/alipay/fund/auth/order/unfreeze`
pub const PATH_FUND_AUTH_ORDER_UNFREEZE: &str = "/v3/alipay/fund/auth/order/unfreeze";
/// `POST /v3/alipay/fund/auth/order/voucher/create`
pub const PATH_FUND_AUTH_ORDER_VOUCHER_CREATE: &str = "/v3/alipay/fund/auth/order/voucher/create";
/// `GET /v3/alipay/fund/account/query`
pub const PATH_FUND_ACCOUNT_QUERY: &str = "/v3/alipay/fund/account/query";
/// `GET /v3/alipay/fund/quota/query`
pub const PATH_FUND_QUOTA_QUERY: &str = "/v3/alipay/fund/quota/query";
/// `POST /v3/alipay/fund/trans/multistep/transfer`
pub const PATH_FUND_TRANS_MULTISTEP_TRANSFER: &str = "/v3/alipay/fund/trans/multistep/transfer";
/// `POST /v3/alipay/fund/trans/multistep/query`
pub const PATH_FUND_TRANS_MULTISTEP_QUERY: &str = "/v3/alipay/fund/trans/multistep/query";
/// `POST /v3/alipay/fund/trans/refund`
pub const PATH_FUND_TRANS_REFUND: &str = "/v3/alipay/fund/trans/refund";
/// `POST /v3/datadigital/fincloud/generalsaas/face/verification/initialize`
pub const PATH_FACE_VERIFICATION_INITIALIZE: &str =
  "/v3/datadigital/fincloud/generalsaas/face/verification/initialize";
/// `GET /v3/datadigital/fincloud/generalsaas/face/verification/query`
pub const PATH_FACE_VERIFICATION_QUERY: &str = "/v3/datadigital/fincloud/generalsaas/face/verification/query";
/// `POST /v3/datadigital/fincloud/generalsaas/face/certify/initialize`
pub const PATH_FACE_CERTIFY_INITIALIZE: &str = "/v3/datadigital/fincloud/generalsaas/face/certify/initialize";
/// `POST /v3/datadigital/fincloud/generalsaas/face/certify/verify`
pub const PATH_FACE_CERTIFY_VERIFY: &str = "/v3/datadigital/fincloud/generalsaas/face/certify/verify";
/// `GET /v3/datadigital/fincloud/generalsaas/face/certify/query`
pub const PATH_FACE_CERTIFY_QUERY: &str = "/v3/datadigital/fincloud/generalsaas/face/certify/query";
/// `POST /v3/datadigital/fincloud/generalsaas/face/source/certify`
pub const PATH_FACE_SOURCE_CERTIFY: &str = "/v3/datadigital/fincloud/generalsaas/face/source/certify";
/// `POST /v3/datadigital/fincloud/generalsaas/face/check/initialize`
pub const PATH_FACE_CHECK_INITIALIZE: &str = "/v3/datadigital/fincloud/generalsaas/face/check/initialize";
/// `GET /v3/datadigital/fincloud/generalsaas/face/check/query`
pub const PATH_FACE_CHECK_QUERY: &str = "/v3/datadigital/fincloud/generalsaas/face/check/query";
/// `POST /v3/datadigital/fincloud/generalsaas/twometa/check`
pub const PATH_ID_CARD_TWO_META_CHECK: &str = "/v3/datadigital/fincloud/generalsaas/twometa/check";
/// `POST /v3/datadigital/fincloud/generalsaas/bankcard/check`
pub const PATH_BANK_CARD_CHECK: &str = "/v3/datadigital/fincloud/generalsaas/bankcard/check";
/// `POST /v3/datadigital/fincloud/generalsaas/mobilethreemeta/simple/check`
pub const PATH_MOBILE_THREE_META_SIMPLE_CHECK: &str =
  "/v3/datadigital/fincloud/generalsaas/mobilethreemeta/simple/check";
/// `POST /v3/datadigital/fincloud/generalsaas/mobilethreemeta/detail/check`
pub const PATH_MOBILE_THREE_META_DETAIL_CHECK: &str =
  "/v3/datadigital/fincloud/generalsaas/mobilethreemeta/detail/check";
/// `POST /v3/datadigital/fincloud/generalsaas/ocr/server/detect`
pub const PATH_OCR_SERVER_DETECT: &str = "/v3/datadigital/fincloud/generalsaas/ocr/server/detect";
/// `POST /v3/datadigital/fincloud/generalsaas/ocr/mobile/initialize`
pub const PATH_OCR_MOBILE_INITIALIZE: &str = "/v3/datadigital/fincloud/generalsaas/ocr/mobile/initialize";
/// `PUT /v3/zhima/credit/pe/zmgo/preorder/create`
pub const PATH_ZHIMA_ZMGO_PREORDER_CREATE: &str = "/v3/zhima/credit/pe/zmgo/preorder/create";
/// `POST /v3/zhima/merchant/zmgo/cumulate/sync`
pub const PATH_ZHIMA_ZMGO_CUMULATE_SYNC: &str = "/v3/zhima/merchant/zmgo/cumulate/sync";
/// `GET /v3/zhima/merchant/zmgo/cumulate/query`
pub const PATH_ZHIMA_ZMGO_CUMULATE_QUERY: &str = "/v3/zhima/merchant/zmgo/cumulate/query";
/// `POST /v3/zhima/credit/pe/zmgo/settle/apply`
pub const PATH_ZHIMA_ZMGO_SETTLE_APPLY: &str = "/v3/zhima/credit/pe/zmgo/settle/apply";
/// `POST /v3/zhima/credit/pe/zmgo/settle/refund`
pub const PATH_ZHIMA_ZMGO_SETTLE_REFUND: &str = "/v3/zhima/credit/pe/zmgo/settle/refund";
/// `GET /v3/zhima/credit/pe/zmgo/agreement/query`
pub const PATH_ZHIMA_ZMGO_AGREEMENT_QUERY: &str = "/v3/zhima/credit/pe/zmgo/agreement/query";
/// `POST /v3/zhima/credit/pe/zmgo/agreement/unsign`
pub const PATH_ZHIMA_ZMGO_AGREEMENT_UNSIGN: &str = "/v3/zhima/credit/pe/zmgo/agreement/unsign";
/// `POST /v3/zhima/merchant/zmgo/template/create`
pub const PATH_ZHIMA_ZMGO_TEMPLATE_CREATE: &str = "/v3/zhima/merchant/zmgo/template/create";
/// `GET /v3/zhima/merchant/zmgo/template/query`
pub const PATH_ZHIMA_ZMGO_TEMPLATE_QUERY: &str = "/v3/zhima/merchant/zmgo/template/query";
/// `POST /v3/alipay/data/dataservice/ad/conversion/upload`
pub const PATH_AD_CONVERSION_UPLOAD: &str = "/v3/alipay/data/dataservice/ad/conversion/upload";
/// `POST /v3/alipay/data/dataservice/ad/reportdata/query`
pub const PATH_AD_REPORTDATA_QUERY: &str = "/v3/alipay/data/dataservice/ad/reportdata/query";
/// `GET /v3/alipay/data/dataservice/ad/promotepage/batchquery`
pub const PATH_AD_PROMOTEPAGE_BATCH_QUERY: &str = "/v3/alipay/data/dataservice/ad/promotepage/batchquery";
/// `GET /v3/alipay/data/dataservice/ad/promotepage/download`
pub const PATH_AD_PROMOTEPAGE_DOWNLOAD: &str = "/v3/alipay/data/dataservice/ad/promotepage/download";
/// `POST /v3/alipay/data/dataservice/xlight/task/query`
pub const PATH_XLIGHT_TASK_QUERY: &str = "/v3/alipay/data/dataservice/xlight/task/query";
/// `POST /v3/alipay/data/dataservice/ad/consumehistory/query`
pub const PATH_AD_CONSUMEHISTORY_QUERY: &str = "/v3/alipay/data/dataservice/ad/consumehistory/query";
/// `POST /v3/alipay/data/dataservice/product/landinginfo/createormodify`
pub const PATH_PRODUCT_LANDINGINFO_CREATE_OR_MODIFY: &str =
  "/v3/alipay/data/dataservice/product/landinginfo/createormodify";
/// `POST /v3/alipay/data/dataservice/product/landinginfo/query`
pub const PATH_PRODUCT_LANDINGINFO_QUERY: &str = "/v3/alipay/data/dataservice/product/landinginfo/query";
/// `POST /v3/alipay/data/dataservice/ad/agentreportdata/query`
pub const PATH_AD_AGENTREPORTDATA_QUERY: &str = "/v3/alipay/data/dataservice/ad/agentreportdata/query";
/// `POST /v3/ant/merchant/shop`
pub const PATH_ANT_MERCHANT_SHOP: &str = "/v3/ant/merchant/shop";
/// `PATCH /v3/ant/merchant/shop/close`
pub const PATH_ANT_MERCHANT_SHOP_CLOSE: &str = "/v3/ant/merchant/shop/close";
/// `GET /v3/ant/merchant/order/{order_id}`
pub const PATH_ANT_MERCHANT_ORDER: &str = "/v3/ant/merchant/order";
/// `GET /v3/ant/merchant/shop/pagequery`
pub const PATH_ANT_MERCHANT_SHOP_PAGE_QUERY: &str = "/v3/ant/merchant/shop/pagequery";
/// `POST /v3/ant/merchant/indirect/image`
pub const PATH_ANT_MERCHANT_INDIRECT_IMAGE: &str = "/v3/ant/merchant/indirect/image";
/// `GET /v3/ant/merchant/mcc/query`
pub const PATH_ANT_MERCHANT_MCC_QUERY: &str = "/v3/ant/merchant/mcc/query";
/// `POST /v3/ant/merchant/expand/shop/receiptaccount/save`
pub const PATH_ANT_MERCHANT_SHOP_RECEIPT_ACCOUNT_SAVE: &str =
  "/v3/ant/merchant/expand/shop/receiptaccount/save";
/// `POST /v3/alipay/open/mini/version/audited/cancel`
pub const PATH_MINI_VERSION_AUDITED_CANCEL: &str = "/v3/alipay/open/mini/version/audited/cancel";
/// `POST /v3/alipay/open/mini/version/gray/online`
pub const PATH_MINI_VERSION_GRAY_ONLINE: &str = "/v3/alipay/open/mini/version/gray/online";
/// `POST /v3/alipay/open/mini/version/gray/cancel`
pub const PATH_MINI_VERSION_GRAY_CANCEL: &str = "/v3/alipay/open/mini/version/gray/cancel";
/// `POST /v3/alipay/open/mini/version/online`
pub const PATH_MINI_VERSION_ONLINE: &str = "/v3/alipay/open/mini/version/online";
/// `POST /v3/alipay/open/mini/version/offline`
pub const PATH_MINI_VERSION_OFFLINE: &str = "/v3/alipay/open/mini/version/offline";
/// `POST /v3/alipay/open/mini/version/rollback`
pub const PATH_MINI_VERSION_ROLLBACK: &str = "/v3/alipay/open/mini/version/rollback";
/// `POST /v3/alipay/open/mini/version/delete`
pub const PATH_MINI_VERSION_DELETE: &str = "/v3/alipay/open/mini/version/delete";
/// `POST /v3/alipay/open/mini/version/audit/apply`
pub const PATH_MINI_VERSION_AUDIT_APPLY: &str = "/v3/alipay/open/mini/version/audit/apply";
/// `POST /v3/alipay/open/mini/version/upload`
pub const PATH_MINI_VERSION_UPLOAD: &str = "/v3/alipay/open/mini/version/upload";
/// `GET /v3/alipay/open/mini/template/usage/query`
pub const PATH_MINI_TEMPLATE_USAGE_QUERY: &str = "/v3/alipay/open/mini/template/usage/query";
/// `GET /v3/alipay/open/mini/version/build/query`
pub const PATH_MINI_VERSION_BUILD_QUERY: &str = "/v3/alipay/open/mini/version/build/query";
/// `GET /v3/alipay/open/mini/version/detail/query`
pub const PATH_MINI_VERSION_DETAIL_QUERY: &str = "/v3/alipay/open/mini/version/detail/query";
/// `GET /v3/alipay/open/mini/version/list/query`
pub const PATH_MINI_VERSION_LIST_QUERY: &str = "/v3/alipay/open/mini/version/list/query";
/// `POST /v3/alipay/open/mini/experience/create`
pub const PATH_MINI_EXPERIENCE_CREATE: &str = "/v3/alipay/open/mini/experience/create";
/// `GET /v3/alipay/open/mini/experience/query`
pub const PATH_MINI_EXPERIENCE_QUERY: &str = "/v3/alipay/open/mini/experience/query";
/// `POST /v3/alipay/open/mini/experience/cancel`
pub const PATH_MINI_EXPERIENCE_CANCEL: &str = "/v3/alipay/open/mini/experience/cancel";
/// `POST /v3/alipay/merchant/qipan/crowd/create`
pub const PATH_MERCHANT_QIPAN_CROWD_CREATE: &str = "/v3/alipay/merchant/qipan/crowd/create";
/// `POST /v3/alipay/merchant/qipan/crowduser/add`
pub const PATH_MERCHANT_QIPAN_CROWD_USER_ADD: &str = "/v3/alipay/merchant/qipan/crowduser/add";
/// `POST /v3/alipay/merchant/qipan/crowduser/delete`
pub const PATH_MERCHANT_QIPAN_CROWD_USER_DELETE: &str = "/v3/alipay/merchant/qipan/crowduser/delete";
/// `GET /v3/alipay/marketing/qipan/tagbase/query`
pub const PATH_MARKETING_QIPAN_TAG_BASE_QUERY: &str = "/v3/alipay/marketing/qipan/tagbase/query";
/// `GET /v3/alipay/marketing/qipan/operationnode/query`
pub const PATH_MARKETING_QIPAN_TAG_QUERY: &str = "/v3/alipay/marketing/qipan/operationnode/query";
/// `POST /v3/alipay/merchant/qipan/crowd/batchquery`
pub const PATH_MARKETING_QIPAN_CROWD_BATCH_QUERY: &str = "/v3/alipay/merchant/qipan/crowd/batchquery";
/// `GET /v3/alipay/merchant/qipan/crowd/query`
pub const PATH_MARKETING_QIPAN_CROWD_QUERY: &str = "/v3/alipay/merchant/qipan/crowd/query";
/// `POST /v3/alipay/merchant/qipan/crowd/modify`
pub const PATH_MARKETING_QIPAN_CROWD_MODIFY: &str = "/v3/alipay/merchant/qipan/crowd/modify";
/// `POST /v3/alipay/merchant/qipan/crowd/spread`
pub const PATH_MERCHANT_QIPAN_CROWD_SPREAD: &str = "/v3/alipay/merchant/qipan/crowd/spread";
/// `POST /v3/alipay/merchant/qipan/greyblackcrowd/create`
pub const PATH_MERCHANT_QIPAN_GREYBLACK_CROWD_CREATE: &str =
  "/v3/alipay/merchant/qipan/greyblackcrowd/create";
/// `POST /v3/alipay/merchant/qipan/greyblackcrowduser/add`
pub const PATH_MERCHANT_QIPAN_GREYBLACK_CROWD_USER_ADD: &str =
  "/v3/alipay/merchant/qipan/greyblackcrowduser/add";
/// `POST /v3/alipay/merchant/qipan/greyblackcrowduser/delete`
pub const PATH_MERCHANT_QIPAN_GREYBLACK_CROWD_USER_DELETE: &str =
  "/v3/alipay/merchant/qipan/greyblackcrowduser/delete";

/// `POST /v3/alipay/data/bill/ereceipt/apply`
pub const PATH_DATA_BILL_ERECEIPT_APPLY: &str = "/v3/alipay/data/bill/ereceipt/apply";
/// `GET /v3/alipay/data/bill/ereceipt/query`
pub const PATH_DATA_BILL_ERECEIPT_QUERY: &str = "/v3/alipay/data/bill/ereceipt/query";
/// `POST /v3/zoloz/authentication/smilepay/initialize`
pub const PATH_ZOLOZ_SMILEPAY_INITIALIZE: &str = "/v3/zoloz/authentication/smilepay/initialize";
/// `POST /v3/zoloz/authentication/customer/ftoken/query`
pub const PATH_ZOLOZ_CUSTOMER_FTOKEN_QUERY: &str = "/v3/zoloz/authentication/customer/ftoken/query";
/// `GET /v3/zhima/credit/payafteruse/creditagreement/query`
pub const PATH_ZHIMA_PAYAFTERUSE_AGREEMENT_QUERY: &str = "/v3/zhima/credit/payafteruse/creditagreement/query";
/// `POST /v3/zhima/credit/payafteruse/creditagreement/transfer`
pub const PATH_ZHIMA_PAYAFTERUSE_AGREEMENT_TRANSFER: &str =
  "/v3/zhima/credit/payafteruse/creditagreement/transfer";
/// `POST /v3/zhima/credit/payafteruse/creditbizorder/order`
pub const PATH_ZHIMA_PAYAFTERUSE_ORDER: &str = "/v3/zhima/credit/payafteruse/creditbizorder/order";
/// `GET /v3/zhima/credit/payafteruse/creditbizorder/query`
pub const PATH_ZHIMA_PAYAFTERUSE_ORDER_QUERY: &str = "/v3/zhima/credit/payafteruse/creditbizorder/query";
/// `POST /v3/zhima/credit/payafteruse/creditbizorder/finish`
pub const PATH_ZHIMA_PAYAFTERUSE_ORDER_FINISH: &str = "/v3/zhima/credit/payafteruse/creditbizorder/finish";
/// `POST /v3/alipay/open/auth/token/app`
pub const PATH_OPEN_AUTH_TOKEN_APP: &str = "/v3/alipay/open/auth/token/app";
/// `GET /v3/alipay/open/auth/token/app/query`
pub const PATH_OPEN_AUTH_TOKEN_APP_QUERY: &str = "/v3/alipay/open/auth/token/app/query";
/// `GET /v3/alipay/open/auth/app/aes/get`
pub const PATH_OPEN_AUTH_APP_AES_GET: &str = "/v3/alipay/open/auth/app/aes/get";
/// `POST /v3/alipay/open/auth/app/aes/set`
pub const PATH_OPEN_AUTH_APP_AES_SET: &str = "/v3/alipay/open/auth/app/aes/set";
/// `POST /v3/alipay/open/mini/qrcode/bind`
pub const PATH_MINI_QRCODE_BIND: &str = "/v3/alipay/open/mini/qrcode/bind";
/// `GET /v3/alipay/open/mini/qrcode/query`
pub const PATH_MINI_QRCODE_QUERY: &str = "/v3/alipay/open/mini/qrcode/query";
/// `POST /v3/alipay/open/mini/qrcode/unbind`
pub const PATH_MINI_QRCODE_UNBIND: &str = "/v3/alipay/open/mini/qrcode/unbind";
/// `GET /v3/alipay/open/mini/baseinfo/query`
pub const PATH_MINI_BASEINFO_QUERY: &str = "/v3/alipay/open/mini/baseinfo/query";
/// `POST /v3/alipay/open/mini/baseinfo/modify`
pub const PATH_MINI_BASEINFO_MODIFY: &str = "/v3/alipay/open/mini/baseinfo/modify";
/// `GET /v3/alipay/open/mini/baseinfo/name/check`
pub const PATH_MINI_BASEINFO_NAME_CHECK: &str = "/v3/alipay/open/mini/baseinfo/name/check";
/// `GET /v3/alipay/open/mini/category/query`
pub const PATH_MINI_CATEGORY_QUERY: &str = "/v3/alipay/open/mini/category/query";
/// `POST /v3/alipay/open/mini/tips/delivery/create`
pub const PATH_MINI_TIPS_DELIVERY_CREATE: &str = "/v3/alipay/open/mini/tips/delivery/create";
/// `POST /v3/alipay/open/mini/tips/delivery/modify`
pub const PATH_MINI_TIPS_DELIVERY_MODIFY: &str = "/v3/alipay/open/mini/tips/delivery/modify";
/// `GET /v3/alipay/open/mini/tips/delivery/query`
pub const PATH_MINI_TIPS_DELIVERY_QUERY: &str = "/v3/alipay/open/mini/tips/delivery/query";
/// `POST /v3/alipay/open/mini/tips/delivery/batchquery`
pub const PATH_MINI_TIPS_DELIVERY_BATCH_QUERY: &str = "/v3/alipay/open/mini/tips/delivery/batchquery";
/// `GET /v3/alipay/open/mini/tips/statistic/query`
pub const PATH_MINI_TIPS_STATISTIC_QUERY: &str = "/v3/alipay/open/mini/tips/statistic/query";
/// `POST /v3/alipay/fund/trans/pay`
pub const PATH_FUND_TRANS_PAY: &str = "/v3/alipay/fund/trans/pay";
/// `POST /v3/alipay/fund/trans/toaccount/transfer`
pub const PATH_FUND_TRANS_TOACCOUNT_TRANSFER: &str = "/v3/alipay/fund/trans/toaccount/transfer";
/// `GET /v3/alipay/fund/trans/order/query`
pub const PATH_FUND_TRANS_ORDER_QUERY: &str = "/v3/alipay/fund/trans/order/query";
/// `GET /v3/alipay/fund/trans/payee/bind/query`
pub const PATH_FUND_TRANS_PAYEE_BIND_QUERY: &str = "/v3/alipay/fund/trans/payee/bind/query";
/// `POST /v3/alipay/fund/accountbook/create`
pub const PATH_FUND_ACCOUNTBOOK_CREATE: &str = "/v3/alipay/fund/accountbook/create";
/// `GET /v3/alipay/fund/accountbook/query`
pub const PATH_FUND_ACCOUNTBOOK_QUERY: &str = "/v3/alipay/fund/accountbook/query";
/// `POST /v3/alipay/fund/accountbook/notify/subscribe`
pub const PATH_FUND_ACCOUNTBOOK_NOTIFY_SUBSCRIBE: &str = "/v3/alipay/fund/accountbook/notify/subscribe";
/// `POST /v3/alipay/fund/accountbook/notify/unsubscribe`
pub const PATH_FUND_ACCOUNTBOOK_NOTIFY_UNSUBSCRIBE: &str = "/v3/alipay/fund/accountbook/notify/unsubscribe";
/// `GET /v3/alipay/fund/accountbook/notify/query`
pub const PATH_FUND_ACCOUNTBOOK_NOTIFY_QUERY: &str = "/v3/alipay/fund/accountbook/notify/query";

/// Alipay OpenAPI v3 client.
///
/// Uses the same [`AlipayConfig`] as the openapi v2 client, so both clients
/// can share keys, certificate serial numbers and the default `notify_url`.
/// Cloning is cheap: the inner HTTP client and parsed keys are shared.
#[derive(Clone)]
pub struct AlipayV3Client {
  config: AlipayConfig,
  http: HttpClient,
}

impl std::fmt::Debug for AlipayV3Client {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("AlipayV3Client")
      .field("config", &self.config)
      .finish_non_exhaustive()
  }
}

impl AlipayV3Client {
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

  /// Execute an arbitrary v3 API call and return the parsed JSON body.
  ///
  /// - `method`: HTTP method (`GET`, `POST`, `PUT`, `PATCH`, `DELETE`).
  /// - `path`: path beginning with `/v3/`.
  /// - `query`: query parameters (encoded in sorted order).
  /// - `body`: JSON body for POST / PUT / PATCH / DELETE requests.
  ///
  /// An `alipay-app-auth-token` key inside a JSON object body is moved to the
  /// request header (matching gopay's `HeaderAppAuthToken` behaviour).
  pub async fn execute(
    &self,
    method: &str,
    path: &str,
    query: &BTreeMap<String, String>,
    body: Option<&Value>,
  ) -> Result<Value> {
    let method = parse_method(method)?;
    self.send(method, path, query, body.cloned()).await
  }

  /// Execute a typed v3 API call.
  pub async fn call<T: DeserializeOwned>(
    &self,
    method: &str,
    path: &str,
    query: &BTreeMap<String, String>,
    body: Option<&Value>,
  ) -> Result<T> {
    let value = self.execute(method, path, query, body).await?;
    Ok(serde_json::from_value(value)?)
  }

  async fn post_json<T: DeserializeOwned>(&self, path: &str, body: &Value) -> Result<T> {
    let query = BTreeMap::new();
    self.call("POST", path, &query, Some(body)).await
  }

  async fn get_query<T: DeserializeOwned>(&self, path: &str, query: &BTreeMap<String, String>) -> Result<T> {
    self.call("GET", path, query, None).await
  }

  async fn patch_json<T: DeserializeOwned>(&self, path: &str, body: &Value) -> Result<T> {
    let query = BTreeMap::new();
    self.call("PATCH", path, &query, Some(body)).await
  }

  async fn put_json<T: DeserializeOwned>(&self, path: &str, body: &Value) -> Result<T> {
    let query = BTreeMap::new();
    self.call("PUT", path, &query, Some(body)).await
  }

  async fn post_query<T: DeserializeOwned>(
    &self,
    path: &str,
    query: &BTreeMap<String, String>,
    body: &Value,
  ) -> Result<T> {
    self.call("POST", path, query, Some(body)).await
  }

  /// Send a signed `multipart/form-data` POST with a JSON `data` part and a
  /// binary file part.
  ///
  /// The `data` JSON text is what gets signed (matching the official SDKs);
  /// the multipart body carries `data` as an `application/json` part and the
  /// file as the named binary part.
  async fn post_multipart<T: DeserializeOwned>(
    &self,
    path: &str,
    data: &Value,
    file_field: &str,
    file_name: &str,
    content_type: &str,
    file_bytes: &[u8],
  ) -> Result<T> {
    let parts = [MultipartFile {
      field: file_field,
      file_name,
      content_type,
      bytes: file_bytes,
    }];
    self.post_multipart_parts(path, data, &parts).await
  }

  /// Send a signed `multipart/form-data` POST with a JSON `data` part and one
  /// or more binary file parts.
  async fn post_multipart_parts<T: DeserializeOwned>(
    &self,
    path: &str,
    data: &Value,
    files: &[MultipartFile<'_>],
  ) -> Result<T> {
    let mut app_auth_token = self.config.app_auth_token.clone();
    let data = match data.clone() {
      Value::Object(mut map) => {
        if let Some(token) = map
          .remove(HEADER_APP_AUTH_TOKEN)
          .and_then(|value| value.as_str().map(str::to_string))
        {
          app_auth_token = Some(token);
        }
        Value::Object(map)
      }
      other => other,
    };
    let data_text = serde_json::to_string(&data)?;
    let uri = path.to_string();
    let timestamp = Utc::now().timestamp_millis().to_string();
    let nonce = random_string(32);
    let authorization = Authorization::new(&self.config.app_id, "POST", &uri, &data_text, &timestamp, &nonce)
      .app_cert_sn(self.config.app_cert_sn.as_deref())
      .app_auth_token(app_auth_token.as_deref());
    let header = authorization_header(&self.config.signer, &authorization)?;

    let boundary = format!("rspay{}", random_string(24));
    let mut body = Vec::new();
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(b"Content-Disposition: form-data; name=\"data\"\r\n");
    body.extend_from_slice(b"Content-Type: application/json\r\n\r\n");
    body.extend_from_slice(data_text.as_bytes());
    body.extend_from_slice(b"\r\n");
    for file in files {
      body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
      body.extend_from_slice(
        format!(
          "Content-Disposition: form-data; name=\"{}\"; filename=\"{}\"\r\n",
          file.field, file.file_name
        )
        .as_bytes(),
      );
      body.extend_from_slice(format!("Content-Type: {}\r\n\r\n", file.content_type).as_bytes());
      body.extend_from_slice(file.bytes);
      body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());

    let mut headers = vec![
      (HEADER_AUTHORIZATION.to_string(), header),
      (
        HEADER_REQUEST_ID.to_string(),
        format!("{}-{}", random_string(21), Utc::now().timestamp()),
      ),
      (
        HEADER_SDK_VERSION.to_string(),
        format!("rspay/{}", env!("CARGO_PKG_VERSION")),
      ),
      ("Accept".to_string(), "application/json".to_string()),
      (
        "Content-Type".to_string(),
        format!("multipart/form-data; boundary={boundary}"),
      ),
    ];
    if let Some(token) = app_auth_token.as_deref().filter(|token| !token.is_empty()) {
      headers.push((HEADER_APP_AUTH_TOKEN.to_string(), token.to_string()));
    }
    let request = HttpRequest {
      method: reqwest::Method::POST,
      url: format!("{}{}", self.config.v3_base_url, uri),
      headers,
      body: Some(body),
    };
    let response = self.http.send(request).await?;
    let timestamp = response.header(HEADER_TIMESTAMP).unwrap_or_default().to_string();
    let nonce = response.header(HEADER_NONCE).unwrap_or_default().to_string();
    let signature = response.header(HEADER_SIGNATURE).unwrap_or_default().to_string();
    let text = response.text();
    if response.is_success() {
      if self.config.verify_sync_response && !(response.status == 204 && text.trim().is_empty()) {
        verify_response(&self.config.verifier, &timestamp, &nonce, &text, &signature)?;
      }
      if text.trim().is_empty() {
        return Ok(serde_json::from_value(Value::Null)?);
      }
      let value: Value = serde_json::from_str(&text)?;
      return Ok(serde_json::from_value(value)?);
    }
    if self.config.verify_sync_response && !signature.is_empty() {
      verify_response(&self.config.verifier, &timestamp, &nonce, &text, &signature)?;
    }
    let error: ErrorResponse = serde_json::from_str(&text).unwrap_or_else(|_| ErrorResponse {
      code: format!("HTTP_{}", response.status),
      message: truncate(&text, 512),
      ..ErrorResponse::default()
    });
    Err(Error::Channel(error.into_channel_error()))
  }

  async fn send(
    &self,
    method: reqwest::Method,
    path: &str,
    query: &BTreeMap<String, String>,
    body: Option<Value>,
  ) -> Result<Value> {
    let uri = if query.is_empty() {
      path.to_string()
    } else {
      format!("{path}?{}", encode_query(query))
    };
    let mut app_auth_token = self.config.app_auth_token.clone();
    let body_text = match body {
      Some(Value::Object(mut map)) => {
        if let Some(token) = map
          .remove(HEADER_APP_AUTH_TOKEN)
          .and_then(|value| value.as_str().map(str::to_string))
        {
          app_auth_token = Some(token);
        }
        serde_json::to_string(&Value::Object(map))?
      }
      Some(value) => serde_json::to_string(&value)?,
      None => String::new(),
    };

    let timestamp = Utc::now().timestamp_millis().to_string();
    let nonce = random_string(32);
    let authorization = Authorization::new(
      &self.config.app_id,
      method.as_str(),
      &uri,
      &body_text,
      &timestamp,
      &nonce,
    )
    .app_cert_sn(self.config.app_cert_sn.as_deref())
    .app_auth_token(app_auth_token.as_deref());
    let header = authorization_header(&self.config.signer, &authorization)?;

    let mut headers = vec![
      (HEADER_AUTHORIZATION.to_string(), header),
      (
        HEADER_REQUEST_ID.to_string(),
        format!("{}-{}", random_string(21), Utc::now().timestamp()),
      ),
      (
        HEADER_SDK_VERSION.to_string(),
        format!("rspay/{}", env!("CARGO_PKG_VERSION")),
      ),
      ("Accept".to_string(), "application/json".to_string()),
    ];
    if let Some(token) = app_auth_token.as_deref().filter(|token| !token.is_empty()) {
      headers.push((HEADER_APP_AUTH_TOKEN.to_string(), token.to_string()));
    }
    let request_body = if body_text.is_empty() {
      None
    } else {
      headers.push(("Content-Type".to_string(), "application/json".to_string()));
      Some(body_text.clone().into_bytes())
    };

    let url = format!("{}{}", self.config.v3_base_url, uri);
    let request = HttpRequest {
      method: method.clone(),
      url,
      headers,
      body: request_body,
    };
    let response = self.http.send(request).await?;
    let timestamp = response.header(HEADER_TIMESTAMP).unwrap_or_default().to_string();
    let nonce = response.header(HEADER_NONCE).unwrap_or_default().to_string();
    let signature = response.header(HEADER_SIGNATURE).unwrap_or_default().to_string();
    let text = response.text();

    if response.is_success() {
      let empty_no_content = response.status == 204 && text.trim().is_empty();
      if self.config.verify_sync_response && !empty_no_content {
        verify_response(&self.config.verifier, &timestamp, &nonce, &text, &signature)?;
      }
      if text.trim().is_empty() {
        return Ok(Value::Null);
      }
      let value: Value = serde_json::from_str(&text)?;
      return Ok(value);
    }

    // Non-2xx: verify the signature when Alipay provided one, then map the
    // error payload to `Error::Channel`.
    if self.config.verify_sync_response && !signature.is_empty() {
      verify_response(&self.config.verifier, &timestamp, &nonce, &text, &signature)?;
    }
    let error: ErrorResponse = serde_json::from_str(&text).unwrap_or_else(|_| ErrorResponse {
      code: format!("HTTP_{}", response.status),
      message: truncate(&text, 512),
      ..ErrorResponse::default()
    });
    Err(Error::Channel(error.into_channel_error()))
  }

  // ------------------------------------------------------------------
  // Business APIs — trade
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/trade/pay` — pay with the buyer's payment barcode.
  pub async fn trade_pay(&self, request: &TradePayRequest) -> Result<TradePayResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.auth_code.trim().is_empty() {
      return Err(Error::invalid_param("auth_code must not be empty"));
    }
    if request.scene.trim().is_empty() {
      return Err(Error::invalid_param("scene must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_PAY, &body).await
  }

  /// `POST /v3/alipay/trade/precreate` — generate a QR code for in-person payment.
  pub async fn trade_precreate(&self, request: &TradePrecreateRequest) -> Result<TradePrecreateResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.total_amount.trim().is_empty() {
      return Err(Error::invalid_param("total_amount must not be empty"));
    }
    if request.subject.trim().is_empty() {
      return Err(Error::invalid_param("subject must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_PRECREATE, &body).await
  }

  /// `POST /v3/alipay/trade/create` — create a trade and return its `trade_no`.
  pub async fn trade_create(&self, request: &TradeCreateRequest) -> Result<TradeCreateResponse> {
    if request.out_trade_no.trim().is_empty() {
      return Err(Error::invalid_param("out_trade_no must not be empty"));
    }
    if request.total_amount.trim().is_empty() {
      return Err(Error::invalid_param("total_amount must not be empty"));
    }
    if request.subject.trim().is_empty() {
      return Err(Error::invalid_param("subject must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_CREATE, &body).await
  }

  /// `POST /v3/alipay/trade/query` — query the trade state.
  pub async fn trade_query(&self, request: &TradeQueryRequest) -> Result<TradeQueryResponse> {
    if request.out_trade_no.is_none() && request.trade_no.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_QUERY, &body).await
  }

  /// `POST /v3/alipay/trade/close` — close an unpaid trade.
  pub async fn trade_close(&self, request: &TradeCloseRequest) -> Result<TradeCloseResponse> {
    if request.out_trade_no.is_none() && request.trade_no.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_CLOSE, &body).await
  }

  /// `POST /v3/alipay/trade/cancel` — cancel an unpaid trade or reverse a paid one.
  pub async fn trade_cancel(&self, request: &TradeCancelRequest) -> Result<TradeCancelResponse> {
    if request.out_trade_no.is_none() && request.trade_no.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_CANCEL, &body).await
  }

  /// `POST /v3/alipay/trade/refund` — refund a paid trade.
  pub async fn trade_refund(&self, request: &TradeRefundRequest) -> Result<TradeRefundResponse> {
    if request.out_trade_no.is_none() && request.trade_no.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    if request.refund_amount.trim().is_empty() {
      return Err(Error::invalid_param("refund_amount must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_REFUND, &body).await
  }

  /// `POST /v3/alipay/trade/fastpay/refund/query` — query a refund.
  pub async fn trade_refund_query(
    &self,
    request: &TradeFastPayRefundQueryRequest,
  ) -> Result<TradeFastPayRefundQueryResponse> {
    if request.out_trade_no.is_none() && request.trade_no.is_none() {
      return Err(Error::invalid_param(
        "out_trade_no and trade_no must not both be empty",
      ));
    }
    if request.out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_FASTPAY_REFUND_QUERY, &body).await
  }

  /// Build the signed order string for `alipay.trade.app.pay` (v2 gateway format).
  ///
  /// Per the Alipay v3 documentation, App / H5 / Page payments still use the
  /// v2 `gateway.do` signed URL protocol with the same keys and certificate
  /// serial numbers.
  pub fn trade_app_pay(&self, biz: &TradePageBiz) -> Result<String> {
    let mut biz = biz.clone();
    biz.product_code = "QUICK_MSECURITY_PAY".to_string();
    let value = serde_json::to_value(&biz)?;
    let overrides = notify_override(&self.config);
    let params = build_v2_params(&self.config, "alipay.trade.app.pay", Some(&value), &overrides)?;
    Ok(crate::sign::encode_url_params(&params))
  }

  /// Build the redirect URL for `alipay.trade.wap.pay` (mobile H5, v2 gateway format).
  pub fn trade_wap_pay(&self, biz: &TradePageBiz) -> Result<String> {
    let mut biz = biz.clone();
    biz.product_code = "QUICK_WAP_WAY".to_string();
    let value = serde_json::to_value(&biz)?;
    build_redirect_url_with(
      &self.config,
      "alipay.trade.wap.pay",
      &value,
      &notify_override(&self.config),
    )
  }

  /// Build the redirect URL for `alipay.trade.page.pay` (desktop page, v2 gateway format).
  pub fn trade_page_pay(&self, biz: &TradePageBiz) -> Result<String> {
    let mut biz = biz.clone();
    biz.product_code = "FAST_INSTANT_TRADE_PAY".to_string();
    let value = serde_json::to_value(&biz)?;
    build_redirect_url_with(
      &self.config,
      "alipay.trade.page.pay",
      &value,
      &notify_override(&self.config),
    )
  }

  // ------------------------------------------------------------------
  // Business APIs — settlement (分账)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/trade/order/settle` — settle (split) a paid trade.
  pub async fn trade_order_settle(
    &self,
    request: &TradeOrderSettleRequest,
  ) -> Result<TradeOrderSettleResponse> {
    if request.out_request_no.trim().is_empty() {
      return Err(Error::invalid_param("out_request_no must not be empty"));
    }
    if request.trade_no.trim().is_empty() {
      return Err(Error::invalid_param("trade_no must not be empty"));
    }
    if request.royalty_parameters.is_empty() {
      return Err(Error::invalid_param("royalty_parameters must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_TRADE_ORDER_SETTLE, &body).await
  }

  /// `GET /v3/alipay/trade/order/settle/query` — query a settlement request.
  pub async fn trade_order_settle_query(
    &self,
    request: &TradeOrderSettleQueryRequest,
  ) -> Result<TradeOrderSettleQueryResponse> {
    if request.settle_no.is_none() && (request.out_request_no.is_none() || request.trade_no.is_none()) {
      return Err(Error::invalid_param(
        "settle_no or both out_request_no and trade_no must be provided",
      ));
    }
    let mut query = BTreeMap::new();
    if let Some(settle_no) = request.settle_no.as_deref().filter(|s| !s.is_empty()) {
      query.insert("settle_no".to_string(), settle_no.to_string());
    }
    if let Some(out_request_no) = request.out_request_no.as_deref().filter(|s| !s.is_empty()) {
      query.insert("out_request_no".to_string(), out_request_no.to_string());
    }
    if let Some(trade_no) = request.trade_no.as_deref().filter(|s| !s.is_empty()) {
      query.insert("trade_no".to_string(), trade_no.to_string());
    }
    self.get_query(PATH_TRADE_ORDER_SETTLE_QUERY, &query).await
  }

  // ------------------------------------------------------------------
  // Business APIs — transfers (转账)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/fund/trans/uni/transfer` — single transfer.
  pub async fn fund_trans_uni_transfer(
    &self,
    request: &FundTransUniTransferRequest,
  ) -> Result<FundTransUniTransferResponse> {
    if request.out_biz_no.trim().is_empty() {
      return Err(Error::invalid_param("out_biz_no must not be empty"));
    }
    if request.trans_amount.trim().is_empty() {
      return Err(Error::invalid_param("trans_amount must not be empty"));
    }
    if request.product_code.trim().is_empty() {
      return Err(Error::invalid_param("product_code must not be empty"));
    }
    if request.payee_info.identity.trim().is_empty() {
      return Err(Error::invalid_param("payee_info.identity must not be empty"));
    }
    let body = serde_json::to_value(request)?;
    self.post_json(PATH_FUND_TRANS_UNI_TRANSFER, &body).await
  }

  /// `GET /v3/alipay/fund/trans/common/query` — query a transfer order.
  pub async fn fund_trans_common_query(
    &self,
    request: &FundTransCommonQueryRequest,
  ) -> Result<FundTransCommonQueryResponse> {
    if request.out_biz_no.is_none() && request.order_id.is_none() && request.pay_fund_order_id.is_none() {
      return Err(Error::invalid_param(
        "one of out_biz_no, order_id or pay_fund_order_id must be provided",
      ));
    }
    let mut query = BTreeMap::new();
    if let Some(product_code) = request.product_code.as_deref().filter(|s| !s.is_empty()) {
      query.insert("product_code".to_string(), product_code.to_string());
    }
    if let Some(biz_scene) = request.biz_scene.as_deref().filter(|s| !s.is_empty()) {
      query.insert("biz_scene".to_string(), biz_scene.to_string());
    }
    if let Some(out_biz_no) = request.out_biz_no.as_deref().filter(|s| !s.is_empty()) {
      query.insert("out_biz_no".to_string(), out_biz_no.to_string());
    }
    if let Some(order_id) = request.order_id.as_deref().filter(|s| !s.is_empty()) {
      query.insert("order_id".to_string(), order_id.to_string());
    }
    if let Some(pay_fund_order_id) = request.pay_fund_order_id.as_deref().filter(|s| !s.is_empty()) {
      query.insert("pay_fund_order_id".to_string(), pay_fund_order_id.to_string());
    }
    self.get_query(PATH_FUND_TRANS_COMMON_QUERY, &query).await
  }

  // ------------------------------------------------------------------
  // Business APIs — bills (对账单)
  // ------------------------------------------------------------------

  /// `GET /v3/alipay/data/dataservice/bill/downloadurl/query` — apply for a
  /// daily / monthly bill and return its temporary download URL.
  pub async fn bill_download_url_query(
    &self,
    request: &BillDownloadUrlQueryRequest,
  ) -> Result<BillDownloadUrlQueryResponse> {
    if request.bill_type.trim().is_empty() {
      return Err(Error::invalid_param("bill_type must not be empty"));
    }
    if request.bill_date.trim().is_empty() {
      return Err(Error::invalid_param("bill_date must not be empty"));
    }
    let mut query = BTreeMap::new();
    query.insert("bill_type".to_string(), request.bill_type.clone());
    query.insert("bill_date".to_string(), request.bill_date.clone());
    if let Some(smid) = request.smid.as_deref().filter(|s| !s.is_empty()) {
      query.insert("smid".to_string(), smid.to_string());
    }
    self.get_query(PATH_BILL_DOWNLOAD_URL_QUERY, &query).await
  }

  /// Download a bill file from the URL returned by [`Self::bill_download_url_query`].
  ///
  /// Alipay bill URLs are pre-signed and must be fetched without request signing.
  pub async fn download_bill(&self, download_url: &str) -> Result<Vec<u8>> {
    download_bill_file(&self.http, download_url).await
  }

  // ------------------------------------------------------------------
  // Business APIs — marketing: order voucher activities (商家券活动)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/marketing/ordervoucher/activity` — create an order
  /// voucher activity.
  pub async fn marketing_activity_order_voucher_create(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherCreateResponse> {
    validate_json_fields(
      &biz,
      &[
        "out_biz_no",
        "merchant_access_mode",
        "activity_base_info",
        "voucher_send_mode_info",
        "voucher_deduct_info",
        "voucher_available_scope_info",
        "voucher_use_rule_info",
        "voucher_customer_guide_info",
        "voucher_display_pattern_info",
      ],
    )?;
    self.post_json(PATH_MARKETING_ORDERVOUCHER_ACTIVITY, &biz).await
  }

  /// `POST /v3/alipay/marketing/ordervoucher/activity/{activity_id}/voucher/codedeposit`
  /// — deposit voucher codes into an order voucher activity.
  pub async fn marketing_activity_order_voucher_code_deposit(
    &self,
    activity_id: &str,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherCodeDepositResponse> {
    let activity_id = require_path_segment(activity_id, "activity_id")?;
    validate_json_fields(&biz, &["voucher_codes", "out_biz_no", "merchant_access_mode"])?;
    let path = format!("{PATH_MARKETING_ORDERVOUCHER_ACTIVITY}/{activity_id}/voucher/codedeposit");
    self.post_json(&path, &biz).await
  }

  /// `PATCH /v3/alipay/marketing/ordervoucher/activity/{activity_id}` — modify
  /// an order voucher activity.
  pub async fn marketing_activity_order_voucher_modify(
    &self,
    activity_id: &str,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherModifyResponse> {
    let activity_id = require_path_segment(activity_id, "activity_id")?;
    validate_json_fields(
      &biz,
      &["out_biz_no", "merchant_access_mode", "activity_base_info"],
    )?;
    let path = format!("{PATH_MARKETING_ORDERVOUCHER_ACTIVITY}/{activity_id}");
    self.patch_json(&path, &biz).await
  }

  /// `PATCH /v3/alipay/marketing/ordervoucher/activity/{activity_id}/stop` —
  /// stop an order voucher activity.
  pub async fn marketing_activity_order_voucher_stop(
    &self,
    activity_id: &str,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherStopResponse> {
    let activity_id = require_path_segment(activity_id, "activity_id")?;
    validate_json_fields(&biz, &["out_biz_no", "merchant_access_mode"])?;
    let path = format!("{PATH_MARKETING_ORDERVOUCHER_ACTIVITY}/{activity_id}/stop");
    self.patch_json(&path, &biz).await
  }

  /// `PATCH /v3/alipay/marketing/ordervoucher/activity/{activity_id}/append` —
  /// increase the voucher quantity of an order voucher activity.
  pub async fn marketing_activity_order_voucher_append(
    &self,
    activity_id: &str,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherAppendResponse> {
    let activity_id = require_path_segment(activity_id, "activity_id")?;
    validate_json_fields(&biz, &["out_biz_no", "merchant_access_mode", "voucher_quantity"])?;
    let path = format!("{PATH_MARKETING_ORDERVOUCHER_ACTIVITY}/{activity_id}/append");
    self.patch_json(&path, &biz).await
  }

  /// `POST /v3/alipay/marketing/ordervoucher/activity/{activity_id}/voucher/{voucher_code}/use`
  /// — mark a voucher code as used.
  pub async fn marketing_activity_order_voucher_use(
    &self,
    activity_id: &str,
    voucher_code: &str,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherUseResponse> {
    let activity_id = require_path_segment(activity_id, "activity_id")?;
    let voucher_code = require_path_segment(voucher_code, "voucher_code")?;
    validate_json_fields(&biz, &["biz_dt", "trade_channel", "total_fee", "out_biz_no"])?;
    let path = format!("{PATH_MARKETING_ORDERVOUCHER_ACTIVITY}/{activity_id}/voucher/{voucher_code}/use");
    self.post_json(&path, &biz).await
  }

  /// `POST /v3/alipay/marketing/ordervoucher/activity/{activity_id}/voucher/{voucher_code}/refund`
  /// — refund a voucher code.
  pub async fn marketing_activity_order_voucher_refund(
    &self,
    activity_id: &str,
    voucher_code: &str,
    biz: Value,
  ) -> Result<MarketingActivityOrderVoucherRefundResponse> {
    let activity_id = require_path_segment(activity_id, "activity_id")?;
    let voucher_code = require_path_segment(voucher_code, "voucher_code")?;
    validate_json_fields(&biz, &["biz_dt", "total_fee", "out_biz_no"])?;
    let path = format!("{PATH_MARKETING_ORDERVOUCHER_ACTIVITY}/{activity_id}/voucher/{voucher_code}/refund");
    self.post_json(&path, &biz).await
  }

  /// `POST /v3/alipay/marketing/activity/consult` — consult whether a user
  /// can receive activities.
  pub async fn marketing_activity_consult(&self, biz: Value) -> Result<MarketingActivityConsultResponse> {
    validate_json_fields(&biz, &["consult_activity_info_list", "merchant_access_mode"])?;
    self.post_json(PATH_MARKETING_ACTIVITY_CONSULT, &biz).await
  }

  /// `GET /v3/alipay/marketing/activity/ordervoucher/query` — query an order
  /// voucher activity.
  pub async fn marketing_activity_order_voucher_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<MarketingActivityOrderVoucherQueryResponse> {
    require_query_field(query, "activity_id")?;
    require_query_field(query, "merchant_access_mode")?;
    self
      .get_query(PATH_MARKETING_ACTIVITY_ORDERVOUCHER_QUERY, query)
      .await
  }

  /// `GET /v3/alipay/marketing/activity/{activity_id}` — query activity
  /// details.
  pub async fn marketing_activity_query(
    &self,
    activity_id: &str,
    query: &BTreeMap<String, String>,
  ) -> Result<MarketingActivityQueryResponse> {
    let activity_id = require_path_segment(activity_id, "activity_id")?;
    require_query_field(query, "merchant_access_mode")?;
    let path = format!("/v3/alipay/marketing/activity/{activity_id}");
    self.get_query(&path, query).await
  }

  /// `GET /v3/alipay/marketing/ordervoucher/activity/{activity_id}/voucher/codecount`
  /// — count the deposited voucher codes.
  pub async fn marketing_activity_order_voucher_code_count(
    &self,
    activity_id: &str,
    query: &BTreeMap<String, String>,
  ) -> Result<MarketingActivityOrderVoucherCodeCountResponse> {
    let activity_id = require_path_segment(activity_id, "activity_id")?;
    require_query_field(query, "merchant_access_mode")?;
    let path = format!("{PATH_MARKETING_ORDERVOUCHER_ACTIVITY}/{activity_id}/voucher/codecount");
    self.get_query(&path, query).await
  }

  /// `POST /v3/alipay/marketing/activity/batchquery` — list activities.
  pub async fn marketing_activity_batch_query(
    &self,
    biz: Value,
  ) -> Result<MarketingActivityBatchQueryResponse> {
    validate_json_fields(&biz, &["page_num", "page_size", "merchant_access_mode"])?;
    self.post_json(PATH_MARKETING_ACTIVITY_BATCH_QUERY, &biz).await
  }

  /// `GET /v3/alipay/marketing/activity/ordervoucher/user/batchqueryvoucher`
  /// — list a user's vouchers.
  ///
  /// Either `user_id` or `open_id` is required, and either `belong_merchant_id`
  /// or `sender_merchant_id` is required.
  pub async fn marketing_activity_query_user_batch_query_voucher(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<MarketingActivityQueryUserBatchQueryVoucherResponse> {
    require_query_field(query, "auth_token")?;
    require_query_field(query, "page_num")?;
    require_query_field(query, "page_size")?;
    require_query_field(query, "merchant_access_mode")?;
    require_any_query_field(query, &["user_id", "open_id"])?;
    require_any_query_field(query, &["belong_merchant_id", "sender_merchant_id"])?;
    self
      .get_query(PATH_MARKETING_ACTIVITY_USER_BATCH_QUERY_VOUCHER, query)
      .await
  }

  /// `GET /v3/alipay/marketing/activity/ordervoucher/user/voucher` — query a
  /// user's voucher detail.
  ///
  /// Either `user_id` or `open_id` is required, and either `voucher_id` or
  /// `voucher_code` is required.
  pub async fn marketing_activity_query_user_query_voucher(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<MarketingActivityQueryUserQueryVoucherResponse> {
    require_any_query_field(query, &["user_id", "open_id"])?;
    require_any_query_field(query, &["voucher_id", "voucher_code"])?;
    self
      .get_query(PATH_MARKETING_ACTIVITY_USER_QUERY_VOUCHER, query)
      .await
  }

  /// `GET /v3/alipay/marketing/activity/{activity_id}/app/batchquery` — list
  /// mini programs available to an activity.
  pub async fn marketing_activity_query_app_batch_query(
    &self,
    activity_id: &str,
    query: &BTreeMap<String, String>,
  ) -> Result<MarketingActivityQueryAppBatchQueryResponse> {
    let activity_id = require_path_segment(activity_id, "activity_id")?;
    require_query_field(query, "page_num")?;
    require_query_field(query, "page_size")?;
    require_query_field(query, "merchant_access_mode")?;
    let path = format!("/v3/alipay/marketing/activity/{activity_id}/app/batchquery");
    self.get_query(&path, query).await
  }

  /// `GET /v3/alipay/marketing/activity/{activity_id}/shop/batchquery` — list
  /// shops available to an activity.
  pub async fn marketing_activity_query_shop_batch_query(
    &self,
    activity_id: &str,
    query: &BTreeMap<String, String>,
  ) -> Result<MarketingActivityQueryShopBatchQueryResponse> {
    let activity_id = require_path_segment(activity_id, "activity_id")?;
    require_query_field(query, "page_num")?;
    require_query_field(query, "page_size")?;
    let path = format!("/v3/alipay/marketing/activity/{activity_id}/shop/batchquery");
    self.get_query(&path, query).await
  }

  /// `GET /v3/alipay/marketing/activity/{activity_id}/goods/batchquery` — list
  /// goods available to an activity.
  pub async fn marketing_activity_query_goods_batch_query(
    &self,
    activity_id: &str,
    query: &BTreeMap<String, String>,
  ) -> Result<MarketingActivityQueryGoodsBatchQueryResponse> {
    let activity_id = require_path_segment(activity_id, "activity_id")?;
    require_query_field(query, "page_num")?;
    require_query_field(query, "page_size")?;
    let path = format!("/v3/alipay/marketing/activity/{activity_id}/goods/batchquery");
    self.get_query(&path, query).await
  }

  // ------------------------------------------------------------------
  // Business APIs — marketing: activity delivery & material upload (v3)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/marketing/delivery` — create an activity delivery plan.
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
    self.post_json(PATH_MARKETING_DELIVERY, &biz).await
  }

  /// `POST /v3/alipay/marketing/delivery/{delivery_id}/query` — query an
  /// activity delivery plan.
  pub async fn marketing_activity_delivery_query(
    &self,
    delivery_id: &str,
    biz: Value,
  ) -> Result<MarketingActivityDeliveryQueryResponse> {
    let delivery_id = require_path_segment(delivery_id, "delivery_id")?;
    validate_json_fields(&biz, &["merchant_access_mode"])?;
    let path = format!("{PATH_MARKETING_DELIVERY}/{delivery_id}/query");
    self.post_json(&path, &biz).await
  }

  /// `PATCH /v3/alipay/marketing/delivery/{delivery_id}/stop` — stop an
  /// activity delivery plan.
  pub async fn marketing_activity_delivery_stop(
    &self,
    delivery_id: &str,
    biz: Value,
  ) -> Result<MarketingActivityDeliveryStopResponse> {
    let delivery_id = require_path_segment(delivery_id, "delivery_id")?;
    validate_json_fields(&biz, &["out_biz_no"])?;
    let path = format!("{PATH_MARKETING_DELIVERY}/{delivery_id}/stop");
    self.patch_json(&path, &biz).await
  }

  /// `POST /v3/alipay/marketing/material/image` — upload a marketing image
  /// resource as `multipart/form-data`.
  pub async fn marketing_material_image_upload(
    &self,
    data: Value,
    file_name: &str,
    content_type: &str,
    file_content: &[u8],
  ) -> Result<MarketingMaterialImageUploadResponse> {
    validate_json_fields(&data, &["file_key"])?;
    if file_name.trim().is_empty() {
      return Err(Error::invalid_param("file_name must not be empty"));
    }
    if file_content.is_empty() {
      return Err(Error::invalid_param("file_content must not be empty"));
    }
    self
      .post_multipart(
        PATH_MARKETING_MATERIAL_IMAGE,
        &data,
        "file_content",
        file_name,
        content_type,
        file_content,
      )
      .await
  }

  /// `POST /v3/alipay/offline/material/image/upload` — upload an offline
  /// store photo or video as `multipart/form-data`.
  pub async fn offline_material_image_upload(
    &self,
    data: Value,
    file_name: &str,
    content_type: &str,
    image_content: &[u8],
  ) -> Result<OfflineMaterialImageUploadResponse> {
    validate_json_fields(&data, &["image_type", "image_name"])?;
    if file_name.trim().is_empty() {
      return Err(Error::invalid_param("file_name must not be empty"));
    }
    if image_content.is_empty() {
      return Err(Error::invalid_param("image_content must not be empty"));
    }
    self
      .post_multipart(
        PATH_OFFLINE_MATERIAL_IMAGE_UPLOAD,
        &data,
        "image_content",
        file_name,
        content_type,
        image_content,
      )
      .await
  }

  /// `POST /v3/alipay/merchant/item/file/upload` — upload a merchant item
  /// image as `multipart/form-data`.
  pub async fn merchant_item_file_upload(
    &self,
    data: Value,
    file_name: &str,
    content_type: &str,
    file_content: &[u8],
  ) -> Result<MerchantItemFileUploadResponse> {
    validate_json_fields(&data, &["scene"])?;
    if file_name.trim().is_empty() {
      return Err(Error::invalid_param("file_name must not be empty"));
    }
    if file_content.is_empty() {
      return Err(Error::invalid_param("file_content must not be empty"));
    }
    self
      .post_multipart(
        PATH_MERCHANT_ITEM_FILE_UPLOAD,
        &data,
        "file_content",
        file_name,
        content_type,
        file_content,
      )
      .await
  }

  // ------------------------------------------------------------------
  // Business APIs — marketing: cash campaigns (现金红包 / v3)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/marketing/campaign/cash/create` — create a cash red
  /// packet campaign.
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
      ],
    )?;
    self.post_json(PATH_MARKETING_CAMPAIGN_CASH_CREATE, &biz).await
  }

  /// `POST /v3/alipay/marketing/campaign/cash/trigger` — trigger a cash red
  /// packet campaign.
  pub async fn marketing_campaign_cash_trigger(
    &self,
    biz: Value,
  ) -> Result<MarketingCampaignCashTriggerResponse> {
    validate_json_fields(&biz, &["crowd_no"])?;
    self.post_json(PATH_MARKETING_CAMPAIGN_CASH_TRIGGER, &biz).await
  }

  /// `POST /v3/alipay/marketing/campaign/cash/status/modify` — modify a cash
  /// campaign status.
  pub async fn marketing_campaign_cash_status_modify(
    &self,
    biz: Value,
  ) -> Result<MarketingCampaignCashStatusModifyResponse> {
    validate_json_fields(&biz, &["crowd_no", "camp_status"])?;
    self
      .post_json(PATH_MARKETING_CAMPAIGN_CASH_STATUS_MODIFY, &biz)
      .await
  }

  /// `GET /v3/alipay/marketing/campaign/cash/list/query` — list cash
  /// campaigns.
  pub async fn marketing_campaign_cash_list_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<MarketingCampaignCashListQueryResponse> {
    require_query_field(query, "page_size")?;
    require_query_field(query, "page_index")?;
    self
      .get_query(PATH_MARKETING_CAMPAIGN_CASH_LIST_QUERY, query)
      .await
  }

  /// `GET /v3/alipay/marketing/campaign/cash/detail/query` — query cash
  /// campaign details.
  pub async fn marketing_campaign_cash_detail_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<MarketingCampaignCashDetailQueryResponse> {
    require_query_field(query, "crowd_no")?;
    self
      .get_query(PATH_MARKETING_CAMPAIGN_CASH_DETAIL_QUERY, query)
      .await
  }

  /// `POST /v3/alipay/marketing/campaign/order/voucher/consult` — consult
  /// available vouchers for an order.
  ///
  /// `auth_token` is a query parameter (and is also included in the signed
  /// URI); `scene_code` and `order_amount` stay in the JSON body.
  pub async fn marketing_campaign_order_voucher_consult(
    &self,
    biz: Value,
  ) -> Result<MarketingCampaignOrderVoucherConsultResponse> {
    validate_json_fields(&biz, &["scene_code", "order_amount"])?;
    let auth_token =
      json_str(&biz, "auth_token").ok_or_else(|| Error::invalid_param("auth_token must not be empty"))?;
    let mut query = BTreeMap::new();
    query.insert("auth_token".to_string(), auth_token);
    self
      .post_query(PATH_MARKETING_CAMPAIGN_ORDER_VOUCHER_CONSULT, &query, &biz)
      .await
  }

  // ------------------------------------------------------------------
  // Business APIs — marketing: member cards (会员卡 / v3)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/marketing/card/template/create` — create a member card
  /// template.
  pub async fn marketing_card_template_create(
    &self,
    biz: Value,
  ) -> Result<MarketingCardTemplateCreateResponse> {
    validate_json_fields(&biz, &["request_id", "template_style_info"])?;
    self.post_json(PATH_MARKETING_CARD_TEMPLATE_CREATE, &biz).await
  }

  /// `GET /v3/alipay/marketing/card/template/query` — query a member card
  /// template.
  pub async fn marketing_card_template_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<MarketingCardTemplateQueryResponse> {
    require_query_field(query, "template_id")?;
    self.get_query(PATH_MARKETING_CARD_TEMPLATE_QUERY, query).await
  }

  /// `POST /v3/alipay/marketing/card/template/modify` — modify a member card
  /// template.
  pub async fn marketing_card_template_modify(
    &self,
    biz: Value,
  ) -> Result<MarketingCardTemplateModifyResponse> {
    validate_json_fields(&biz, &["request_id", "template_id", "template_style_info"])?;
    self.post_json(PATH_MARKETING_CARD_TEMPLATE_MODIFY, &biz).await
  }

  /// `POST /v3/alipay/marketing/card/formtemplate/set` — configure the member
  /// card opening form template.
  pub async fn marketing_card_form_template_set(
    &self,
    biz: Value,
  ) -> Result<MarketingCardFormTemplateSetResponse> {
    validate_json_fields(&biz, &["template_id", "fields"])?;
    self.post_json(PATH_MARKETING_CARD_FORM_TEMPLATE_SET, &biz).await
  }

  /// `POST /v3/alipay/marketing/card/query` — query a member card.
  pub async fn marketing_card_query(&self, biz: Value) -> Result<MarketingCardQueryResponse> {
    validate_json_fields(&biz, &["target_card_no_type", "target_card_no"])?;
    self.post_json(PATH_MARKETING_CARD_QUERY, &biz).await
  }

  /// `POST /v3/alipay/marketing/card/update` — update a member card.
  pub async fn marketing_card_update(&self, biz: Value) -> Result<MarketingCardUpdateResponse> {
    validate_json_fields(
      &biz,
      &["target_card_no_type", "target_card_no", "occur_time", "card_info"],
    )?;
    self.post_json(PATH_MARKETING_CARD_UPDATE, &biz).await
  }

  /// `DELETE /v3/alipay/marketing/card/delete` — delete a member card.
  ///
  /// The parameters are sent in the query string and signed with the `DELETE`
  /// method.
  pub async fn marketing_card_delete(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<MarketingCardDeleteResponse> {
    for key in [
      "out_serial_no",
      "target_card_no",
      "target_card_no_type",
      "reason_code",
    ] {
      require_query_field(query, key)?;
    }
    self.call("DELETE", PATH_MARKETING_CARD_DELETE, query, None).await
  }

  /// `POST /v3/alipay/marketing/card/message/notify` — send a member card
  /// message notification.
  pub async fn marketing_card_message_notify(
    &self,
    biz: Value,
  ) -> Result<MarketingCardMessageNotifyResponse> {
    validate_json_fields(&biz, &["target_card_no_type", "target_card_no", "occur_time"])?;
    self.post_json(PATH_MARKETING_CARD_MESSAGE_NOTIFY, &biz).await
  }

  // ------------------------------------------------------------------
  // Business APIs — member / user / agreement (会员 / 用户 / 协议)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/system/oauth/token` — exchange an authorization code or
  /// refresh token for an access token.
  pub async fn system_oauth_token(&self, biz: Value) -> Result<SystemOauthTokenResponse> {
    validate_json_fields(&biz, &["grant_type"])?;
    self.post_json(PATH_SYSTEM_OAUTH_TOKEN, &biz).await
  }

  /// `POST /v3/alipay/user/certify/open/initialize` — initialize an identity
  /// certification session.
  pub async fn user_certify_open_initialize(&self, biz: Value) -> Result<UserCertifyOpenInitializeResponse> {
    validate_json_fields(&biz, &["outer_order_no", "biz_code", "identity_param"])?;
    self.post_json(PATH_USER_CERTIFY_OPEN_INITIALIZE, &biz).await
  }

  /// `GET /v3/alipay/user/certify/open/query` — query an identity
  /// certification record.
  pub async fn user_certify_open_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<UserCertifyOpenQueryResponse> {
    require_query_field(query, "certify_id")?;
    self.get_query(PATH_USER_CERTIFY_OPEN_QUERY, query).await
  }

  /// `POST /v3/alipay/user/info/share` — query Alipay member profile info.
  ///
  /// `auth_token` is a query parameter (and part of the signed URI).
  pub async fn user_info_share(&self, biz: Value) -> Result<UserInfoShareResponse> {
    let auth_token =
      json_str(&biz, "auth_token").ok_or_else(|| Error::invalid_param("auth_token must not be empty"))?;
    let mut query = BTreeMap::new();
    query.insert("auth_token".to_string(), auth_token);
    self.post_query(PATH_USER_INFO_SHARE, &query, &biz).await
  }

  /// `GET /v3/alipay/open/auth/userauth/relationship/query` — query user
  /// authorization relationships.
  pub async fn user_auth_relationship_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<UserAuthRelationshipQueryResponse> {
    require_query_field(query, "scopes")?;
    self.get_query(PATH_USER_AUTH_RELATIONSHIP_QUERY, query).await
  }

  /// `POST /v3/alipay/user/deloauth/detail/query` — query de-authorization
  /// details.
  pub async fn user_del_oauth_detail_query(&self, biz: Value) -> Result<UserDelOauthDetailQueryResponse> {
    validate_json_fields(&biz, &["date", "limit", "offset"])?;
    self.post_json(PATH_USER_DELOAUTH_DETAIL_QUERY, &biz).await
  }

  /// `GET /v3/alipay/user/agreement/query` — query a withholding agreement.
  pub async fn user_agreement_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<UserAgreementQueryResponse> {
    require_any_query_field(query, &["alipay_user_id", "alipay_open_id"])?;
    self.get_query(PATH_USER_AGREEMENT_QUERY, query).await
  }

  /// `POST /v3/alipay/user/agreement/unsign` — unsign a withholding agreement.
  pub async fn user_agreement_unsign(&self, biz: Value) -> Result<UserAgreementUnsignResponse> {
    let user_ok = ["alipay_user_id", "alipay_open_id", "alipay_logon_id"]
      .iter()
      .any(|key| json_str(&biz, key).is_some());
    if !user_ok {
      return Err(Error::invalid_param(
        "one of alipay_user_id / alipay_open_id / alipay_logon_id must not be empty",
      ));
    }
    let agreement_ok = ["external_agreement_no", "agreement_no"]
      .iter()
      .any(|key| json_str(&biz, key).is_some());
    if !agreement_ok {
      return Err(Error::invalid_param(
        "one of external_agreement_no / agreement_no must not be empty",
      ));
    }
    self.post_json(PATH_USER_AGREEMENT_UNSIGN, &biz).await
  }

  // ------------------------------------------------------------------
  // Business APIs — royalty relation, rate & order info sync (分账关系 / 分账比例 / 订单信息同步)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/trade/royalty/relation/bind` — bind royalty receivers.
  pub async fn trade_relation_bind(&self, biz: Value) -> Result<TradeRelationResponse> {
    validate_json_fields(&biz, &["receiver_list", "out_request_no"])?;
    self.post_json(PATH_TRADE_ROYALTY_RELATION_BIND, &biz).await
  }

  /// `POST /v3/alipay/trade/royalty/relation/unbind` — unbind royalty
  /// receivers.
  pub async fn trade_relation_unbind(&self, biz: Value) -> Result<TradeRelationResponse> {
    validate_json_fields(&biz, &["receiver_list", "out_request_no"])?;
    self.post_json(PATH_TRADE_ROYALTY_RELATION_UNBIND, &biz).await
  }

  /// `POST /v3/alipay/trade/royalty/relation/batchquery` — query royalty
  /// relations.
  pub async fn trade_relation_batch_query(&self, biz: Value) -> Result<TradeRelationBatchQueryResponse> {
    self
      .post_json(PATH_TRADE_ROYALTY_RELATION_BATCH_QUERY, &biz)
      .await
  }

  /// `GET /v3/alipay/trade/royalty/rate/query` — query the maximum royalty
  /// rate.
  pub async fn trade_royalty_rate_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<TradeRoyaltyRateQueryResponse> {
    require_query_field(query, "out_request_no")?;
    self.get_query(PATH_TRADE_ROYALTY_RATE_QUERY, query).await
  }

  /// `GET /v3/alipay/trade/order/onsettle/query` — query the unsettled amount
  /// of a trade.
  pub async fn trade_order_onsettle_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<TradeOrderOnSettleQueryResponse> {
    require_query_field(query, "trade_no")?;
    self.get_query(PATH_TRADE_ORDER_ONSETTLE_QUERY, query).await
  }

  /// `POST /v3/alipay/trade/orderinfo/sync` — sync order info to Alipay.
  pub async fn trade_order_info_sync(&self, biz: Value) -> Result<TradeOrderInfoSyncResponse> {
    validate_json_fields(&biz, &["trade_no", "out_request_no", "biz_type"])?;
    self.post_json(PATH_TRADE_ORDERINFO_SYNC, &biz).await
  }

  // ------------------------------------------------------------------
  // Business APIs — fund authorization, account, quota & multistep transfer
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/fund/auth/operation/detail/query` — query a fund
  /// authorization operation.
  pub async fn fund_auth_operation_detail_query(
    &self,
    biz: Value,
  ) -> Result<FundAuthOperationDetailQueryResponse> {
    self.post_json(PATH_FUND_AUTH_OPERATION_DETAIL_QUERY, &biz).await
  }

  /// `POST /v3/alipay/fund/auth/order/freeze` — freeze funds by authorization
  /// code.
  pub async fn fund_auth_order_freeze(&self, biz: Value) -> Result<FundAuthOrderFreezeResponse> {
    validate_json_fields(
      &biz,
      &[
        "auth_code",
        "auth_code_type",
        "out_order_no",
        "out_request_no",
        "order_title",
        "product_code",
        "amount",
      ],
    )?;
    self.post_json(PATH_FUND_AUTH_ORDER_FREEZE, &biz).await
  }

  /// `POST /v3/alipay/fund/auth/order/unfreeze` — unfreeze funds.
  pub async fn fund_auth_order_unfreeze(&self, biz: Value) -> Result<FundAuthOrderUnfreezeResponse> {
    validate_json_fields(&biz, &["auth_no", "out_request_no", "amount", "remark"])?;
    self.post_json(PATH_FUND_AUTH_ORDER_UNFREEZE, &biz).await
  }

  /// `POST /v3/alipay/fund/auth/order/voucher/create` — create a fund
  /// authorization voucher (code / QR).
  pub async fn fund_auth_order_voucher_create(
    &self,
    biz: Value,
  ) -> Result<FundAuthOrderVoucherCreateResponse> {
    validate_json_fields(
      &biz,
      &[
        "out_order_no",
        "out_request_no",
        "order_title",
        "amount",
        "product_code",
      ],
    )?;
    self.post_json(PATH_FUND_AUTH_ORDER_VOUCHER_CREATE, &biz).await
  }

  /// `GET /v3/alipay/fund/account/query` — query fund account assets.
  pub async fn fund_account_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<FundAccountQueryResponse> {
    require_query_field(query, "account_type")?;
    require_any_query_field(query, &["alipay_user_id", "alipay_open_id"])?;
    self.get_query(PATH_FUND_ACCOUNT_QUERY, query).await
  }

  /// `GET /v3/alipay/fund/quota/query` — query transfer quota.
  pub async fn fund_quota_query(&self, query: &BTreeMap<String, String>) -> Result<FundQuotaQueryResponse> {
    require_query_field(query, "product_code")?;
    require_query_field(query, "biz_scene")?;
    self.get_query(PATH_FUND_QUOTA_QUERY, query).await
  }

  /// `POST /v3/alipay/fund/trans/multistep/transfer` — create and pay a
  /// multistep transfer.
  pub async fn fund_trans_multistep_transfer(
    &self,
    biz: Value,
  ) -> Result<FundTransMultistepTransferResponse> {
    validate_json_fields(
      &biz,
      &[
        "out_biz_no",
        "product_code",
        "biz_scene",
        "total_amount",
        "total_count",
        "order_details",
      ],
    )?;
    self.post_json(PATH_FUND_TRANS_MULTISTEP_TRANSFER, &biz).await
  }

  /// `POST /v3/alipay/fund/trans/multistep/query` — query a multistep
  /// transfer.
  pub async fn fund_trans_multistep_query(&self, biz: Value) -> Result<FundTransMultistepQueryResponse> {
    validate_json_fields(&biz, &["product_code", "biz_scene"])?;
    self.post_json(PATH_FUND_TRANS_MULTISTEP_QUERY, &biz).await
  }

  /// `POST /v3/alipay/fund/trans/refund` — refund a transfer order.
  pub async fn fund_trans_refund(&self, biz: Value) -> Result<FundTransRefundResponse> {
    validate_json_fields(
      &biz,
      &["order_id", "biz_scene", "out_request_no", "refund_amount"],
    )?;
    self.post_json(PATH_FUND_TRANS_REFUND, &biz).await
  }

  // ------------------------------------------------------------------
  // Business APIs — face verification / two-meta checks / OCR (v3)
  // ------------------------------------------------------------------

  /// `POST /v3/datadigital/fincloud/generalsaas/face/verification/initialize`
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
    self.post_json(PATH_FACE_VERIFICATION_INITIALIZE, &biz).await
  }

  /// `GET /v3/datadigital/fincloud/generalsaas/face/verification/query`
  pub async fn face_verification_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<FaceVerificationQueryResponse> {
    require_query_field(query, "certify_id")?;
    self.get_query(PATH_FACE_VERIFICATION_QUERY, query).await
  }

  /// `POST /v3/datadigital/fincloud/generalsaas/face/certify/initialize`
  pub async fn face_certify_initialize(&self, biz: Value) -> Result<FaceCertifyInitializeResponse> {
    validate_json_fields(&biz, &["outer_order_no", "identity_param", "merchant_config"])?;
    self.post_json(PATH_FACE_CERTIFY_INITIALIZE, &biz).await
  }

  /// `POST /v3/datadigital/fincloud/generalsaas/face/certify/verify`
  pub async fn face_certify_verify(&self, biz: Value) -> Result<FaceCertifyVerifyResponse> {
    validate_json_fields(&biz, &["certify_id"])?;
    self.post_json(PATH_FACE_CERTIFY_VERIFY, &biz).await
  }

  /// `GET /v3/datadigital/fincloud/generalsaas/face/certify/query`
  pub async fn face_certify_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<FaceCertifyQueryResponse> {
    require_query_field(query, "certify_id")?;
    self.get_query(PATH_FACE_CERTIFY_QUERY, query).await
  }

  /// `POST /v3/datadigital/fincloud/generalsaas/face/source/certify`
  pub async fn face_source_certify(&self, biz: Value) -> Result<FaceSourceCertifyResponse> {
    validate_json_fields(&biz, &["outer_biz_no", "cert_type", "cert_no", "cert_name"])?;
    self.post_json(PATH_FACE_SOURCE_CERTIFY, &biz).await
  }

  /// `POST /v3/datadigital/fincloud/generalsaas/face/check/initialize`
  pub async fn face_check_initialize(&self, biz: Value) -> Result<FaceCheckInitializeResponse> {
    validate_json_fields(&biz, &["outer_order_no", "biz_code"])?;
    self.post_json(PATH_FACE_CHECK_INITIALIZE, &biz).await
  }

  /// `GET /v3/datadigital/fincloud/generalsaas/face/check/query`
  pub async fn face_check_query(&self, query: &BTreeMap<String, String>) -> Result<FaceCheckQueryResponse> {
    require_query_field(query, "certify_id")?;
    self.get_query(PATH_FACE_CHECK_QUERY, query).await
  }

  /// `POST /v3/datadigital/fincloud/generalsaas/twometa/check` — ID card
  /// two-factor check.
  pub async fn id_card_two_meta_check(&self, biz: Value) -> Result<IDCardTwoMetaCheckResponse> {
    validate_json_fields(&biz, &["outer_biz_no", "cert_name", "cert_no", "cert_type"])?;
    self.post_json(PATH_ID_CARD_TWO_META_CHECK, &biz).await
  }

  /// `POST /v3/datadigital/fincloud/generalsaas/bankcard/check` — bank card
  /// check.
  pub async fn bank_card_check(&self, biz: Value) -> Result<BankCardCheckResponse> {
    validate_json_fields(
      &biz,
      &["outer_biz_no", "product_type", "cert_name", "bankcard_no"],
    )?;
    self.post_json(PATH_BANK_CARD_CHECK, &biz).await
  }

  /// `POST /v3/datadigital/fincloud/generalsaas/mobilethreemeta/simple/check` —
  /// mobile three-factor simple check.
  pub async fn mobile_three_meta_simple_check(
    &self,
    biz: Value,
  ) -> Result<MobileThreeMetaSimpleCheckResponse> {
    validate_json_fields(&biz, &["outer_biz_no", "cert_name", "cert_no", "phone"])?;
    self.post_json(PATH_MOBILE_THREE_META_SIMPLE_CHECK, &biz).await
  }

  /// `POST /v3/datadigital/fincloud/generalsaas/mobilethreemeta/detail/check` —
  /// mobile three-factor detail check.
  pub async fn mobile_three_meta_detail_check(
    &self,
    biz: Value,
  ) -> Result<MobileThreeMetaDetailCheckResponse> {
    validate_json_fields(&biz, &["outer_biz_no", "cert_name", "cert_no", "phone"])?;
    self.post_json(PATH_MOBILE_THREE_META_DETAIL_CHECK, &biz).await
  }

  /// `POST /v3/datadigital/fincloud/generalsaas/ocr/server/detect` — server-side
  /// OCR.
  pub async fn ocr_server_detect(&self, biz: Value) -> Result<OcrServerDetectResponse> {
    validate_json_fields(&biz, &["ocr_type", "outer_order_no"])?;
    self.post_json(PATH_OCR_SERVER_DETECT, &biz).await
  }

  /// `POST /v3/datadigital/fincloud/generalsaas/ocr/mobile/initialize` — App-side
  /// OCR initialization.
  pub async fn ocr_mobile_initialize(&self, biz: Value) -> Result<OcrMobileInitializeResponse> {
    validate_json_fields(&biz, &["biz_code", "outer_order_no"])?;
    self.post_json(PATH_OCR_MOBILE_INITIALIZE, &biz).await
  }

  // ------------------------------------------------------------------
  // Business APIs — ZmGo (芝麻 GO v3)
  // ------------------------------------------------------------------

  /// `PUT /v3/zhima/credit/pe/zmgo/preorder/create` — create a ZmGo sign
  /// preorder.
  pub async fn zmgo_preorder_create(&self, biz: Value) -> Result<ZmGoPreorderCreateResponse> {
    validate_json_fields(&biz, &["partner_id", "template_id", "out_request_no", "biz_time"])?;
    self.put_json(PATH_ZHIMA_ZMGO_PREORDER_CREATE, &biz).await
  }

  /// `POST /v3/zhima/merchant/zmgo/cumulate/sync` — sync merchant ZmGo
  /// accumulation data.
  pub async fn zmgo_cumulate_sync(&self, biz: Value) -> Result<ZmGoCumulateSyncResponse> {
    validate_json_fields(
      &biz,
      &[
        "agreement_id",
        "provider_pid",
        "out_biz_no",
        "biz_time",
        "biz_action",
        "sub_biz_action",
        "data_type",
      ],
    )?;
    self.post_json(PATH_ZHIMA_ZMGO_CUMULATE_SYNC, &biz).await
  }

  /// `GET /v3/zhima/merchant/zmgo/cumulate/query` — query merchant ZmGo
  /// accumulation data.
  pub async fn zmgo_cumulate_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<ZmGoCumulateQueryResponse> {
    require_query_field(query, "agreement_id")?;
    require_query_field(query, "provider_pid")?;
    self.get_query(PATH_ZHIMA_ZMGO_CUMULATE_QUERY, query).await
  }

  /// `POST /v3/zhima/credit/pe/zmgo/settle/apply` — apply for ZmGo settlement.
  pub async fn zmgo_settle_apply(&self, biz: Value) -> Result<ZmGoSettleApplyResponse> {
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
    self.post_json(PATH_ZHIMA_ZMGO_SETTLE_APPLY, &biz).await
  }

  /// `POST /v3/zhima/credit/pe/zmgo/settle/refund` — refund a ZmGo settlement.
  pub async fn zmgo_settle_refund(&self, biz: Value) -> Result<ZmGoSettleRefundResponse> {
    validate_json_fields(
      &biz,
      &["agreement_id", "partner_id", "refund_amount", "out_request_no"],
    )?;
    self.post_json(PATH_ZHIMA_ZMGO_SETTLE_REFUND, &biz).await
  }

  /// `GET /v3/zhima/credit/pe/zmgo/agreement/query` — query a ZmGo agreement.
  pub async fn zmgo_agreement_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<ZmGoAgreementQueryResponse> {
    require_query_field(query, "agreement_id")?;
    self.get_query(PATH_ZHIMA_ZMGO_AGREEMENT_QUERY, query).await
  }

  /// `POST /v3/zhima/credit/pe/zmgo/agreement/unsign` — unsign a ZmGo
  /// agreement.
  pub async fn zmgo_agreement_unsign(&self, biz: Value) -> Result<ZmGoAgreementUnsignResponse> {
    validate_json_fields(&biz, &["agreement_id", "partner_id"])?;
    self.post_json(PATH_ZHIMA_ZMGO_AGREEMENT_UNSIGN, &biz).await
  }

  /// `POST /v3/zhima/merchant/zmgo/template/create` — create a ZmGo template.
  pub async fn zmgo_template_create(&self, biz: Value) -> Result<ZmGoTemplateCreateResponse> {
    validate_json_fields(
      &biz,
      &["basic_config", "right_config", "open_config", "settlement_config"],
    )?;
    self.post_json(PATH_ZHIMA_ZMGO_TEMPLATE_CREATE, &biz).await
  }

  /// `GET /v3/zhima/merchant/zmgo/template/query` — query a ZmGo template.
  pub async fn zmgo_template_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<ZmGoTemplateQueryResponse> {
    require_query_field(query, "template_no")?;
    require_query_field(query, "partner_id")?;
    self.get_query(PATH_ZHIMA_ZMGO_TEMPLATE_QUERY, query).await
  }

  // ------------------------------------------------------------------
  // Business APIs — ad (v3)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/data/dataservice/ad/conversion/upload` — upload ad
  /// conversion data.
  pub async fn ad_conversion_upload(&self, biz: Value) -> Result<AdConversionUploadResponse> {
    validate_json_fields(&biz, &["biz_token", "conversion_data_list"])?;
    self.post_json(PATH_AD_CONVERSION_UPLOAD, &biz).await
  }

  /// `POST /v3/alipay/data/dataservice/ad/reportdata/query` — query ad
  /// delivery data.
  pub async fn ad_reportdata_query(&self, biz: Value) -> Result<AdReportdataQueryResponse> {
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
    self.post_json(PATH_AD_REPORTDATA_QUERY, &biz).await
  }

  /// `GET /v3/alipay/data/dataservice/ad/promotepage/batchquery` — list
  /// promote pages.
  pub async fn ad_promotepage_batchquery(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<AdPromotepageBatchqueryResponse> {
    for key in ["biz_token", "principal_tag", "page_no", "page_size"] {
      require_query_field(query, key)?;
    }
    self.get_query(PATH_AD_PROMOTEPAGE_BATCH_QUERY, query).await
  }

  /// `GET /v3/alipay/data/dataservice/ad/promotepage/download` — download
  /// promote page lead data.
  pub async fn ad_promotepage_download(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<AdPromotepageDownloadResponse> {
    for key in [
      "start_date",
      "end_date",
      "page_no",
      "page_size",
      "biz_token",
      "principal_tag",
      "promote_page_id",
    ] {
      require_query_field(query, key)?;
    }
    self.get_query(PATH_AD_PROMOTEPAGE_DOWNLOAD, query).await
  }

  /// `POST /v3/alipay/data/dataservice/xlight/task/query` — query task ad
  /// completion status.
  pub async fn xlight_task_query(&self, biz: Value) -> Result<XlightTaskQueryResponse> {
    validate_json_fields(&biz, &["biz_id"])?;
    self.post_json(PATH_XLIGHT_TASK_QUERY, &biz).await
  }

  /// `POST /v3/alipay/data/dataservice/ad/consumehistory/query` — query ad
  /// consume history.
  pub async fn ad_consumehistory_query(&self, biz: Value) -> Result<AdConsumehistoryQueryResponse> {
    validate_json_fields(
      &biz,
      &[
        "biz_token",
        "alipay_pid",
        "start_date",
        "end_date",
        "group_condition",
        "biz_scene",
        "current",
      ],
    )?;
    self.post_json(PATH_AD_CONSUMEHISTORY_QUERY, &biz).await
  }

  /// `POST /v3/alipay/data/dataservice/product/landinginfo/createormodify` —
  /// create or update product landing info.
  pub async fn product_landinginfo_create_or_modify(
    &self,
    biz: Value,
  ) -> Result<ProductLandinginfoCreateOrModifyResponse> {
    validate_json_fields(&biz, &["item_id", "out_item_id", "landing"])?;
    self
      .post_json(PATH_PRODUCT_LANDINGINFO_CREATE_OR_MODIFY, &biz)
      .await
  }

  /// `POST /v3/alipay/data/dataservice/product/landinginfo/query` — query
  /// product landing info.
  pub async fn product_landinginfo_query(&self, biz: Value) -> Result<ProductLandinginfoQueryResponse> {
    validate_json_fields(&biz, &["item_id", "out_item_id"])?;
    self.post_json(PATH_PRODUCT_LANDINGINFO_QUERY, &biz).await
  }

  /// `POST /v3/alipay/data/dataservice/ad/agentreportdata/query` — query ad
  /// agent delivery data.
  pub async fn ad_agentreportdata_query(&self, biz: Value) -> Result<AdAgentreportdataQueryResponse> {
    validate_json_fields(
      &biz,
      &[
        "biz_token",
        "alipay_pid",
        "principal_tag",
        "query_type",
        "start_date",
        "end_date",
      ],
    )?;
    self.post_json(PATH_AD_AGENTREPORTDATA_QUERY, &biz).await
  }

  // ------------------------------------------------------------------
  // Business APIs — ant merchant shop (v3 蚂蚁店铺)
  // ------------------------------------------------------------------

  /// `POST /v3/ant/merchant/shop` — create an Ant merchant shop.
  pub async fn ant_merchant_shop_create(&self, biz: Value) -> Result<AntMerchantShopCreateResponse> {
    validate_json_fields(
      &biz,
      &[
        "business_address",
        "shop_category",
        "shop_type",
        "ip_role_id",
        "shop_name",
      ],
    )?;
    require_any_json_field(&biz, &["contact_phone", "contact_mobile"])?;
    self.post_json(PATH_ANT_MERCHANT_SHOP, &biz).await
  }

  /// `GET /v3/ant/merchant/shop` — query an Ant merchant shop.
  pub async fn ant_merchant_shop_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<AntMerchantShopQueryResponse> {
    self.get_query(PATH_ANT_MERCHANT_SHOP, query).await
  }

  /// `PATCH /v3/ant/merchant/shop` — modify an Ant merchant shop.
  pub async fn ant_merchant_shop_modify(&self, biz: Value) -> Result<AntMerchantShopModifyResponse> {
    require_any_json_field(&biz, &["contact_phone", "contact_mobile"])?;
    self.patch_json(PATH_ANT_MERCHANT_SHOP, &biz).await
  }

  /// `PATCH /v3/ant/merchant/shop/close` — close an Ant merchant shop.
  pub async fn ant_merchant_shop_close(&self, biz: Value) -> Result<AntMerchantShopCloseResponse> {
    self.patch_json(PATH_ANT_MERCHANT_SHOP_CLOSE, &biz).await
  }

  /// `GET /v3/ant/merchant/order/{order_id}` — query a merchant applyment
  /// order.
  pub async fn ant_merchant_order_query(
    &self,
    order_id: &str,
    query: &BTreeMap<String, String>,
  ) -> Result<AntMerchantOrderQueryResponse> {
    let order_id = require_path_segment(order_id, "order_id")?;
    let path = format!("{PATH_ANT_MERCHANT_ORDER}/{order_id}");
    self.get_query(&path, query).await
  }

  /// `GET /v3/ant/merchant/shop/pagequery` — page through Ant merchant shops.
  pub async fn ant_merchant_shop_page_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<AntMerchantShopPageQueryResponse> {
    for key in ["ip_role_id", "page_num", "page_size"] {
      require_query_field(query, key)?;
    }
    self.get_query(PATH_ANT_MERCHANT_SHOP_PAGE_QUERY, query).await
  }

  /// `POST /v3/ant/merchant/indirect/image` — upload an indirect merchant
  /// image.
  pub async fn ant_merchant_expand_indirect_image_upload(
    &self,
    data: Value,
    file_name: &str,
    content_type: &str,
    image_content: &[u8],
  ) -> Result<AntMerchantExpandIndirectImageUploadResponse> {
    validate_json_fields(&data, &["image_type"])?;
    if file_name.trim().is_empty() {
      return Err(Error::invalid_param("file_name must not be empty"));
    }
    if image_content.is_empty() {
      return Err(Error::invalid_param("image_content must not be empty"));
    }
    self
      .post_multipart(
        PATH_ANT_MERCHANT_INDIRECT_IMAGE,
        &data,
        "image_content",
        file_name,
        content_type,
        image_content,
      )
      .await
  }

  /// `GET /v3/ant/merchant/mcc/query` — query MCC info.
  pub async fn ant_merchant_expand_mcc_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<AntMerchantExpandMccQueryResponse> {
    self.get_query(PATH_ANT_MERCHANT_MCC_QUERY, query).await
  }

  /// `POST /v3/ant/merchant/expand/shop/receiptaccount/save` — add a receipt
  /// account to a shop.
  pub async fn ant_merchant_expand_shop_receipt_account_save(
    &self,
    biz: Value,
  ) -> Result<AntMerchantExpandShopReceiptAccountSaveResponse> {
    validate_json_fields(&biz, &["shop_id", "receipt_account_id"])?;
    self
      .post_json(PATH_ANT_MERCHANT_SHOP_RECEIPT_ACCOUNT_SAVE, &biz)
      .await
  }

  // ------------------------------------------------------------------
  // Business APIs — mini app version management (v3 小程序版本管理)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/open/mini/version/audited/cancel` — return an audited
  /// version to development.
  pub async fn open_mini_version_audited_cancel(
    &self,
    biz: Value,
  ) -> Result<OpenMiniVersionAuditedCancelResponse> {
    validate_json_fields(&biz, &["app_version"])?;
    self.post_json(PATH_MINI_VERSION_AUDITED_CANCEL, &biz).await
  }

  /// `POST /v3/alipay/open/mini/version/gray/online` — release a gray version.
  pub async fn open_mini_version_gray_online(&self, biz: Value) -> Result<OpenMiniVersionGrayOnlineResponse> {
    validate_json_fields(&biz, &["app_version", "gray_strategy"])?;
    self.post_json(PATH_MINI_VERSION_GRAY_ONLINE, &biz).await
  }

  /// `POST /v3/alipay/open/mini/version/gray/cancel` — finish gray release.
  pub async fn open_mini_version_gray_cancel(&self, biz: Value) -> Result<OpenMiniVersionGrayCancelResponse> {
    validate_json_fields(&biz, &["app_version"])?;
    self.post_json(PATH_MINI_VERSION_GRAY_CANCEL, &biz).await
  }

  /// `POST /v3/alipay/open/mini/version/online` — publish a mini app version.
  pub async fn open_mini_version_online(&self, biz: Value) -> Result<OpenMiniVersionOnlineResponse> {
    self.post_json(PATH_MINI_VERSION_ONLINE, &biz).await
  }

  /// `POST /v3/alipay/open/mini/version/offline` — take a mini app version
  /// offline.
  pub async fn open_mini_version_offline(&self, biz: Value) -> Result<OpenMiniVersionOfflineResponse> {
    validate_json_fields(&biz, &["app_version"])?;
    self.post_json(PATH_MINI_VERSION_OFFLINE, &biz).await
  }

  /// `POST /v3/alipay/open/mini/version/rollback` — roll back a mini app
  /// version.
  pub async fn open_mini_version_rollback(&self, biz: Value) -> Result<OpenMiniVersionRollbackResponse> {
    validate_json_fields(&biz, &["app_version"])?;
    self.post_json(PATH_MINI_VERSION_ROLLBACK, &biz).await
  }

  /// `POST /v3/alipay/open/mini/version/delete` — delete a mini app version.
  pub async fn open_mini_version_delete(&self, biz: Value) -> Result<OpenMiniVersionDeleteResponse> {
    validate_json_fields(&biz, &["app_version"])?;
    self.post_json(PATH_MINI_VERSION_DELETE, &biz).await
  }

  /// `POST /v3/alipay/open/mini/version/audit/apply` — submit a mini app
  /// version for audit (multipart).
  pub async fn open_mini_version_audit_apply(
    &self,
    data: Value,
    files: &[MiniAppUploadFile<'_>],
  ) -> Result<OpenMiniVersionAuditApplyResponse> {
    validate_json_fields(&data, &["app_version", "version_desc"])?;
    let parts: Vec<MultipartFile<'_>> = files
      .iter()
      .map(|file| MultipartFile {
        field: file.field,
        file_name: file.file_name,
        content_type: file.content_type,
        bytes: file.bytes,
      })
      .collect();
    self
      .post_multipart_parts(PATH_MINI_VERSION_AUDIT_APPLY, &data, &parts)
      .await
  }

  /// `POST /v3/alipay/open/mini/version/upload` — upload a mini app version
  /// from a template.
  pub async fn open_mini_version_upload(&self, biz: Value) -> Result<OpenMiniVersionUploadResponse> {
    validate_json_fields(&biz, &["template_id", "app_version"])?;
    self.post_json(PATH_MINI_VERSION_UPLOAD, &biz).await
  }

  /// `GET /v3/alipay/open/mini/template/usage/query` — list mini apps using a
  /// template.
  pub async fn open_mini_template_usage_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<OpenMiniTemplateUsageQueryResponse> {
    require_query_field(query, "template_id")?;
    self.get_query(PATH_MINI_TEMPLATE_USAGE_QUERY, query).await
  }

  /// `GET /v3/alipay/open/mini/version/build/query` — query version build
  /// status.
  pub async fn open_mini_version_build_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<OpenMiniVersionBuildQueryResponse> {
    require_query_field(query, "app_version")?;
    self.get_query(PATH_MINI_VERSION_BUILD_QUERY, query).await
  }

  /// `GET /v3/alipay/open/mini/version/detail/query` — query version details.
  pub async fn open_mini_version_detail_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<OpenMiniVersionDetailQueryResponse> {
    require_query_field(query, "app_version")?;
    self.get_query(PATH_MINI_VERSION_DETAIL_QUERY, query).await
  }

  /// `GET /v3/alipay/open/mini/version/list/query` — list mini app versions.
  pub async fn open_mini_version_list_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<OpenMiniVersionListQueryResponse> {
    self.get_query(PATH_MINI_VERSION_LIST_QUERY, query).await
  }

  /// `POST /v3/alipay/open/mini/experience/create` — create an experience
  /// version.
  pub async fn open_mini_experience_create(&self, biz: Value) -> Result<OpenMiniExperienceCreateResponse> {
    self.post_json(PATH_MINI_EXPERIENCE_CREATE, &biz).await
  }

  /// `GET /v3/alipay/open/mini/experience/query` — query experience version
  /// status.
  pub async fn open_mini_experience_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<OpenMiniExperienceQueryResponse> {
    require_query_field(query, "app_version")?;
    self.get_query(PATH_MINI_EXPERIENCE_QUERY, query).await
  }

  /// `POST /v3/alipay/open/mini/experience/cancel` — cancel an experience
  /// version.
  pub async fn open_mini_experience_cancel(&self, biz: Value) -> Result<OpenMiniExperienceCancelResponse> {
    validate_json_fields(&biz, &["app_version"])?;
    self.post_json(PATH_MINI_EXPERIENCE_CANCEL, &biz).await
  }

  // ------------------------------------------------------------------
  // Business APIs — qipan (v3 棋盘密云)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/merchant/qipan/crowd/create` — create a crowd from a
  /// user list.
  pub async fn merchant_qipan_crowd_create(&self, biz: Value) -> Result<MerchantQipanCrowdCreateResponse> {
    validate_json_fields(&biz, &["crowd_name", "external_crowd_code", "user_list"])?;
    self.post_json(PATH_MERCHANT_QIPAN_CROWD_CREATE, &biz).await
  }

  /// `POST /v3/alipay/merchant/qipan/crowduser/add` — add users to a crowd.
  pub async fn merchant_qipan_crowd_user_add(&self, biz: Value) -> Result<MerchantQipanCrowdUserAddResponse> {
    validate_json_fields(&biz, &["crowd_code", "user_list"])?;
    self.post_json(PATH_MERCHANT_QIPAN_CROWD_USER_ADD, &biz).await
  }

  /// `POST /v3/alipay/merchant/qipan/crowduser/delete` — remove users from a
  /// crowd.
  pub async fn merchant_qipan_crowd_user_delete(
    &self,
    biz: Value,
  ) -> Result<MerchantQipanCrowdUserDeleteResponse> {
    validate_json_fields(&biz, &["crowd_code", "user_list"])?;
    self.post_json(PATH_MERCHANT_QIPAN_CROWD_USER_DELETE, &biz).await
  }

  /// `GET /v3/alipay/marketing/qipan/tagbase/query` — list base crowd tags.
  pub async fn marketing_qipan_tag_base_batch_query(
    &self,
  ) -> Result<MarketingQipanTagBaseBatchQueryResponse> {
    self
      .get_query(PATH_MARKETING_QIPAN_TAG_BASE_QUERY, &BTreeMap::new())
      .await
  }

  /// `GET /v3/alipay/marketing/qipan/operationnode/query` — query tag
  /// selection values.
  pub async fn marketing_qipan_tag_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<MarketingQipanTagQueryResponse> {
    require_query_field(query, "tag_code")?;
    self.get_query(PATH_MARKETING_QIPAN_TAG_QUERY, query).await
  }

  /// `POST /v3/alipay/merchant/qipan/crowd/batchquery` — list crowds.
  pub async fn marketing_qipan_crowd_batch_query(
    &self,
    biz: Value,
  ) -> Result<MarketingQipanCrowdBatchQueryResponse> {
    self.post_json(PATH_MARKETING_QIPAN_CROWD_BATCH_QUERY, &biz).await
  }

  /// `GET /v3/alipay/merchant/qipan/crowd/query` — query crowd details.
  pub async fn marketing_qipan_crowd_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<MarketingQipanCrowdQueryResponse> {
    self.get_query(PATH_MARKETING_QIPAN_CROWD_QUERY, query).await
  }

  /// `POST /v3/alipay/merchant/qipan/crowd/modify` — modify a crowd.
  pub async fn marketing_qipan_crowd_modify(&self, biz: Value) -> Result<MarketingQipanCrowdModifyResponse> {
    validate_json_fields(&biz, &["crowd_code"])?;
    self.post_json(PATH_MARKETING_QIPAN_CROWD_MODIFY, &biz).await
  }

  /// `POST /v3/alipay/merchant/qipan/crowd/spread` — spread a crowd.
  pub async fn merchant_qipan_crowd_spread(&self, biz: Value) -> Result<MerchantQipanCrowdSpreadResponse> {
    validate_json_fields(
      &biz,
      &[
        "apply_channel_list",
        "spread_count",
        "crowd_name",
        "seed_crowd_code",
        "is_include_seed",
      ],
    )?;
    self.post_json(PATH_MERCHANT_QIPAN_CROWD_SPREAD, &biz).await
  }

  /// `POST /v3/alipay/merchant/qipan/greyblackcrowd/create` — create a
  /// grey/black crowd.
  pub async fn merchant_qipan_grey_black_crowd_create(
    &self,
    biz: Value,
  ) -> Result<MerchantQipanGreyBlackCrowdCreateResponse> {
    validate_json_fields(&biz, &["crowd_name", "user_list"])?;
    self
      .post_json(PATH_MERCHANT_QIPAN_GREYBLACK_CROWD_CREATE, &biz)
      .await
  }

  /// `POST /v3/alipay/merchant/qipan/greyblackcrowduser/add` — add users to a
  /// grey/black crowd.
  pub async fn merchant_qipan_grey_black_crowd_user_add(
    &self,
    biz: Value,
  ) -> Result<MerchantQipanGreyBlackCrowdUserAddResponse> {
    validate_json_fields(&biz, &["crowd_code", "user_list"])?;
    self
      .post_json(PATH_MERCHANT_QIPAN_GREYBLACK_CROWD_USER_ADD, &biz)
      .await
  }

  /// `POST /v3/alipay/merchant/qipan/greyblackcrowduser/delete` — remove users
  /// from a grey/black crowd.
  pub async fn merchant_qipan_grey_black_crowd_user_delete(
    &self,
    biz: Value,
  ) -> Result<MerchantQipanGreyBlackCrowdUserDeleteResponse> {
    validate_json_fields(&biz, &["crowd_code", "user_list"])?;
    self
      .post_json(PATH_MERCHANT_QIPAN_GREYBLACK_CROWD_USER_DELETE, &biz)
      .await
  }

  // ------------------------------------------------------------------
  // Business APIs — data bill e-receipt, Zoloz smile-to-pay (v3)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/data/bill/ereceipt/apply` — apply for an electronic
  /// receipt.
  pub async fn data_bill_ereceipt_apply(&self, biz: Value) -> Result<DataBillEreceiptApplyResponse> {
    validate_json_fields(&biz, &["type", "key"])?;
    self.post_json(PATH_DATA_BILL_ERECEIPT_APPLY, &biz).await
  }

  /// `GET /v3/alipay/data/bill/ereceipt/query` — query an electronic receipt.
  pub async fn data_bill_ereceipt_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<DataBillEreceiptQueryResponse> {
    require_query_field(query, "file_id")?;
    self.get_query(PATH_DATA_BILL_ERECEIPT_QUERY, query).await
  }

  /// `POST /v3/zoloz/authentication/smilepay/initialize` — initialize
  /// smile-to-pay.
  pub async fn zoloz_authentication_smilepay_initialize(
    &self,
    biz: Value,
  ) -> Result<ZolozAuthenticationSmilepayInitializeResponse> {
    self.post_json(PATH_ZOLOZ_SMILEPAY_INITIALIZE, &biz).await
  }

  /// `POST /v3/zoloz/authentication/customer/ftoken/query` — query
  /// smile-to-pay result.
  pub async fn zoloz_authentication_customer_ftoken_query(
    &self,
    biz: Value,
  ) -> Result<ZolozAuthenticationCustomerFtokenQueryResponse> {
    validate_json_fields(&biz, &["ftoken", "biz_type"])?;
    self.post_json(PATH_ZOLOZ_CUSTOMER_FTOKEN_QUERY, &biz).await
  }

  // ------------------------------------------------------------------
  // Business APIs — Zhima pay-after-use (v3 芝麻先享后付)
  // ------------------------------------------------------------------

  /// `GET /v3/zhima/credit/payafteruse/creditagreement/query` — query a
  /// pay-after-use credit agreement.
  pub async fn zhima_credit_pay_after_use_agreement_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<ZhimaCreditPayAfterUseAgreementQueryResponse> {
    require_any_query_field(query, &["out_agreement_no", "credit_agreement_id"])?;
    self
      .get_query(PATH_ZHIMA_PAYAFTERUSE_AGREEMENT_QUERY, query)
      .await
  }

  /// `POST /v3/zhima/credit/payafteruse/creditagreement/transfer` — transfer a
  /// pay-after-use credit agreement.
  pub async fn zhima_credit_pay_after_use_agreement_transfer(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPayAfterUseAgreementTransferResponse> {
    self
      .post_json(PATH_ZHIMA_PAYAFTERUSE_AGREEMENT_TRANSFER, &biz)
      .await
  }

  /// `POST /v3/zhima/credit/payafteruse/creditbizorder/order` — create a
  /// pay-after-use credit order.
  pub async fn zhima_credit_pay_after_use_credit_biz_order(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPayAfterUseCreditBizOrderResponse> {
    validate_json_fields(&biz, &["out_order_no", "order_amount", "subject"])?;
    self.post_json(PATH_ZHIMA_PAYAFTERUSE_ORDER, &biz).await
  }

  /// `GET /v3/zhima/credit/payafteruse/creditbizorder/query` — query a
  /// pay-after-use credit order.
  pub async fn zhima_credit_pay_after_use_credit_biz_order_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<ZhimaCreditPayAfterUseCreditBizOrderQueryResponse> {
    require_any_query_field(query, &["credit_biz_order_id", "out_order_no"])?;
    self.get_query(PATH_ZHIMA_PAYAFTERUSE_ORDER_QUERY, query).await
  }

  /// `POST /v3/zhima/credit/payafteruse/creditbizorder/finish` — finish a
  /// pay-after-use credit order.
  pub async fn zhima_credit_pay_after_use_credit_biz_order_finish(
    &self,
    biz: Value,
  ) -> Result<ZhimaCreditPayAfterUseCreditBizOrderFinishResponse> {
    validate_json_fields(&biz, &["credit_biz_order_id", "is_fulfilled", "out_request_no"])?;
    self.post_json(PATH_ZHIMA_PAYAFTERUSE_ORDER_FINISH, &biz).await
  }

  // ------------------------------------------------------------------
  // Business APIs — third-party app auth & AES (v3 ISV 应用授权 / AES)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/open/auth/token/app` — exchange an authorization code
  /// or refresh token for an app auth token.
  pub async fn open_auth_token_app(&self, biz: Value) -> Result<OpenAuthTokenAppResponse> {
    validate_json_fields(&biz, &["grant_type"])?;
    if json_str(&biz, "code").is_none() && json_str(&biz, "refresh_token").is_none() {
      return Err(Error::invalid_param(
        "code and refresh_token are not allowed to be null at the same time",
      ));
    }
    self.post_json(PATH_OPEN_AUTH_TOKEN_APP, &biz).await
  }

  /// `GET /v3/alipay/open/auth/token/app/query` — query the authorization info
  /// of an app auth token.
  pub async fn open_auth_token_app_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<OpenAuthTokenAppQueryResponse> {
    require_query_field(query, "app_auth_token")?;
    self.get_query(PATH_OPEN_AUTH_TOKEN_APP_QUERY, query).await
  }

  /// `GET /v3/alipay/open/auth/app/aes/get` — get the app AES key.
  pub async fn open_auth_app_aes_get(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<OpenAuthAppAesGetResponse> {
    require_query_field(query, "merchant_app_id")?;
    self.get_query(PATH_OPEN_AUTH_APP_AES_GET, query).await
  }

  /// `POST /v3/alipay/open/auth/app/aes/set` — set the app AES key.
  pub async fn open_auth_app_aes_set(&self, biz: Value) -> Result<OpenAuthAppAesSetResponse> {
    validate_json_fields(&biz, &["merchant_app_id"])?;
    self.post_json(PATH_OPEN_AUTH_APP_AES_SET, &biz).await
  }

  // ------------------------------------------------------------------
  // Business APIs — mini app qrcode / baseinfo / category / tips (v3 小程序)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/open/mini/qrcode/bind` — bind a normal QR code route.
  pub async fn open_mini_qrcode_bind(&self, biz: Value) -> Result<OpenMiniQrcodeBindResponse> {
    validate_json_fields(&biz, &["route_url", "route_pattern"])?;
    self.post_json(PATH_MINI_QRCODE_BIND, &biz).await
  }

  /// `GET /v3/alipay/open/mini/qrcode/query` — list bound QR code routes.
  pub async fn open_mini_qrcode_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<OpenMiniQrcodeQueryResponse> {
    self.get_query(PATH_MINI_QRCODE_QUERY, query).await
  }

  /// `POST /v3/alipay/open/mini/qrcode/unbind` — unbind a QR code route.
  pub async fn open_mini_qrcode_unbind(&self, biz: Value) -> Result<OpenMiniQrcodeUnbindResponse> {
    validate_json_fields(&biz, &["route_url"])?;
    self.post_json(PATH_MINI_QRCODE_UNBIND, &biz).await
  }

  /// `GET /v3/alipay/open/mini/baseinfo/query` — query mini app base info.
  pub async fn open_mini_baseinfo_query(&self) -> Result<OpenMiniBaseinfoQueryResponse> {
    self.get_query(PATH_MINI_BASEINFO_QUERY, &BTreeMap::new()).await
  }

  /// `POST /v3/alipay/open/mini/baseinfo/modify` — modify mini app base info.
  pub async fn open_mini_baseinfo_modify(&self, biz: Value) -> Result<OpenMiniBaseinfoModifyResponse> {
    self.post_json(PATH_MINI_BASEINFO_MODIFY, &biz).await
  }

  /// `GET /v3/alipay/open/mini/baseinfo/name/check` — check whether a mini app
  /// name is available.
  pub async fn open_mini_baseinfo_name_check(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<OpenMiniBaseinfoNameCheckResponse> {
    require_query_field(query, "app_name")?;
    self.get_query(PATH_MINI_BASEINFO_NAME_CHECK, query).await
  }

  /// `GET /v3/alipay/open/mini/category/query` — list mini app categories.
  pub async fn open_mini_category_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<OpenMiniCategoryQueryResponse> {
    self.get_query(PATH_MINI_CATEGORY_QUERY, query).await
  }

  /// `POST /v3/alipay/open/mini/tips/delivery/create` — create a tips
  /// (favorite guide) delivery.
  pub async fn open_mini_tips_delivery_create(
    &self,
    biz: Value,
  ) -> Result<OpenMiniTipsDeliveryCreateResponse> {
    validate_json_fields(
      &biz,
      &[
        "delivery_content",
        "delivery_name",
        "end_time",
        "match_type",
        "match_url",
        "start_time",
      ],
    )?;
    self.post_json(PATH_MINI_TIPS_DELIVERY_CREATE, &biz).await
  }

  /// `POST /v3/alipay/open/mini/tips/delivery/modify` — modify a tips delivery.
  pub async fn open_mini_tips_delivery_modify(
    &self,
    biz: Value,
  ) -> Result<OpenMiniTipsDeliveryModifyResponse> {
    validate_json_fields(&biz, &["delivery_id", "operate_type"])?;
    self.post_json(PATH_MINI_TIPS_DELIVERY_MODIFY, &biz).await
  }

  /// `GET /v3/alipay/open/mini/tips/delivery/query` — query a tips delivery.
  pub async fn open_mini_tips_delivery_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<OpenMiniTipsDeliveryQueryResponse> {
    require_query_field(query, "delivery_id")?;
    self.get_query(PATH_MINI_TIPS_DELIVERY_QUERY, query).await
  }

  /// `POST /v3/alipay/open/mini/tips/delivery/batchquery` — list tips
  /// deliveries.
  pub async fn open_mini_tips_delivery_batch_query(
    &self,
    biz: Value,
  ) -> Result<OpenMiniTipsDeliveryBatchqueryResponse> {
    self.post_json(PATH_MINI_TIPS_DELIVERY_BATCH_QUERY, &biz).await
  }

  /// `GET /v3/alipay/open/mini/tips/statistic/query` — query tips delivery
  /// statistics.
  pub async fn open_mini_tips_statistic_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<OpenMiniTipsStatisticQueryResponse> {
    for key in ["query_type", "start_date", "end_date"] {
      require_query_field(query, key)?;
    }
    self.get_query(PATH_MINI_TIPS_STATISTIC_QUERY, query).await
  }

  // ------------------------------------------------------------------
  // Business APIs — fund trans pay / toaccount / order query & account book (v3)
  // ------------------------------------------------------------------

  /// `POST /v3/alipay/fund/trans/pay` — pay a transfer order.
  pub async fn fund_trans_pay(&self, biz: Value) -> Result<FundTransPayResponse> {
    validate_json_fields(&biz, &["out_biz_no", "trans_amount", "product_code", "biz_scene"])?;
    self.post_json(PATH_FUND_TRANS_PAY, &biz).await
  }

  /// `POST /v3/alipay/fund/trans/toaccount/transfer` — legacy single transfer
  /// to an Alipay account.
  pub async fn fund_trans_toaccount_transfer(
    &self,
    biz: Value,
  ) -> Result<FundTransToaccountTransferResponse> {
    validate_json_fields(&biz, &["out_biz_no", "payee_account", "payee_type", "amount"])?;
    self.post_json(PATH_FUND_TRANS_TOACCOUNT_TRANSFER, &biz).await
  }

  /// `GET /v3/alipay/fund/trans/order/query` — query a transfer order (legacy).
  pub async fn fund_trans_order_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<FundTransOrderQueryResponse> {
    require_any_query_field(query, &["out_biz_no", "order_id"])?;
    self.get_query(PATH_FUND_TRANS_ORDER_QUERY, query).await
  }

  /// `GET /v3/alipay/fund/trans/payee/bind/query` — query whether a payee is
  /// bound.
  pub async fn fund_trans_payee_bind_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<FundTransPayeeBindQueryResponse> {
    require_query_field(query, "identity")?;
    require_query_field(query, "identity_type")?;
    self.get_query(PATH_FUND_TRANS_PAYEE_BIND_QUERY, query).await
  }

  /// Alias of [`Self::trade_refund_query`] matching gopay's
  /// `TradeFastPayRefundQuery` name.
  pub async fn trade_fast_pay_refund_query(
    &self,
    request: &TradeFastPayRefundQueryRequest,
  ) -> Result<TradeFastPayRefundQueryResponse> {
    self.trade_refund_query(request).await
  }

  /// Alias of [`Self::bill_download_url_query`] matching gopay's
  /// `DataBillDownloadUrlQuery` name.
  pub async fn data_bill_download_url_query(
    &self,
    request: &BillDownloadUrlQueryRequest,
  ) -> Result<BillDownloadUrlQueryResponse> {
    self.bill_download_url_query(request).await
  }

  /// `POST /v3/alipay/fund/accountbook/create` — create a fund account book.
  pub async fn fund_accountbook_create(&self, biz: Value) -> Result<FundAccountbookCreateResponse> {
    validate_json_fields(&biz, &["scene_code", "merchant_user_id"])?;
    self.post_json(PATH_FUND_ACCOUNTBOOK_CREATE, &biz).await
  }

  /// `GET /v3/alipay/fund/accountbook/query` — query a fund account book.
  pub async fn fund_accountbook_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<FundAccountbookQueryResponse> {
    require_any_query_field(query, &["account_book_id", "merchant_user_id"])?;
    self.get_query(PATH_FUND_ACCOUNTBOOK_QUERY, query).await
  }

  /// `POST /v3/alipay/fund/accountbook/notify/subscribe` — subscribe to account
  /// book notifications.
  pub async fn fund_accountbook_notify_subscribe(
    &self,
    biz: Value,
  ) -> Result<FundAccountbookNotifySubscribeResponse> {
    validate_json_fields(&biz, &["account_book_id", "product_code", "biz_scene"])?;
    self.post_json(PATH_FUND_ACCOUNTBOOK_NOTIFY_SUBSCRIBE, &biz).await
  }

  /// `POST /v3/alipay/fund/accountbook/notify/unsubscribe` — unsubscribe from
  /// account book notifications.
  pub async fn fund_accountbook_notify_unsubscribe(
    &self,
    biz: Value,
  ) -> Result<FundAccountbookNotifyUnsubscribeResponse> {
    validate_json_fields(&biz, &["account_book_id", "product_code", "biz_scene"])?;
    self
      .post_json(PATH_FUND_ACCOUNTBOOK_NOTIFY_UNSUBSCRIBE, &biz)
      .await
  }

  /// `GET /v3/alipay/fund/accountbook/notify/query` — query account book
  /// notification subscription.
  pub async fn fund_accountbook_notify_query(
    &self,
    query: &BTreeMap<String, String>,
  ) -> Result<FundAccountbookNotifyQueryResponse> {
    require_query_field(query, "product_code")?;
    require_query_field(query, "biz_scene")?;
    self.get_query(PATH_FUND_ACCOUNTBOOK_NOTIFY_QUERY, query).await
  }

  /// Decrypt an Alipay-encrypted mobile phone number with the app AES key.
  ///
  /// The encrypted value is base64-encoded AES-CBC ciphertext (zero IV,
  /// PKCS#5/PKCS#7 padding) whose plaintext is a JSON document containing
  /// `code`, `msg`, `subCode`, `subMsg` and `mobile`. The AES key comes from
  /// [`AlipayConfig::aes_key`] (base64-encoded 16/24/32-byte key).
  pub fn mobile_phone_number_decryption(
    &self,
    encrypted: &str,
  ) -> Result<MobilePhoneNumberDecryptionResponse> {
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD as BASE64;

    let aes_key_b64 = self
      .config
      .aes_key
      .as_deref()
      .filter(|key| !key.trim().is_empty())
      .ok_or_else(|| Error::config("alipay aes_key is empty"))?;
    let key = BASE64
      .decode(aes_key_b64.trim())
      .map_err(|e| Error::crypto(format!("invalid alipay aes_key base64: {e}")))?;
    let data = BASE64
      .decode(encrypted.trim())
      .map_err(|e| Error::crypto(format!("invalid alipay encrypted phone base64: {e}")))?;
    if data.is_empty() || data.len() % 16 != 0 {
      return Err(Error::crypto(
        "alipay encrypted phone ciphertext is not a multiple of 16 bytes",
      ));
    }
    let decrypted = match key.len() {
      16 => aes_cbc_decrypt_zero_iv::<aes::Aes128>(&key, &data)?,
      24 => aes_cbc_decrypt_zero_iv::<aes::Aes192>(&key, &data)?,
      32 => aes_cbc_decrypt_zero_iv::<aes::Aes256>(&key, &data)?,
      other => {
        return Err(Error::crypto(format!(
          "unsupported alipay AES key length: {other} bytes"
        )));
      }
    };
    let resp: MobilePhoneNumberDecryptionResponse = serde_json::from_slice(&decrypted)?;
    if !resp.code.is_empty() && resp.code != "10000" {
      return Err(Error::Channel(rspay_core::ChannelError::new(
        resp.code.clone(),
        if resp.sub_msg.is_empty() {
          resp.msg.clone()
        } else {
          resp.sub_msg.clone()
        },
      )));
    }
    Ok(resp)
  }

  // ------------------------------------------------------------------
  // Notify handling (same form-urlencoded format as v2)
  // ------------------------------------------------------------------

  /// Verify an asynchronous notification body (form-urlencoded) and return
  /// the decoded parameters.
  pub fn verify_notify_params(&self, body: &[u8]) -> Result<BTreeMap<String, String>> {
    verify_notify_params_with(&self.config, body)
  }

  /// Verify a notification and parse it into the typed [`AlipayNotify`]
  /// (gopay `ParseNotifyResult` parity).
  pub fn parse_notify(&self, body: &[u8]) -> Result<AlipayNotify> {
    crate::client::parse_notify_with(&self.config, body)
  }

  /// Verify a notification and translate it into a unified [`NotifyEvent`].
  pub fn verify_notify(&self, request: &NotifyRequest) -> Result<NotifyEvent> {
    verify_notify_with(&self.config, request)
  }
}

fn require_path_segment<'a>(value: &'a str, name: &str) -> Result<&'a str> {
  let value = value.trim();
  if value.is_empty() {
    return Err(Error::invalid_param(format!("{name} must not be empty")));
  }
  Ok(value)
}

fn require_query_field(query: &BTreeMap<String, String>, key: &str) -> Result<()> {
  match query.get(key) {
    Some(value) if !value.trim().is_empty() => Ok(()),
    _ => Err(Error::invalid_param(format!("{key} must not be empty"))),
  }
}

fn require_any_query_field(query: &BTreeMap<String, String>, keys: &[&str]) -> Result<()> {
  if keys
    .iter()
    .any(|key| query.get(*key).is_some_and(|value| !value.trim().is_empty()))
  {
    Ok(())
  } else {
    Err(Error::invalid_param(format!(
      "one of {} must not be empty",
      keys.join(" / ")
    )))
  }
}

/// One file part of a v3 multipart upload.
#[derive(Debug, Clone)]
pub struct MiniAppUploadFile<'a> {
  /// Form field name (e.g. `app_logo`, `first_screen_shot`).
  pub field: &'a str,
  /// File name sent in the `Content-Disposition` header.
  pub file_name: &'a str,
  /// Part content type.
  pub content_type: &'a str,
  /// Raw file bytes.
  pub bytes: &'a [u8],
}

impl<'a> MiniAppUploadFile<'a> {
  /// Create a file part.
  pub fn new(field: &'a str, file_name: &'a str, content_type: &'a str, bytes: &'a [u8]) -> Self {
    Self {
      field,
      file_name,
      content_type,
      bytes,
    }
  }
}

struct MultipartFile<'a> {
  field: &'a str,
  file_name: &'a str,
  content_type: &'a str,
  bytes: &'a [u8],
}

fn require_any_json_field(biz: &Value, keys: &[&str]) -> Result<()> {
  if keys.iter().any(|key| json_str(biz, key).is_some()) {
    Ok(())
  } else {
    Err(Error::invalid_param(format!(
      "one of {} must not be empty",
      keys.join(" / ")
    )))
  }
}

/// AES-CBC decrypt with an all-zero IV and PKCS#5/PKCS#7 unpadding.
fn aes_cbc_decrypt_zero_iv<C>(key: &[u8], data: &[u8]) -> Result<Vec<u8>>
where
  C: aes::cipher::BlockCipherDecrypt
    + aes::cipher::KeyInit
    + aes::cipher::BlockSizeUser<BlockSize = aes::cipher::consts::U16>,
{
  let cipher = C::new_from_slice(key).map_err(|e| Error::crypto(format!("AES key error: {e}")))?;
  let mut out = data.to_vec();
  let mut previous = [0u8; 16];
  let (chunks, _) = out.as_chunks_mut::<16>();
  for (block_index, chunk) in chunks.iter_mut().enumerate() {
    let mut decrypted = aes::cipher::Block::<C>::default();
    decrypted.copy_from_slice(chunk);
    cipher.decrypt_block(&mut decrypted);
    for (index, byte) in decrypted.iter_mut().enumerate() {
      *byte ^= previous[index];
    }
    let ciphertext = &data[block_index * 16..block_index * 16 + 16];
    previous.copy_from_slice(ciphertext);
    chunk.copy_from_slice(&decrypted);
  }
  let pad = usize::from(*out.last().unwrap_or(&0));
  if pad == 0 || pad > 16 || out.len() < pad {
    return Err(Error::crypto("invalid alipay encrypted phone padding"));
  }
  out.truncate(out.len() - pad);
  Ok(out)
}

fn parse_method(method: &str) -> Result<reqwest::Method> {
  let upper = method.trim().to_ascii_uppercase();
  match upper.as_str() {
    "GET" => Ok(reqwest::Method::GET),
    "POST" => Ok(reqwest::Method::POST),
    "PUT" => Ok(reqwest::Method::PUT),
    "PATCH" => Ok(reqwest::Method::PATCH),
    "DELETE" => Ok(reqwest::Method::DELETE),
    other => Err(Error::invalid_param(format!("unsupported HTTP method: {other}"))),
  }
}

/// Encode query parameters sorted by key with spaces as `%20` (Alipay v3
/// expects `%20` rather than `+` in signed URIs).
fn encode_query(query: &BTreeMap<String, String>) -> String {
  let encoded = crate::sign::encode_url_params(query);
  encoded.replace('+', "%20")
}

fn random_string(len: usize) -> String {
  const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
  let mut rng = rand::rng();
  (0..len)
    .map(|_| CHARSET[rng.random_range(0..CHARSET.len())] as char)
    .collect()
}

fn trade_state_from_status(status: Option<&str>) -> TradeState {
  match status.unwrap_or_default() {
    "TRADE_SUCCESS" | "TRADE_FINISHED" => TradeState::Paid,
    "WAIT_BUYER_PAY" => TradeState::Pending,
    "TRADE_CLOSED" => TradeState::Closed,
    other => TradeState::Unknown(other.to_string()),
  }
}

fn transfer_state_from_status(status: Option<&str>) -> TransferState {
  match status {
    Some("SUCCESS") => TransferState::Success,
    Some("FAIL") => TransferState::Failed,
    Some("DEALING" | "PROCESSING") => TransferState::Processing,
    Some(other) => TransferState::Unknown(other.to_string()),
    None => TransferState::Accepted,
  }
}

#[async_trait]
impl PaymentChannel for AlipayV3Client {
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

    let notify_url = request
      .notify_url
      .clone()
      .or_else(|| self.config.notify_url.clone());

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
        if let Some(url) = &notify_url {
          biz["notify_url"] = json!(url);
        }
        merge_extra(&mut biz, request.extra.as_ref());
        let resp: TradePrecreateResponse = self.post_json(PATH_TRADE_PRECREATE, &biz).await?;
        let raw = serde_json::to_value(&resp)?;
        let qr_code = resp.qr_code.clone().filter(|s| !s.is_empty()).ok_or_else(|| {
          Error::UnexpectedResponse("alipay v3 precreate response missing qr_code".to_string())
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
          "buyer_open_id": openid,
        });
        if let Some(body) = &request.body {
          biz["body"] = json!(body);
        }
        if let Some(timeout) = &request.timeout_express {
          biz["timeout_express"] = json!(timeout);
        }
        if let Some(url) = &notify_url {
          biz["notify_url"] = json!(url);
        }
        merge_extra(&mut biz, request.extra.as_ref());
        let resp: TradeCreateResponse = self.post_json(PATH_TRADE_CREATE, &biz).await?;
        let raw = serde_json::to_value(&resp)?;
        let trade_no = resp.trade_no.clone().filter(|s| !s.is_empty()).ok_or_else(|| {
          Error::UnexpectedResponse("alipay v3 trade.create response missing trade_no".to_string())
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
        let mut overrides = notify_override(&self.config);
        if let Some(url) = &request.notify_url {
          overrides.insert("notify_url".to_string(), url.clone());
        }
        if let Some(url) = &request.return_url {
          overrides.insert("return_url".to_string(), url.clone());
        }
        let biz = page_biz(request, "QUICK_MSECURITY_PAY");
        let params = build_v2_params(&self.config, "alipay.trade.app.pay", Some(&biz), &overrides)?;
        let order_str = crate::sign::encode_url_params(&params);
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::SdkParams {
            params: json!({ "order_str": order_str }),
          },
          raw: None,
        })
      }
      PaymentScene::H5 => {
        let mut overrides = notify_override(&self.config);
        if let Some(url) = &request.notify_url {
          overrides.insert("notify_url".to_string(), url.clone());
        }
        if let Some(url) = &request.return_url {
          overrides.insert("return_url".to_string(), url.clone());
        }
        let biz = page_biz(request, "QUICK_WAP_WAY");
        let url = build_redirect_url_with(&self.config, "alipay.trade.wap.pay", &biz, &overrides)?;
        Ok(CreatePaymentResponse {
          out_trade_no: request.out_trade_no.clone(),
          payload: PaymentPayload::RedirectUrl { url },
          raw: None,
        })
      }
      PaymentScene::Page => {
        let mut overrides = notify_override(&self.config);
        if let Some(url) = &request.notify_url {
          overrides.insert("notify_url".to_string(), url.clone());
        }
        if let Some(url) = &request.return_url {
          overrides.insert("return_url".to_string(), url.clone());
        }
        let biz = page_biz(request, "FAST_INSTANT_TRADE_PAY");
        let url = build_redirect_url_with(&self.config, "alipay.trade.page.pay", &biz, &overrides)?;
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
    let resp = self
      .trade_query(&TradeQueryRequest {
        out_trade_no: request.out_trade_no.clone(),
        trade_no: request.trade_no.clone(),
        ..TradeQueryRequest::default()
      })
      .await?;
    let state = trade_state_from_status(resp.trade_status.as_deref());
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
    self
      .trade_close(&TradeCloseRequest {
        out_trade_no: Some(request.out_trade_no.clone()),
        ..TradeCloseRequest::default()
      })
      .await?;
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
    let resp: TradeRefundResponse = self.post_json(PATH_TRADE_REFUND, &biz).await?;
    let raw = serde_json::to_value(&resp)?;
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
    let resp = self
      .trade_refund_query(&TradeFastPayRefundQueryRequest {
        out_trade_no: Some(request.out_trade_no.clone()),
        out_request_no: request.out_refund_no.clone(),
        ..TradeFastPayRefundQueryRequest::default()
      })
      .await?;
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
    AlipayV3Client::verify_notify(self, request)
  }

  fn notify_ack(&self) -> NotifyAck {
    NotifyAck::alipay_success()
  }

  fn notify_failure_ack(&self, reason: &str) -> NotifyAck {
    let _ = reason;
    NotifyAck::alipay_failure()
  }
}

#[async_trait]
impl SettlementChannel for AlipayV3Client {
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
      .map(|receiver| RoyaltyParameter {
        royalty_type: Some("transfer".to_string()),
        trans_out: Some(payer.clone()),
        trans_out_type: Some("userId".to_string()),
        trans_in_type: Some(receiver.account_type.clone()),
        trans_in: receiver.account.clone(),
        trans_in_name: receiver.name.clone(),
        amount: Some(receiver.amount.to_yuan_string()),
        desc: receiver.description.clone(),
        ..RoyaltyParameter::default()
      })
      .collect();
    let settle = TradeOrderSettleRequest {
      out_request_no: request.out_settle_no.clone(),
      trade_no: request.trade_no.clone(),
      royalty_parameters,
      ..TradeOrderSettleRequest::default()
    };
    let mut body = serde_json::to_value(&settle)?;
    if let Some(extra) = &request.extra {
      if let Some(operator_id) = extra.get("operator_id").and_then(Value::as_str) {
        body["operator_id"] = json!(operator_id);
      }
      if let Some(royalty_mode) = extra.get("royalty_mode").and_then(Value::as_str) {
        body["royalty_mode"] = json!(royalty_mode);
      }
      if let Some(extend_params) = extra.get("extend_params") {
        body["extend_params"] = extend_params.clone();
      }
    }
    let resp: TradeOrderSettleResponse = self.post_json(PATH_TRADE_ORDER_SETTLE, &body).await?;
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
      .trade_order_settle_query(&TradeOrderSettleQueryRequest {
        out_request_no: Some(request.out_settle_no.clone()),
        trade_no: request.trade_no.clone(),
        ..TradeOrderSettleQueryRequest::default()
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
        ..PayeeInfo::default()
      },
      TransferPayee::OpenId { openid, name } => PayeeInfo {
        identity: openid.clone(),
        identity_type: "ALIPAY_OPEN_ID".to_string(),
        name: name.clone(),
        ..PayeeInfo::default()
      },
      TransferPayee::BankCard { .. } => {
        return Err(Error::invalid_param(
          "alipay v3 fund.trans.uni.transfer requires an Alipay account; use BankCard transfer APIs instead",
        ));
      }
    };
    let transfer = FundTransUniTransferRequest {
      out_biz_no: request.out_bill_no.clone(),
      trans_amount: request.amount.to_yuan_string(),
      product_code: "TRANS_ACCOUNT_NO_PWD".to_string(),
      biz_scene: Some("DIRECT_TRANSFER".to_string()),
      payee_info,
      order_title: Some(request.description.clone()),
      ..FundTransUniTransferRequest::default()
    };
    let mut body = serde_json::to_value(&transfer)?;
    if let Some(extra) = &request.extra {
      merge_extra(&mut body, Some(extra));
    }
    let resp: FundTransUniTransferResponse = self.post_json(PATH_FUND_TRANS_UNI_TRANSFER, &body).await?;
    Ok(TransferResponse {
      out_bill_no: resp
        .out_biz_no
        .clone()
        .unwrap_or_else(|| request.out_bill_no.clone()),
      bill_id: resp.order_id.clone(),
      state: transfer_state_from_status(resp.status.as_deref()),
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn query_transfer(&self, request: &QueryTransferRequest) -> Result<TransferQueryResponse> {
    if request.out_bill_no.trim().is_empty() {
      return Err(Error::invalid_param("out_bill_no must not be empty"));
    }
    let resp = self
      .fund_trans_common_query(&FundTransCommonQueryRequest {
        product_code: Some("TRANS_ACCOUNT_NO_PWD".to_string()),
        biz_scene: Some("DIRECT_TRANSFER".to_string()),
        out_biz_no: Some(request.out_bill_no.clone()),
        ..FundTransCommonQueryRequest::default()
      })
      .await?;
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
      state: transfer_state_from_status(resp.status.as_deref()),
      amount,
      raw: serde_json::to_value(&resp).ok(),
    })
  }
}

#[async_trait]
impl BillChannel for AlipayV3Client {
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
    let smid = request
      .extra
      .as_ref()
      .and_then(|extra| extra.get("smid"))
      .and_then(Value::as_str)
      .map(str::to_string);
    let resp = self
      .bill_download_url_query(&BillDownloadUrlQueryRequest {
        bill_type: bill_type.to_string(),
        bill_date: request.bill_date.clone(),
        smid,
      })
      .await?;
    let download_url = resp
      .bill_download_url
      .clone()
      .filter(|s| !s.is_empty())
      .ok_or_else(|| {
        Error::UnexpectedResponse("alipay v3 bill response missing bill_download_url".to_string())
      })?;
    Ok(BillResponse {
      download_url,
      hash_type: None,
      hash_value: None,
      raw: serde_json::to_value(&resp).ok(),
    })
  }

  async fn download_bill(&self, download_url: &str) -> Result<Vec<u8>> {
    AlipayV3Client::download_bill(self, download_url).await
  }
}
