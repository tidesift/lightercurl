# Changelog

All notable changes to this crate are documented here. The project follows semantic versioning;
before 1.0, a minor bump (0.x to 0.y) signals a breaking change.

New entries go under `## Unreleased`. A release renames that section to `## X.Y.Z (YYYY-MM-DD)` and
opens a new, empty `## Unreleased` above it. `ci/changelog.sh` checks this structure on every pull
request.

## Unreleased

### Added

- Add the remaining 347 documented Lighter numeric error code constants (`20001..=71006`, bringing the total to all 372 documented error codes) on `lightercurl_types::enums::ErrorCode`, sorted by code and documented with their official messages.
- Add wire models in `lightercurl-types` (`rest::{fee_credits, info, notifications, points, referral}`) and HTTP operations in `lightercurl-proto` (`http::{fee_credits, info, notifications, points, referral}`) for `GET /api/v1/leaseOptions` (`LeaseOptionEntry`, `RespGetLeaseOptions`, `GetLeaseOptions`), `GET /api/v1/leases` (`LeaseStatus`, `LeaseEntry`, `RespGetLeases`, `GetLeases`), `POST /api/v1/litLease` (`LitLease`), `GET /api/v1/exchangeMetrics` (`ExchangeMetricPeriod`, `ExchangeMetricKind`, `ExchangeMetricFilter`, `ExchangeMetric`, `RespGetExchangeMetrics`, `GetExchangeMetrics`), `GET /api/v1/executeStats` (`ExecuteStatsPeriod`, `SlippageResult`, `ExecuteStat`, `RespGetExecuteStats`, `GetExecuteStats`), `GET /api/v1/partnerStats` (`DailyPartnerStat`, `PartnerStats`, `GetPartnerStats`), `GET /api/v2/partnerStats` (`PartnerStatsPeriod`, `PartnerAccountStats`, `PartnerStatsV2`, `GetPartnerStatsV2`), `GET /api/v1/priceOracleInfo` (`PriceOraclePrice`, `PriceOracleMarket`, `RespPriceOracleInfo`, `GetPriceOracleInfo`), `GET /api/v1/syntheticSpotInfo` (`RespSyntheticSpotInfo`, `GetSyntheticSpotInfo`), `GET /api/v1/tokenlist` (`TokenLogoExtension`, `TokenMarketKind`, `TokenAssetType`, `Token`, `TokenList`, `GetTokenList`), `POST /api/v1/notification/ack` (`AckNotification`), `GET /api/v1/notification/history` (`NotificationKind`, `Notification`, `RespGetNotificationHistory`, `GetNotificationHistory`), `GET /api/v1/leaderboard` (`PointsLeaderboardType`, `LeaderboardEntry`, `Leaderboard`, `GetLeaderboard`), `GET /api/v1/livePoints/total` (`LivePointsTotal`, `GetLivePointsTotal`), `POST /api/v1/referral/create` (`ReferralCode`, `CreateReferralCode`), `GET /api/v1/referral/get` (`GetReferralCode`), `POST /api/v1/referral/kickback/update` (`RespUpdateKickback`, `UpdateReferralKickback`), `GET /api/v1/referral/points` (`ReferralPointEntry`, `ReferralPoints`, `GetReferralPoints`), `GET /api/v1/referral/stats` (`TradeStats`, `ReferralStat`, `ReferralStats`, `GetReferralStats`), `POST /api/v1/referral/update` (`RespUpdateReferralCode`, `UpdateReferralCode`), `POST /api/v1/referral/use` (`UseReferralCode`), and `GET /api/v1/referral/userReferrals` (`Referral`, `ReferralTotals`, `UserReferrals`, `GetUserReferrals`), redacting authentication tokens and signatures in `Debug`.
- Add wire models in `lightercurl-types` and HTTP operations in `lightercurl-proto` for `GET /api/v1/accountMetadata` (`AccountMetadata`, `AccountMetadatas`, `GetAccountMetadata`), `POST /api/v1/buyVolumeQuota` (`VolumeQuotaPurchaseStatus`, `RespBuyVolumeQuota`, `VolumeQuotaPayment`, `BuyVolumeQuota`), `POST /api/v1/changeAccountTier` (`RespChangeAccountTier`, `ChangeAccountTier`), `GET /api/v1/l1Metadata` (`ReferralProgramKickback`, `L1Metadata`, `GetL1Metadata`), `GET /api/v1/pnlLeaderboard` (`LeaderboardTimeWindow`, `PnlLeaderboardSortBy`, `PnlLeaderboardEntry`, `PnlLeaderboard`, `GetPnlLeaderboard`), `GET /api/v1/getMakerOnlyApiKeys` (`RespGetMakerOnlyApiKeys`, `GetMakerOnlyApiKeys`), `POST /api/v1/setMakerOnlyApiKeys` (`RespSetMakerOnlyApiKeys`, `SetMakerOnlyApiKeys`), `POST /api/v1/setApiKeyRestrictions` (`SetApiKeyRestrictions`), `POST /api/v1/createIntentAddress` (`CreateIntentAddressResp`, `CreateIntentAddress`), `GET /api/v1/deposit/latest` (`BridgeDepositStatus`, `BridgeDepositStep`, `Deposit`, `GetLatestDeposit`), `GET /api/v1/marketPriceCharts` (`MarketPriceChart`, `MarketPriceCharts`, `GetMarketPriceCharts`), `GET /api/v1/accountOrderFills` (`OrderFillType`, `OrderFill`, `OrderFills`, `GetAccountOrderFills`), `GET /api/v1/aggregatedTrades` (`TradeRole`, `MarketFilterKind`, `AggregatedTrade`, `AggregatedTrades`, `GetAggregatedTrades`), `GET /api/v1/export` (`ExportRecordType`, `ExportSideFilter`, `TradeRoleFilter`, `ExportTradeTypeFilter`, `ExportData`, `GetExport`), `GET /api/v1/export/historicalTrades` (`HistoricalTradesExportData`, `GetHistoricalTradesExport`), and `POST /api/v1/setAccountMetadata` (`SetAccountMetadata`), redacting authentication tokens and signatures in `Debug`.
- Add `Authenticated<Op>` and `HttpOperation::authenticated(self, auth_token)` in `lightercurl-proto` to attach an `Authorization` token to any public read operation (`EncodeError::MissingAuth` when empty, token redacted in `Debug`).
- Add wire models in `lightercurl-types` and HTTP operations in `lightercurl-proto` for `GET /api/v1/accountTxs` (`AccountTxs`, `GetAccountTxs`), `GET /api/v1/currentHeight` (`CurrentHeight`, `GetCurrentHeight`), `GET /api/v1/tokens` (`ApiToken`, `RespGetApiTokens`, `GetApiTokens`), `POST /api/v1/tokens/create` (`RespPostApiToken`, `CreateApiToken`, weight `10,000` on Lighter and `23,000` on Lighter on Robinhood Chain), `POST /api/v1/tokens/revoke` (`RespRevokeApiToken`, `RevokeApiToken`), `POST /api/v1/fastwithdraw` (`RespFastWithdraw` with optional `predicted_execution_time_ms`, `FastWithdraw`), and the test-network-only `GET /api/v1/faucet` (`GetFaucet`), redacting `api_token` in `Debug` implementations of `ApiToken` and `RespPostApiToken`.
- Add `min_weight` (default `0`, `#[serde(default)]`, `with_min_weight`) to `RateLimitConfig` so `RateLimitBudget::try_acquire` charges `max(weight, min_weight)` for non-zero weights while keeping weight `0` free.
- Add `RateLimitConfig` and `RateLimitBudget` constructors and weight-limit constants for Lighter Builder (`240,000`), Lighter on Robinhood Chain Builder (`150,000`), and Lighter on Robinhood Chain Plus (`120,000`) accounts.
- Add provided method `HttpOperation::weight_on(&self, venue: Venue) -> u32` (defaulting to `self.weight()`) and override it for operations whose published weights differ on Lighter on Robinhood Chain (`GetAccount`, `GetTrades`, `GetExplorerBlock`, `GetExplorerAccountLogs`).
- Add the remaining 17 signed L2 transaction JSON body models to `lightercurl_types::rest::tx` (`ChangePubKeyTxInfo`, `CreateSubAccountTxInfo`, `CreatePublicPoolTxInfo`, `UpdatePublicPoolTxInfo`, `TransferTxInfo`, `WithdrawTxInfo`, `MintSharesTxInfo`, `BurnSharesTxInfo`, `StakeAssetsTxInfo`, `UnstakeAssetsTxInfo`, `UpdateAccountConfigTxInfo`, `UpdateAccountAssetConfigTxInfo`, `ApproveIntegratorTxInfo`, `BinaryOptionsOperatorCreateMarketTxInfo`, `BinaryOptionsOperatorSettleMarketTxInfo`, `BinaryOptionsOperatorUpdateMarketTxInfo`, `ChangeEcdsaPubKeyTxInfo`), encoding fixed byte arrays (`[u8; 32]`, `[u8; 33]`, `[u8; 40]`) as JSON integer arrays and accepting `null`, `""`, or omitted `L2TxAttributes`, `Sig`, and `L1Sig`.
- Add L2 transaction validation limit constants, helpers, and error types in `lightercurl_types::ids` and `lightercurl_types::error` for asset IDs (`1..=62`, `AssetId::try_new`, `AssetId::is_nil`), transfer amounts (`1..=(2^60 - 1)`, `validate_transfer_amount`), withdrawal amounts (`0..=(2^60 - 1)`, `validate_withdrawal_amount`), and transaction timestamps (`0..=(2^48 - 1)`, `validate_timestamp`).

### Changed

- **Breaking:** Update `RateLimitConfig::standard_default()` to `24,000` weight per `60,000` ms with `min_weight = 400` (matching Lighter's 60 requests/min or `24,000 / weight` Standard rule) and remove `DEFAULT_STANDARD_WEIGHT_LIMIT`.
- **Breaking:** Update every `HttpOperation::WEIGHT` to match Lighter's published REST and Explorer weights (with `GetStatus` (`/`) and `GetContractAddress` (`/info`) using the default REST weight of `300`), set `SendTx` and `SendTxBatch` to weight `6` (a batch counts as one request), and remove `SendTxBatch::tx_count` and `SendTxBatch::with_tx_count`.

### Fixed

- Accept JSON `null` (as well as `{}` and an omitted key) as empty for `L2TxAttributes` and `Sig` on signed L2 transaction bodies (`CreateOrderTxInfo`, `CancelOrderTxInfo`, `CancelAllOrdersTxInfo`, `ModifyOrderTxInfo`, `CreateGroupedOrdersTxInfo`, `UpdateLeverageTxInfo`, `UpdateMarginTxInfo`) under both `serde` and `strict-serde`, without changing serialized output or `EnrichedTx::info`.

## 0.0.3 (2026-12-19)

### Added

- Implement Layer 2 HTTP and WebSocket clients in `lightercurl` built on `tidecurl-transport` (`0.0.1`), exposing generic `SyncHttpClient` / `AsyncHttpClient` (`UreqHttpClient` under `ureq`, `ReqwestHttpClient` under `reqwest`) and `SyncWsClient` / `AsyncWsClient` (`TungsteniteWsClient` under `tungstenite`, `TokioTungsteniteWsClient` under `tokio-tungstenite`) while preserving pure `no_std` and independent `alloc` / `std` tiers.
- Implement Layer 1A transport-blind Sans-I/O protocol core in `lightercurl-proto` (`no_std` core + independent `alloc` and `std` tiers, `#![forbid(unsafe_code)]`, `#![deny(missing_docs)]`) covering deployment `network`/`Environment` & validated `Endpoints`, typed `HttpOperation` encoders/decoders across system, market, account, transaction, and Explorer APIs, deterministic `RateLimitBudget`, per-API-key `OptimisticNonceState` / `KeyNoncePool`, zero-crypto `AuthToken` / `TxSigner` boundaries, WebSocket `WsSession` state machine, and `L2BookState` incremental order-book applier.

### Changed

- Adopt `tidecurl-utils` (`0.0.1`) across `lightercurl-proto` for strict RFC 3986 `ValidatedEndpoint` / `EndpointUrlError` URL validation, `HttpMethod`, `EncodedBody`, `HttpStatusError`, `JsonError`, `JsonCodec` / `SerdeJson`, RFC 3986 query/form/path encoding, and `utf8_from_string`.

### Fixed

- Encode `WsSendTxData::tx_info` as a nested JSON object on WebSocket `"type": "jsonapi/sendtx"` frames (while keeping REST `POST /api/v1/sendTx` form-string encoding) and decode `"type": "jsonapi/sendtx"` / `"type": "jsonapi/sendtxbatch"` sequencer acceptance replies (`WsSendTxResponse` / `WsSendTxBatchResponse` and `WsEvent::SendTxResponse` / `WsEvent::SendTxBatchResponse`) (#6).
- Accept WebSocket `"type": "unsubscribed"` server acknowledgements (`WsUnsubscribed` / `WsMessage::Unsubscribed`) in both `serde` and `strict-serde` builds without emitting duplicate `WsEvent::Unsubscribed` events or clearing subsequent resubscriptions (#7).
- Accept optional `bo_maker_fee_rate` on `AccountLimits` (`GET /api/v1/accountLimits`) under `strict-serde` (#8).
- Default omitted `expired_at` to `0` on `Announcement` (`GET /api/v1/announcement`) for non-expiring announcements.

## 0.0.2 (2026-12-16)

### Added

- Initialize the three-crate `lightercurl` workspace (`lightercurl-types`, `lightercurl-proto`, `lightercurl`) with Edition 2024, MSRV 1.95, `no_std` / `alloc` / `std` feature tiers, `#![forbid(unsafe_code)]`, and CI workflows.
- Add Layer 0 Lighter wire data models in `lightercurl-types` (`Decimal`, strongly-typed `ids`, wire `enums` and `ErrorCode` constants, `error`, REST/Explorer `rest::{system, market, account, tx, explorer}`, and WebSocket `ws::{Subscription, WsRequest, WsMessage}`) with `serde` / `strict-serde` support and 54 live mainnet JSON fixtures.

### Changed

- Adopt `vitrina` (`0.1`) across `lightercurl-types` (preserving pure `no_std` + independent `alloc` and `std` tiers) to derive constructors, getters, builders, `as_str`/`Display`, and enum helpers (`is_*`, `unwrap_*`, `try_unwrap_*`), dropping `is_variant`, `unwrap`, and `try_unwrap` from the workspace `derive_more` features.
- `try_unwrap_*` enum helpers now return `Result<T, Self>` (`vitrina` convention) instead of `derive_more::TryUnwrapError<Self>`.
- Digit-bearing enum variant helpers now use `heck` snake_case naming (for example `is_l1_deposit`, `is_l2_create_order`, and `is_revoke_pub_key_without_l1_signature` instead of `is_l_1_deposit`, `is_l_2_create_order`, and `is_revoke_pub_key_without_l_1_signature`).
- Refresh workspace and crate README headers with single-row `flat-square` badges in the Obsidian Indigo palette.
- Migrate compact wire string fields and `Decimal` conversions to `packvec::Utf8Bytes` (`packvec` `0.1.1` with native `vitrina` support), re-exporting `Utf8Bytes` from `lightercurl-types` and `lightercurl` and enabling `TryFrom<Utf8Bytes> for Decimal` in pure `no_std`.
