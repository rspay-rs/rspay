# rspay

[![Crates.io](https://img.shields.io/crates/v/rspay.svg)](https://crates.io/crates/rspay)
[![docs.rs](https://img.shields.io/docsrs/rspay)](https://docs.rs/rspay)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

A Rust payment SDK comparable to [`go-pay/gopay`](https://github.com/go-pay/gopay) — a unified, async-first
aggregation of Chinese payment channels.

## Features

- **Alipay (支付宝 openapi v2 & OpenAPI v3)**
  - RSA2 / RSA request signing, PKCS#1 and PKCS#8 keys, bare base64 keys
  - Public-key mode and **public-key certificate mode** (`app_cert_sn`, `alipay_root_cert_sn`)
  - v2: `alipay.trade.precreate`, `alipay.trade.create`, `alipay.trade.app.pay`,
    `alipay.trade.wap.pay`, `alipay.trade.page.pay`
  - v2: `alipay.trade.query`, `alipay.trade.close`, `alipay.trade.cancel`, `alipay.trade.refund`,
    `alipay.trade.page.refund`, `alipay.trade.fastpay.refund.query`
  - v2: `alipay.trade.pay` (条码支付), `alipay.trade.order.pay`, `alipay.trade.orderinfo.sync`,
    `alipay.trade.customs.declare` (报关), `alipay.acquire.customs` / `alipay.overseas.acquire.customs.query`
    (旧版 MAPI 报关)
  - v2: `alipay.trade.order.settle`, `alipay.trade.order.settle.query` (分账)
  - v2: `alipay.fund.trans.uni.transfer`, `alipay.fund.trans.common.query` / `order.query` / `refund` (转账),
    `alipay.fund.account.query`, `alipay.fund.trans.payee.bind.query`,
    `alipay.fund.auth.order.freeze` / `voucher.create` / `unfreeze` / `operation.detail.query` / `cancel` (资金授权)
  - v2: 订阅（`alipay.trade.product.*` / `price.*` / `customer.create` / `subscription.*`）、
    支付开票（`alipay.commerce.ec.industryinvoice.*`）
  - v2: 营销（现金红包活动、营销卡片、推广二维码、订单券咨询、支付券 / 商家券活动 `alipay.marketing.activity.*`、
    营销图片上传 `alipay.marketing.material.image.upload`、推广计划 `alipay.marketing.activity.delivery.*`）
  - v2: 会员 / 用户（`alipay.system.oauth.token`、`alipay.user.*`、`alipay.open.auth.userauth.relationship.query`、
    `koubei.member.data.isv.create`）、芝麻信用（`zhima.*`）
  - v2: ISV 应用授权 / 分账关系 / 结算 / 风控（`alipay.open.auth.token.app*`、`alipay.open.app.alipaycert.download`、
    `alipay.trade.royalty.relation.*`、`alipay.trade.settle.confirm`、`alipay.trade.royalty.rate.query`、
    `alipay.security.risk.customerrisk.send`、`alipay.pay.app.marketing.consult`）
  - v2: `alipay.data.dataservice.bill.downloadurl.query` (对账单下载)、余额 / 账务明细 / 电子回单
    （`alipay.data.bill.*`）、广告投放与推广页（`alipay.data.dataservice.ad.*` / `xlight.task.query`）、
    特殊费率申请（`alipay.open.fee.adjust.apply`，multipart）
  - v2: 人脸核身 / 活体检测（`datadigital.fincloud.generalsaas.face.*`）、OCR（`...ocr.*`）、刷脸支付
    （`zoloz.authentication.*`）、消费者投诉与风险识别（`alipay.security.risk.*`）、commerce
    （`alipay.commerce.*`）、蚂蚁店铺（`ant.merchant.expand.*`）、口碑（`koubei.trade.*`）、
    棋盘密云（`alipay.merchant.qipan.*` / `alipay.marketing.qipan.*`）
  - v2: 第三方应用开发（`alipay.open.app.api.*` / `alipay.open.appinfo.*`）、批量转账
    （`alipay.fund.batch.*`）、现金红包支付（`alipay.fund.trans.app.pay` / `page.pay`）、
    订单咨询 / 花呗结算 / 网商订单 / 还款账单（`alipay.trade.advance.consult`、
    `alipay.pcredit.huabei.auth.settle.apply`、`mybank.payment.trade.order.create`、`alipay.trade.repaybill.query`）
  - Synchronous response verification over the exact raw JSON response node
  - Asynchronous notification verification and parsing: `parse_notify` returns typed
    `AlipayNotify` (expanding `fund_bill_list` / `voucher_detail_list`) with `raw` fields
  - **OpenAPI v3** (`AlipayV3Client`): `ALIPAY-SHA256withRSA` Authorization header signing,
    `alipay-timestamp` / `alipay-nonce` / `alipay-signature` response verification,
    `/v3/alipay/trade/*` (pay / precreate / create / query / close / cancel / refund /
    refund query), `alipay.trade.order.settle` + query, `alipay.fund.trans.uni.transfer` +
    common query, bill download URL query; App / H5 / Page payments reuse the v2 signed
    URL format
  - OpenAPI v3 营销：商家券活动、活动咨询 / 查询、推广计划、multipart 素材上传（营销图片 / 门店素材 /
    商品图片）、现金红包、订单券咨询、会员卡模板 / 开卡表单 / 查询 / 更新 / 删卡 / 消息通知
  - OpenAPI v3 会员 / 资金 / 人脸 / 芝麻 GO / 广告 / 蚂蚁店铺 / 小程序 / 棋盘：OAuth 换 token、
    身份认证、会员授权信息、解除授权明细、代扣协议查询 / 解约、分账关系 / 比例 / 剩余金额 / 订单信息同步、
    资金授权冻结 / 解冻 / 发码 / 详情、资金账户 / 额度、多步转账 / 退回、人脸核身 / 活体 / 二要素 /
    银行卡 / 手机号三要素 / OCR、芝麻 GO、广告投放与落地页、蚂蚁店铺、小程序版本管理与体验版、
    棋盘密云人群 / 标签 / 扩展 / 灰黑产；补充电子回单、刷脸支付、芝麻先享后付、ISV 应用授权 / AES、
    小程序二维码 / 基础信息 / 类目 / 收藏引导、资金转账 / 记账本
- **WeChat Pay (微信支付 API v3 & v2 XML)**
  - v3: `WECHATPAY2-SHA256-RSA2048` request signing
  - v3: JSAPI / 小程序、Native、H5、App 下单
  - v3: 订单查询、关单、退款、退款查询
  - v3: 分账：`POST /v3/profitsharing/orders`、查询、回退、解冻、添加/删除接收方
  - v3: 商家转账：`POST /v3/transfer/batches` 批次 + 新版 `/v3/fund-app/mch-transfer/transfer-bills`
    单笔转账 / 撤销 / 查询、转账电子回单
  - v3: 对账单：交易账单 / 资金账单 / 分账账单申请与下载
  - v3: 合单支付：Native / JSAPI / App / H5 合单下单、合单查询、合单关单
  - v3: 服务商支付：Native / JSAPI / App / H5 下单、按微信单号 / 商户单号查询、关单
  - v3: 委托代扣（扣费服务）：小程序 / JSAPI / App / H5 预签约、协议查询 / 解约、预约扣费创建 / 查询、受理扣款
  - v3: 电商收付通：二级商户进件 / 申请状态查询、分账（请求 / 查询 / 回退 / 完结 / 待分金额 / 接收方管理）、
    补差（请求 / 回退 / 取消）、退款（申请 / 查询 / 垫付回补）、余额与来账查询、余额提现 / 平台预约提现
  - v3: 支付分：商户预授权、授权查询 / 解除（协议号 / openid）、服务订单创建 / 查询 / 取消 / 修改 / 完结 /
    催收 / 同步、创单结单合并
  - v3: 消费者投诉：通知回调地址管理、投诉列表 / 详情 / 协商历史、回复 / 完结 / 更新退款审批 / 即时服务、
    反馈图片上传下载
  - v3: 营销：代金券（批次创建 / 激活 / 暂停 / 重启 / 列表 / 详情 / 发放、券详情 / 可用商户 / 可用单品 / 用户券、
    核销与退款明细、回调地址）、商家券（批次创建 / 详情 / 预算与信息修改、核销、用户券、预存 code、关联 / 取消关联、
    发放 / 退券 / 失效、补差付款、回调地址）、支付有礼（活动创建 / 列表 / 详情 / 指定商品 / 终止 / 发券商户增删查）、
    点金计划（开关、商家小票、同业过滤、广告展示）
  - v3: 电子发票：发票卡券模板、开发选项配置、抬头填写链接 / 用户抬头、商户开票基础信息 / 税收分类编码、
    开具 / 冲红 / 查询 / 下载信息 / 上传文件 / 插入卡包
  - v3: 特约商户进件：提交申请单 / 查询申请状态、修改 / 查询结算账户、查询结算账户修改申请状态
  - v3: 免确认收款授权：转账并授权、单独授权、查询授权结果、解除授权
  - v3: QQ 小程序 H5 / 合单 H5 下单、新版商家转账电子回单、支付调起签名参数（JSAPI / App / 小程序）
  - v3: 直连商户强类型交易 / 退款：`native_prepay` / `jsapi_prepay` / `app_prepay` / `h5_prepay`、
    按微信单号 / 商户单号查询（`QueryOrderResponse`）、关单、`refund_order` / `refund_query`
    （`RefundOrderResponse`，含 `RefundAmount` 出资明细与 `RefundPromotionDetail`）、
    支付分签名别名 `pay_sign_of_*_score` 与独立 `encrypt_text` / `decrypt_text`
  - v3: 付款码支付 / 撤销（直连与服务商）、异常退款、支付分服务商模式（创建 / 查询 / 取消 / 完结）、
    支付分确认参数（`score_pay_params`）、先享卡、支付即服务（服务人员）、智慧商圈、停车服务、
    合作营销、商户违规通知回调地址、特约商户管控查询、媒体上传 / 下载、营销图片上传、
    银行组件、掌纹支付、医保自费混合支付、分账剩余待分金额 / 最大分账比例、
    特约商户资金账单 / 子商户资金账单 / 商户银行来账 / 提现异常文件、服务商批量转账、
    代扣预扣费通知、加密账单密钥解密
  - v3: **Platform certificate auto-download** (`GET /v3/certificates`), AES-256-GCM decryption,
    newest-certificate selection and optional 12-hour background refresh
  - v3: Response and notification signature verification (platform certificate or WeChat Pay public key)
  - v3: Notification decryption with AES-256-GCM
  - v3: Typed notification decryption: `parse_notify` + `decrypt_notify_pay` / `partner_pay` /
    `refund` / `partner_refund` / `combine` / `score` / `score_permission` / `profit_share` /
    `busifavor` / `parking_in` / `parking_pay` / `coupon_use` / `invoice_title` / `invoice` /
    `violation` / `transfer_batch` / `transfer_bills` / `complaint`
  - v3: Sensitive-field RSA-OAEP encryption / decryption
  - **v2 XML** (`WechatV2Client`): MD5 / HMAC-SHA256 signing (`k=v&...&key=API_KEY`, uppercase hex)
  - v2: 统一下单、付款码支付、订单查询、关单、撤销
  - v2: 退款、退款查询、交易账单 / 资金账单下载、订单评价拉取
  - v2: 企业付款、企业付款查询、付款到银行卡、RSA 加密公钥获取
  - v2: 分账（单次 / 多次 / 查询 / 完结 / 回退 / 接收方管理）
  - v2: 现金红包 / 裂变红包 / 小程序红包发放与查询
  - v2: 海关申报（提交 / 查询 / 重推）
  - v2: 委托代扣（公众号 / APP / H5 纯签约、支付中签约、申请扣款、解约、签约关系查询）
  - v2: 微信开放平台 OAuth2 工具（`WechatOauth2Client`：code 换 token、刷新、校验、用户信息）
  - v2: 支付回调验签、退款回调解密（AES-256-ECB）、JSAPI / App `paySign`
  - v2: Sandbox mode (`/sandboxnew` path rewriting + sandbox sign key), optional client certificate
    for refund / reverse / transfer / profit-sharing / red-packet APIs
- **Douyin Pay (抖音支付)**
  - `DouyinPay-RSA` request signing, response verification with timestamp window
  - App / JSAPI / Native / H5 下单，订单查询、关单、退款、退款查询
  - 响应与回调验签（平台证书，按 `Douyinpay-Serial` 匹配）
  - 回调解密（AES-256-GCM，支持任意长度 nonce）
  - 强类型回调解析：`parse_notify` + `decrypt_notify_pay` / `decrypt_notify_refund` /
    `decrypt_notify_profit_result` / `decrypt_notify_profit_dynamic` / `decrypt_notify_transfer`
  - 敏感字段 RSA PKCS#1 v1.5 加解密（`encrypt_sensitive` / `decrypt_sensitive` 与独立
    `encrypt_text` / `decrypt_text`）
  - 账单申请与下载（交易 / 资金 / 分账账单）
  - 分账（申请 / 查询 / 回退 / 完结 / 剩余待分 / 接收方管理）
  - 商家转账（转账 / 商户单号查询 / 抖音单号查询）
- **QQ Pay (QQ支付)**
  - XML protocol with MD5 / HMAC-SHA256 signing (`k=v&...&key=API_KEY`, uppercase hex)
  - MicroPay / UnifiedOrder (APP / JSAPI / NATIVE) / OrderQuery / CloseOrder /
    Reverse / Refund / RefundQuery
  - Trade bill / fund bill statements, red packets (create / query / bill download)
  - Notification parsing, signature verification and XML acknowledgement
  - Optional client certificate (PKCS#8 / SEC1 PEM) for refund / reverse APIs
- **Apple App Store Server API**
  - ES256 JWT bearer tokens (PKCS#8 or SEC1 P-256 keys)
  - Transaction info / history (v1 & v2), subscription statuses, order lookup,
    refund history, consumption information, notification history
  - App Store Server Notification v2 JWS decoding with certificate-chain
    verification against the bundled Apple Root CA - G3; typed `NotificationV2Request`,
    `NotificationV2Payload::decode_transaction_info` / `decode_renewal_info` and
    notification type / subtype constants
  - Legacy `verifyReceipt` endpoint
- **PayPal REST API**
  - OAuth2 client-credentials token with automatic refresh
  - Orders v2: create / detail / JSON Patch update / authorize / capture / confirm
  - Payments v2: authorization, capture, refund details and refund creation
  - Payouts: batch payout, batch/item details, cancel unclaimed item
  - Catalog Products v1 and Subscriptions v1: products, billing plans and subscriptions
    (create / detail / update / revise / suspend / cancel / activate / capture / transactions)
  - Payment Tokens v3 (vault): setup tokens and payment tokens
  - Orders v2 tracking: add tracking number and update/cancel a tracker
  - Invoicing v2: invoices, payments, refunds, templates and QR code generation
  - Webhooks: create / list / show / update / delete, event lookup and
    signature verification via `verify-webhook-signature`
  - Typed webhook notifications: `verify_webhook_notify` returns the decoded `WebhookEvent`
  - `PaymentChannel` implementation (create/query/refund/notify async verification)
- **Stripe REST API**
  - Form-encoded API with HTTP Basic secret-key auth and the `Stripe-Version` header;
    bracketed nested parameters (`metadata[order_id]`, `line_items[0][...]`) with `extra` merging
  - PaymentIntents (create / retrieve / confirm / capture / cancel / search / list, with
    `Idempotency-Key` support and optional retries on 429 / 5xx / transport errors)
  - Checkout Sessions (create / retrieve / expire / list / line items)
  - Refunds (create / retrieve / list / cancel), SetupIntents, Customers, Events, Webhook Endpoints
  - Payouts, Balance, Balance Transactions, Products and Prices
  - Billing: Subscriptions (create / retrieve / update / cancel / cancel at period end / pause /
    resume / delete discount / list / search / items) and Invoices (create / retrieve / update /
    delete / finalize / pay / void / send / mark uncollectible / list / search / lines)
  - Connect: connected accounts, account / login links, transfers, transfer reversals and
    application fee refunds
  - Payment Links, Payment Methods (create / attach / detach / list) and the Billing Portal
    (sessions + configurations)
  - Charges (create / retrieve / update / capture / list / search, charge refunds), Disputes
    (evidence submission / close) and Files (multipart upload / retrieve / list)
  - Tax: calculations, tax transactions (create from calculation / reverse), tax rates, settings
    and registrations
  - Credit Notes (create / preview / update / void / lines) and Quotes (create / finalize /
    accept / cancel / PDF / line items)
  - Radar (early fraud warnings, value lists / items), Mandates and Payment Method
    Configurations
  - Terminal: locations, configurations, connection tokens, onboarding links, readers and
    reader actions
  - Billing usage: meters, meter events / adjustments, usage alerts, credit grants and credit
    balance summary / transactions
  - Issuing: cardholders, cards, authorizations, disputes, transactions and network tokens
  - Treasury: financial accounts, transactions / entries, outbound payments / transfers, inbound
    transfers, received credits / debits and credit / debit reversals
  - Reporting report runs and authenticated file downloads (`files.stripe.com`)
  - Webhook signature verification (`Stripe-Signature`, HMAC-SHA256 over
    `{timestamp}.{raw_body}`, 5-minute tolerance, secret rotation) and typed `parse_webhook`
  - `PaymentChannel` (Checkout Sessions for Native/Page/H5, PaymentIntents with `client_secret`
    SDK params for App/Jsapi) and `BillChannel` (report runs + file download)
- **Lakala (拉卡拉)**
  - SHA-256 signing (`{partner_code}&{time}&{nonce_str}&{credential_code}`)
  - QR code / Native / H5 / JSAPI / mini program / Native JSAPI / retail / web gateway / SDK orders
  - Jump pages (QR code, H5, Alipay+ H5, WeChat / Alipay / Alipay+ JSAPI)
  - Customs reports (single / separate create, status, modify, resend)
  - Order status, close, refund, refund query
  - Exchange rate, encryption key, order list, transaction list, settlements, coupons
  - Notification verification and parsing
- **Allinpay (通联支付)**
  - RSA-SHA1 signing with `cusid` / `appid` / `signtype` / `version` / `randomstr`
  - Unified pay, scan pay, native pay, native close
  - Query, query confirm, refund, cancel, close
  - Notification verification and typed parsing (`parse_notify_data` -> `AllinpayNotify`)
- **Saobei (扫呗)**
  - MD5 signing with `access_token`
  - Mini program pay, barcode pay, query, refund, refund query
  - Notification verification and typed parsing (`parse_notify_data` -> `SaobeiNotify`)
- **CMB (招商银行) aggregated payment**
  - SM2/SM3 signing, SM4-ECB sensitive-field encryption and SM2 digital envelope
  - QR code apply, WeChat unified order, barcode pay, order query, refund, close, cancel
  - Service window pay, Alipay native / APP / WAP, order QR code, WeChat mini program order,
    UnionPay cloud pay, e-CNY unified order / payment / sub-wallet, WeChat PAP query,
    OpenID query, statement download URL, encrypted (`*_encrypted`) variants
  - Bill record (对账文件) with dedicated host config and signing protocol, `BillChannel`
  - Notification verification, typed parsing (`parse_notify_data`) and signed acknowledgement
  - Error inspection helpers: `PubResp::is_comm_fail` / `PubResp::is_system_error` and
    `is_system_error(&Error)` for `SYSTERM_ERROR` (result unknown → query the order)
- **JD Pay (京东支付)**
  - V2.0 XML envelope with 3DES-ECB field encryption and raw RSA PKCS#1 v1.5 SHA-256 signing
  - Unified order (`uniorder`), barcode pay (`fkmPay`), query, refund, revoke, refund query,
    user relation endpoints
  - PC / H5 `saveOrder` signed and encrypted form generation
  - APP SDK parameters (`signData` MD5) and notification decryption / verification
- **Meituan Pay (美团支付)**
  - JSON API with SHA-256 signing (`sorted k=v&...&key=APP_SECRET`)
  - Precreate for Native / JSAPI / App / H5, barcode pay, query, refund, refund query,
    cancel and close
  - JSAPI cashier URL + SDK parameters; notification verification (form or JSON)
- **Unified abstraction**
  - `PaymentChannel` trait implemented by every payment channel client (Apple App Store Server API
    is a subscription/notification client rather than a `PaymentChannel`)
  - Optional capability traits: `SettlementChannel` (分账 + 转账) and `BillChannel` (对账单)
  - Shared types: `Amount` (integer cents, exact decimal parsing), `PaymentScene`,
    `TradeState`, `RefundState`, `NotifyEvent`, `NotifyAck`, `Error`, `SettleRequest`, `TransferRequest`,
    `BillRequest`
  - Per-channel `notify_ack()` / `notify_failure_ack()` (Alipay `success`, WeChat XML/JSON,
    Douyin JSON, CMB signed JSON, QQ XML, ...)
  - Bill helpers: `decode_bill` (GZIP decompress + SHA1/SHA256/MD5 hash verification)
- **Notification HTTP dispatch (`rspay-notify`)**
  - `NotifyRouter`: register channels by name with an async `NotifyEvent` handler
  - Verification, handler error handling and channel acknowledgement in one call
  - `handle_any` fallback for providers sharing a single callback URL (idempotency + retry
    aware; desirable `notify_any_router` / `notify_any_handler` catch-all endpoints)
  - `register_typed` / `with_typed_channel` handlers receive the original `NotifyRequest` for
    channel-specific typed parsing (`parse_notify` / `decrypt_notify_*`)
  - Optional idempotency (`IdempotencyStore` / `MemoryIdempotencyStore`): duplicate deliveries
    skip the handler and still return the channel success ack; handler failures release the claim
  - Optional handler retry (`RetryPolicy`): exponential backoff + jitter for transient handler
    failures; verification errors and `InvalidParam` / `Config` errors are never retried
  - Built-in desirable integration (`notify_router("/notify", router)`, `notify_handler`)
  - End-to-end tests cover Alipay v2/v3, WeChat v3/v2, Douyin, CMB (signed ack), Lakala, QQ,
    Allinpay, Saobei, JD Pay, Meituan, PayPal (async webhook verification) and Stripe
    (`Stripe-Signature` HMAC verification)
- **Capability trait coverage**
  - `PaymentChannel`: Alipay v2/v3, WeChat v3/v2, Douyin, QQ, PayPal, Stripe, Lakala, Allinpay,
    Saobei, CMB, JD Pay, Meituan (Apple is a subscription/notification client)
  - `SettlementChannel`: Alipay v2/v3, WeChat v3/v2, Douyin
  - `BillChannel`: Alipay v2/v3, WeChat v3/v2, Douyin, CMB, Lakala, QQ, Stripe
- **No C toolchain needed** — uses pure-Rust `rsa`, `aes-gcm`, `x509-parser` and rustls

## Workspace layout

| Crate | Description |
|-------|-------------|
| [`rspay`](crates/rspay) | Umbrella crate with feature flags `alipay`, `wechat`, `douyin`, `qq`, `apple`, `paypal`, `stripe`, `lakala`, `allinpay`, `saobei`, `cmbpay`, `jdpay`, `meituan`, `notify` |
| [`rspay-core`](crates/rspay-core) | Shared types, cryptography, HTTP client, `PaymentChannel` trait |
| [`rspay-alipay`](crates/rspay-alipay) | Alipay openapi v2 & OpenAPI v3 channel |
| [`rspay-wechat`](crates/rspay-wechat) | WeChat Pay v3 & v2 (XML) channel |
| [`rspay-douyin`](crates/rspay-douyin) | Douyin Pay channel |
| [`rspay-qq`](crates/rspay-qq) | QQ Pay channel (XML protocol) |
| [`rspay-apple`](crates/rspay-apple) | Apple App Store Server API & notification channel |
| [`rspay-paypal`](crates/rspay-paypal) | PayPal REST API channel |
| [`rspay-stripe`](crates/rspay-stripe) | Stripe REST API channel |
| [`rspay-lakala`](crates/rspay-lakala) | Lakala (拉卡拉) channel |
| [`rspay-allinpay`](crates/rspay-allinpay) | Allinpay (通联支付) channel |
| [`rspay-saobei`](crates/rspay-saobei) | Saobei (扫呗) channel |
| [`rspay-cmbpay`](crates/rspay-cmbpay) | CMB (招商银行) aggregated payment channel |
| [`rspay-jdpay`](crates/rspay-jdpay) | JD Pay (京东支付) channel |
| [`rspay-meituan`](crates/rspay-meituan) | Meituan Pay (美团支付) channel |
| [`rspay-notify`](crates/rspay-notify) | Unified notification dispatch (`NotifyRouter`, desirable integration) |

## Installation

```toml
[dependencies]
rspay = { version = "0.2", features = ["alipay", "wechat", "douyin", "qq", "apple", "paypal", "stripe", "lakala", "allinpay", "saobei", "cmbpay", "jdpay", "meituan", "notify"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Or depend on a single channel:

```toml
[dependencies]
rspay-alipay = "0.2"
# or
rspay-wechat = "0.2"
# or
rspay-douyin = "0.2"
# or
rspay-qq = "0.2"
# or
rspay-apple = "0.2"
# or
rspay-paypal = "0.2"
# or
rspay-stripe = "0.2"
# or
rspay-lakala = "0.2"
# or
rspay-allinpay = "0.2"
# or
rspay-saobei = "0.2"
# or
rspay-cmbpay = "0.2"
# or
rspay-jdpay = "0.2"
# or
rspay-meituan = "0.2"
# or
rspay-notify = "0.2"
```

## Quick start

### Alipay Native payment

```rust
use rspay::alipay::{AlipayClient, AlipayConfig};
use rspay::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};

#[tokio::main]
async fn main() -> rspay::Result<()> {
  let config = AlipayConfig::new(
    "2021000000000000",
    std::fs::read_to_string("app_private_key.pem").unwrap(),
    std::fs::read_to_string("alipay_public_key.pem").unwrap(),
  )?;
  let client = AlipayClient::new(config)?;

  let resp = client
    .create_payment(
      &CreatePaymentRequest::new(
        "ORDER_0001",
        Amount::from_yuan_str("0.01")?,
        "Demo order",
        PaymentScene::Native,
      )
      .with_notify_url("https://example.com/alipay/notify"),
    )
    .await?;
  println!("{resp:?}");
  Ok(())
}
```

### Alipay certificate mode

```rust
use rspay::alipay::{AlipayClient, AlipayConfig};

let config = AlipayConfig::with_certs(
  "2021000000000000",
  std::fs::read_to_string("app_private_key.pem").unwrap(),
  std::fs::read("appPublicCert.crt").unwrap(),
  std::fs::read("alipayPublicCert.crt").unwrap(),
  std::fs::read("alipayRootCert.crt").unwrap(),
)?;
let client = AlipayClient::new(config)?;
```

`app_cert_sn` and `alipay_root_cert_sn` are computed with the same algorithm as the
Go SDK (Go `pkix.Name.String()` ordering + MD5), so existing certificates work as-is.

### Alipay OpenAPI v3

`AlipayV3Client` shares `AlipayConfig` with the v2 client (same keys, certificate serial
numbers and default `notify_url`). Set `v3_base_url` for sandbox or a mock server.

```rust
use rspay::alipay::v3::{AlipayV3Client, TradePrecreateRequest};
use rspay::alipay::AlipayConfig;

let config = AlipayConfig::new(
  "2021000000000000",
  std::fs::read_to_string("app_private_key.pem").unwrap(),
  std::fs::read_to_string("alipay_public_key.pem").unwrap(),
)?;
let client = AlipayV3Client::new(config)?;

let resp = client
  .trade_precreate(&TradePrecreateRequest {
    out_trade_no: "ORDER_0001".into(),
    total_amount: "0.01".into(),
    subject: "Demo order".into(),
    notify_url: Some("https://example.com/alipay/notify".into()),
    ..TradePrecreateRequest::default()
  })
  .await?;
println!("qr_code = {:?}", resp.qr_code);
```

Requests are signed with `Authorization: ALIPAY-SHA256withRSA app_id=...,app_cert_sn=...,nonce=...,timestamp=...,sign=...`
(RSA2 over `authString\nMETHOD\nuri\nbody\n[appAuthToken\n]`). Responses are verified via the
`alipay-timestamp` / `alipay-nonce` / `alipay-signature` headers over
`timestamp\nnonce\nbody\n`. App / H5 / Page payments (`PaymentScene::App`, `H5`, `Page`) still
produce v2 `gateway.do` signed parameters, matching Alipay's v3 documentation.

### WeChat Pay v3 Native payment

```rust
use rspay::wechat::{WechatClient, WechatConfig};
use rspay::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};

#[tokio::main]
async fn main() -> rspay::Result<()> {
  // Platform certificates are downloaded lazily on the first request, or
  // eagerly via `client.refresh_platform_certificates().await?`.
  // Enable `auto_refresh_platform_certs(true)` to refresh every 12 hours.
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
  Ok(())
}
```

If you use the WeChat Pay public key (instead of platform certificates), register it
manually; X.509 certificate PEMs are also accepted:

```rust
let config = WechatConfig::new(/* ... */)?
  .with_platform_key("PUB_KEY_ID_...", std::fs::read_to_string("wechat_public_key.pem").unwrap())?;
```

### Verifying asynchronous notifications

```rust
use rspay::{NotifyRequest, PaymentChannel};

// Handler body example:
let notify = NotifyRequest::new(
  headers.into_iter().map(|(k, v)| (k.to_string(), v.to_str().unwrap().to_string())).collect(),
  body_bytes,
);
let event = client.verify_notify(&notify)?;
assert_eq!(event.out_trade_no, "ORDER_0001");
```

Alipay notifications arrive as `application/x-www-form-urlencoded`; WeChat Pay v3
notifications arrive as JSON with `Wechatpay-*` signature headers and an
AES-256-GCM encrypted `resource`. Both are normalized into `NotifyEvent`.

### WeChat Pay v2 (XML)

`WechatV2Client` implements the legacy XML protocol for APIs not yet available in v3
(refunds, transfers, profit sharing, red packets, bills, etc.):

```rust
use rspay::wechat::v2::{UnifiedOrderRequest, WechatV2Client, WechatV2Config};

let config = WechatV2Config::new(
  "wx1234567890abcdef",
  "1900000001",
  "0123456789ABCDEF0123456789ABCDEF",
)?
.base_url("https://api.mch.weixin.qq.com")
.notify_url("https://example.com/wechat/notify")
.client_certificate(
  std::fs::read("apiclient_cert.pem").unwrap(),
  std::fs::read("apiclient_key.pem").unwrap(),
);
let client = WechatV2Client::new(config)?;

let resp = client
  .unified_order(&UnifiedOrderRequest {
    out_trade_no: "ORDER_0001".into(),
    body: "Demo order".into(),
    total_fee: 1,
    spbill_create_ip: "127.0.0.1".into(),
    notify_url: "https://example.com/wechat/notify".into(),
    trade_type: "NATIVE".into(),
    ..UnifiedOrderRequest::default()
  })
  .await?;
println!("code_url = {}", resp.code_url);
```

Requests are flat `<xml>` documents signed with MD5 or HMAC-SHA256
(`k=v&...&key=API_KEY`, uppercase hex). Refund, reverse, transfer, profit-sharing and
red-packet APIs require the merchant client certificate; profit-sharing APIs always use
HMAC-SHA256. Enable `sandbox(true)` to rewrite supported payment paths to `/sandboxnew/...`
and sign with the sandbox API key. Payment notifications are verified via
`parse_notify`/`verify_notify`; refund notifications (`req_info`) are decrypted with
AES-256-ECB via `parse_refund_notify`.

### Douyin Pay Native payment

```rust
use rspay::douyin::{DouyinClient, DouyinConfig};
use rspay::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};

#[tokio::main]
async fn main() -> rspay::Result<()> {
  let config = DouyinConfig::new(
    "1900000001",
    "MERCHANT_CERT_SERIAL",
    "0123456789ABCDEF0123456789ABCDEF",
    std::fs::read_to_string("apiclient_key.pem").unwrap(),
  )?
  .app_id("dy1234567890abcdef")
  .with_platform_key(
    "PLATFORM_SERIAL",
    std::fs::read_to_string("douyin_platform_cert.pem").unwrap(),
  )?;
  let client = DouyinClient::new(config)?;

  let resp = client
    .create_payment(
      &CreatePaymentRequest::new(
        "ORDER_0001",
        Amount::from_cents(1),
        "Demo order",
        PaymentScene::Native,
      )
      .with_notify_url("https://example.com/douyin/notify"),
    )
    .await?;
  println!("{resp:?}");
  Ok(())
}
```

### JD Pay Native payment

```rust
use rspay::jdpay::{JdpayClient, JdpayConfig};
use rspay::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};

#[tokio::main]
async fn main() -> rspay::Result<()> {
  let config = JdpayConfig::new(
    "22294531",
    std::fs::read_to_string("des_key.txt").unwrap(),
    std::fs::read_to_string("merchant_private.pem").unwrap(),
    std::fs::read_to_string("jdpay_public.pem").unwrap(),
  )?
  .notify_url("https://example.com/jdpay/notify");
  let client = JdpayClient::new(config)?;

  let resp = client
    .create_payment(&CreatePaymentRequest::new(
      "ORDER_0001",
      Amount::from_cents(100),
      "Demo order",
      PaymentScene::Native,
    ))
    .await?;
  println!("{resp:?}");
  Ok(())
}
```

Requests are `<jdpay>` XML envelopes: the inner document is signed with raw RSA PKCS#1 v1.5
over its lowercase SHA-256 hex digest, 3DES-ECB encrypted with the merchant DES key and
base64-wrapped in `<encrypt>`. `PaymentScene::Page` / `H5` produce a signed and encrypted
`saveOrder` form (`PaymentPayload::FormPost`); `App` returns `orderId` / `merchant` / `appId` /
`signData` SDK parameters.

### Meituan Pay Native payment

```rust
use rspay::meituan::{MeituanClient, MeituanConfig};
use rspay::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};

#[tokio::main]
async fn main() -> rspay::Result<()> {
  let config = MeituanConfig::new("APP_ID", "APP_SECRET", "MERCHANT_ID")?
    .notify_url("https://example.com/meituan/notify");
  let client = MeituanClient::new(config)?;

  let resp = client
    .create_payment(&CreatePaymentRequest::new(
      "ORDER_0001",
      Amount::from_cents(100),
      "Demo order",
      PaymentScene::Native,
    ))
    .await?;
  println!("{resp:?}");
  Ok(())
}
```

Meituan Pay uses JSON APIs signed with SHA-256 (`sorted k=v&...&key=APP_SECRET`, lower-case
hex). `PaymentScene::Jsapi` returns the cashier URL and SDK parameters; notifications arrive
form-urlencoded (or JSON) and are verified with the same signature scheme.

### Unified channel

```rust
use std::sync::Arc;
use rspay::{Amount, CreatePaymentRequest, PaymentChannel, PaymentScene};

async fn pay(channel: Arc<dyn PaymentChannel>) -> rspay::Result<()> {
  let req = CreatePaymentRequest::new(
    "ORDER_0001",
    Amount::from_yuan_str("0.01")?,
    "Demo order",
    PaymentScene::Native,
  );
  let resp = channel.create_payment(&req).await?;
  println!("[{}] {:?}", channel.name(), resp.payload);
  Ok(())
}
```

### Unified settlement, transfer and bills

```rust
use rspay::{
  Amount, BillChannel, BillRequest, BillType, SettleRequest, SettleReceiver, SettlementChannel,
  TransferPayee, TransferRequest,
};

async fn payout(channel: &dyn SettlementChannel) -> rspay::Result<()> {
  let settled = channel
    .settle(&SettleRequest {
      trade_no: "4200000001".into(),
      out_settle_no: "SETTLE_001".into(),
      receivers: vec![SettleReceiver {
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
    .await?;
  println!("settle state = {:?}", settled.state);
  Ok(())
}

async fn bill(channel: &dyn BillChannel) -> rspay::Result<()> {
  let resp = channel
    .apply_bill(&BillRequest {
      bill_date: "2024-01-01".into(),
      bill_type: BillType::Trade,
      account_type: None,
      extra: None,
    })
    .await?;
  let raw = channel.download_bill(&resp.download_url).await?;
  let plain = rspay::decode_bill(&raw, resp.hash_type.as_deref(), resp.hash_value.as_deref())?;
  println!("bill bytes = {}", plain.len());
  Ok(())
}
```

### Notification HTTP service (desirable)

`rspay-notify` verifies incoming notifications, invokes your handler and replies with the
channel's expected acknowledgement (Alipay `success`, WeChat XML, CMB signed JSON, ...).

```rust
use std::sync::Arc;

use desirable::Router;
use rspay::notify::NotifyRouter;
use rspay::notify::desirable_handler::{notify_any_router, notify_handler, notify_router};
use rspay::{NotifyEvent, PaymentChannel};

async fn build(alipay: Arc<dyn PaymentChannel>, wechat: Arc<dyn PaymentChannel>) -> Router {
  let mut notify = NotifyRouter::new();
  notify.register("alipay", alipay, |event: NotifyEvent| async move {
    println!("alipay paid: {} {}", event.out_trade_no, event.state as u8);
    Ok(())
  });
  notify.register("wechat", wechat, |_event: NotifyEvent| async { Ok(()) });
  // Typed handler: receives the original NotifyRequest for channel-specific parsing,
  // e.g. WechatClient::parse_notify + decrypt_notify_pay.
  // notify.register_typed("wechat", wechat, |request, event| async move { ... });
  // Optional duplicate suppression and handler retries.
  let notify = Arc::new(
    notify
      .with_idempotency(Arc::new(rspay::notify::MemoryIdempotencyStore::new()))
      .with_retry(rspay::notify::RetryPolicy::new(3)),
  );

  let mut app = Router::new();
  // POST /notify/alipay, POST /notify/wechat
  app.merge(notify_router("/notify", notify.clone()));
  // Shared callback URL: POST /notify/any tries every registered channel.
  app.merge(notify_any_router("/notify/any", notify.clone()));
  // or a dedicated route
  app.post("/alipay/notify", notify_handler("alipay", notify));
  app
}
```

`router.handle(name, &request).await` never returns an error: verification failures and
handler errors are converted to the channel's failure acknowledgement so the provider retries.
Use `router.dispatch(name, &request).await` when you need the `Error` itself.

- `handle_any` tries each registered channel in turn (idempotency and retry aware); once a
  channel verifies the request its handler runs and a handler failure returns that channel's
  failure acknowledgement.
- `register_typed` handlers receive both the verified `NotifyEvent` and the original
  `NotifyRequest`, so they can call the channel's typed parser (`WechatClient::parse_notify` +
  `decrypt_notify_*`, `DouyinClient::parse_notify`, `AlipayClient::parse_notify`,
  `CmbpayClient::parse_notify_data`, ...).
- Idempotency skips duplicate deliveries and still returns the success acknowledgement;
  handler retries use exponential backoff with jitter for transient errors only.

## Error handling

All fallible operations return `rspay::Result<T>`. Business errors from a channel are
mapped to `Error::Channel(ChannelError)`:

```rust
match client.query_payment(&req).await {
  Ok(resp) => println!("state = {:?}", resp.state),
  Err(rspay::Error::Channel(err)) => {
    eprintln!("code={} message={} sub_code={:?}", err.code, err.message, err.sub_code);
  }
  Err(err) => eprintln!("unexpected: {err}"),
}
```

## Security notes

- Keys and APIv3 keys are never logged; `Debug` implementations redact secrets.
- `Amount` parses decimal yuan strings without floating point.
- RSA keys support PKCS#1 / PKCS#8 and bare base64 blobs (Alipay console format).
- `reqwest` is built with rustls (no OpenSSL / system dependency).

## Development

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

MSRV is Rust 1.88 (edition 2024), verified by the `msrv` CI job (`cargo check --workspace
--all-targets` on Rust 1.88.0). Each crate has its own README and can be packaged
independently; see [CHANGELOG.md](CHANGELOG.md) for the release history.

### Releasing

Crates must be published in dependency order (crates.io validates that every
dependency version already exists). From the repository root:

```bash
cargo publish -p rspay-core
cargo publish -p rspay-alipay
cargo publish -p rspay-wechat
cargo publish -p rspay-douyin
cargo publish -p rspay-qq
cargo publish -p rspay-apple
cargo publish -p rspay-paypal
cargo publish -p rspay-stripe
cargo publish -p rspay-lakala
cargo publish -p rspay-allinpay
cargo publish -p rspay-saobei
cargo publish -p rspay-cmbpay
cargo publish -p rspay-jdpay
cargo publish -p rspay-meituan
cargo publish -p rspay-notify
cargo publish -p rspay
```

New crates are rate-limited by crates.io, so wait a few seconds between publishes
when publishing a batch. Then push the `vX.Y.Z` tag and create the GitHub release
with the matching CHANGELOG section.

## License

Apache-2.0 © rspay contributors
