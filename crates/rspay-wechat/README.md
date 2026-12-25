# rspay-wechat

[![Crates.io](https://img.shields.io/crates/v/rspay-wechat.svg)](https://crates.io/crates/rspay-wechat)
[![docs.rs](https://img.shields.io/docsrs/rspay-wechat)](https://docs.rs/rspay-wechat)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/rspay-rs/rspay/blob/main/LICENSE)

WeChat Pay (微信支付) channel for rspay, covering API v3 and the legacy v2 XML protocol.

## API v3 (`WechatClient`)

- `WECHATPAY2-SHA256-RSA2048` request signing
- JSAPI / 小程序、Native、H5、App 下单；订单查询、关单、退款、退款查询
- 分账（申请 / 查询 / 回退 / 解冻 / 接收方管理）、商家转账（批次 + 新版单笔）、对账单
- 合单支付（Native / JSAPI / App / H5、查询、关单）与服务商支付（Native / JSAPI / App / H5、查询、关单）
- 委托代扣（预签约、协议查询 / 解约、预约扣费创建 / 查询、受理扣款）
- 电商收付通：二级商户进件、分账 / 补差 / 退款、余额与来账查询、余额提现与平台预约提现
- 支付分：商户预授权、授权查询 / 解除、服务订单创建 / 查询 / 取消 / 修改 / 完结 / 催收 / 同步、创单结单合并
- 消费者投诉：通知回调地址管理、投诉列表 / 详情 / 协商历史、回复 / 完结 / 更新退款审批 / 即时服务、图片上传下载
- 营销：代金券（批次 / 券详情 / 可用商户与单品 / 用户券 / 核销与退款明细 / 回调地址）、商家券（批次 / 核销 / 用户券 /
  预存 code / 关联订单 / 发放 / 退券 / 失效 / 补差付款 / 回调地址）、支付有礼（活动 / 指定商品 / 终止 / 发券商户）、
  点金计划（开关 / 商家小票 / 同业过滤 / 广告展示）
- 电子发票：发票卡券模板、开发选项配置、抬头填写链接 / 用户抬头、商户开票基础信息 / 税收分类编码、
  开具 / 冲红 / 查询 / 下载信息 / 上传文件 / 插入卡包
- 特约商户进件：提交申请单 / 查询申请状态、修改 / 查询结算账户、查询结算账户修改申请状态
- 免确认收款授权：转账并授权、单独授权、查询授权结果、解除授权
- 扩展服务：付款码支付 / 撤销（直连与服务商）、异常退款、支付分服务商模式、先享卡（预领卡 / 用户记录 / 查询）、
  QQ 小程序 H5 下单 / 合单 H5 下单、新版商家转账电子回单（申请 / 查询 / 下载）、`pay_sign_of_jsapi` / `pay_sign_of_app` / `pay_sign_of_applet`、
  支付即服务（服务人员注册 / 分配 / 查询 / 更新）、智慧商圈（积分同步 / 授权查询 / 待积分状态 / 停车同步）、
  停车服务（车牌服务查询 / 入场 / 扣费 / 订单查询）、合作营销（建立 / 终止 / 列表）、商户违规通知回调地址、
  特约商户管控查询、媒体图片 / 视频上传下载、营销图片上传、银行组件（开户行 / 银行列表 / 省市区 / 支行）、
  掌纹支付、医保自费混合支付、分账剩余待分金额 / 最大分账比例、特约商户资金账单 / 单个子商户资金账单 /
  商户银行来账 / 提现异常文件、服务商批量转账（发起 / 查询 / 明细）、代扣预扣费通知、
  支付分确认 `score_pay_params` 与加密账单密钥解密 `decrypt_ecommerce_bill_detail_key`
- 直连商户强类型交易 / 退款：`native_prepay` / `jsapi_prepay` / `app_prepay` / `h5_prepay`、
  `query_order_by_transaction_id` / `query_order_by_out_trade_no`（`QueryOrderResponse`）、
  `close_order`、`refund_order` / `refund_query`（`RefundOrderResponse`，含 `RefundAmount` 出资明细与
  `RefundPromotionDetail` / `RefundGoodsDetail`）
- 支付分签名别名 `pay_sign_of_app_score` / `pay_sign_of_jsapi_score` / `pay_sign_of_applet_score`、
  `score_pay_params_for`；独立 RSA-OAEP 加解密 `encrypt_text` / `decrypt_text`
- 平台证书自动下载、解密、选择与定时刷新（`GET /v3/certificates`）
- 响应与回调验签（平台证书 / 微信支付公钥）、AES-256-GCM 回调解密、RSA-OAEP 敏感字段加解密
- 强类型回调解析：`parse_notify` + `decrypt_notify_pay` / `partner_pay` / `refund` / `partner_refund` /
  `combine` / `score` / `score_permission` / `profit_share` / `busifavor` / `parking_in` / `parking_pay` /
  `coupon_use` / `invoice_title` / `invoice` / `violation` / `transfer_batch` / `transfer_bills` /
  `complaint`（对应 gopay `V3ParseNotify` + `Decrypt*CipherText`）

## API v2 XML (`v2::WechatV2Client`)

- MD5 / HMAC-SHA256 signing (`k=v&...&key=API_KEY`, uppercase hex)
- 统一下单、付款码支付、订单查询、关单、撤销、退款、退款查询、交易保障上报 (`report`)
- 企业付款 / 付款到银行卡、分账、现金红包 / 裂变红包 / 小程序红包、账单下载
- 海关申报（提交 / 查询 / 重推）
- 委托代扣（公众号 / APP / H5 纯签约、支付中签约、申请扣款、解约、签约关系查询）
- 微信开放平台 OAuth2 工具（`WechatOauth2Client`）
- 支付回调验签、退款回调解密（AES-256-ECB）、JSAPI / App `paySign`
- Sandbox mode (`/sandboxnew` path rewriting + sandbox sign key), optional client certificate

## Example

```rust,no_run
use rspay_core::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};
use rspay_wechat::{WechatClient, WechatConfig};

# async fn demo() -> rspay_core::Result<()> {
let config = WechatConfig::new(
  "1900000001",
  "wx1234567890abcdef",
  "MERCHANT_CERT_SERIAL",
  "0123456789ABCDEF0123456789ABCDEF",
  std::fs::read_to_string("apiclient_key.pem").unwrap(),
)?
.auto_refresh_platform_certs(true);
let client = WechatClient::new(config)?;
client.init_platform_certificates().await?;

let resp = client
  .create_payment(
    &CreatePaymentRequest::new(
      "ORDER_0001",
      Amount::from_cents(1),
      "Demo order",
      PaymentScene::Native,
    )
    .with_notify_url("https://example.com/wechat/notify"),
  )
  .await?;
println!("{resp:?}");
# Ok(())
# }
```
