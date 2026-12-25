//! Protocol enumerations and numeric error codes for Lighter's REST, transaction, and WebSocket APIs.

use core::{fmt, str::FromStr};

use derive_more::{Display, From, Into};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::error::ParseEnumError;

#[cfg(feature = "serde")]
macro_rules! impl_int_enum_serde {
  ($ty:ty, $prim:ty, $expecting:literal) => {
    impl ::serde::Serialize for $ty {
      #[inline]
      fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
      where
        S: ::serde::Serializer,
      {
        <$prim as ::serde::Serialize>::serialize(&self.as_code(), serializer)
      }
    }

    impl<'de> ::serde::Deserialize<'de> for $ty {
      fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
      where
        D: ::serde::Deserializer<'de>,
      {
        struct IntVisitor;

        impl ::serde::de::Visitor<'_> for IntVisitor {
          type Value = $ty;

          fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            formatter.write_str($expecting)
          }

          fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
          where
            E: ::serde::de::Error,
          {
            let code = <$prim>::try_from(value)
              .map_err(|_| E::custom(format_args!("out-of-range integer {value}")))?;
            <$ty>::try_from(code).map_err(|_| E::custom(format_args!("unknown code {code}")))
          }

          fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
          where
            E: ::serde::de::Error,
          {
            let code = <$prim>::try_from(value)
              .map_err(|_| E::custom(format_args!("out-of-range integer {value}")))?;
            <$ty>::try_from(code).map_err(|_| E::custom(format_args!("unknown code {code}")))
          }
        }

        deserializer.deserialize_i64(IntVisitor)
      }
    }
  };
}

/// Lighter API numeric status / error code (`code` field in REST and WebSocket responses).
///
/// Code `200` indicates acceptance/success; `0` appears on legacy nested account records; codes
/// `20001..=71006` identify business and restriction errors. Match on numeric constants rather than
/// message strings because wording can vary across deployments.
#[derive(
  Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Display, From, Into, View,
)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ErrorCode(
  /// The raw numeric code.
  #[view(rename = code, get(rename = get))]
  i32,
);

impl ErrorCode {
  /// Nested item default code (`0`).
  pub const ZERO: Self = Self(0);
  /// Standard success / acceptance code (`200`).
  pub const OK: Self = Self(200);
  /// Invalid request parameter (`20001`).
  pub const INVALID_PARAM: Self = Self(20001);
  /// Order book does not exist or is delisted (`20008`).
  pub const INACTIVE_ORDER_BOOK: Self = Self(20008);
  /// Invalid pagination cursor (`20009`).
  pub const INVALID_CURSOR: Self = Self(20009);
  /// Invalid transaction expiration timestamp (`20011`).
  pub const INVALID_EXPIRE_TIME: Self = Self(20011);
  /// Input exceeds maximum length (`20012`).
  pub const TOO_LONG_INPUT: Self = Self(20012);
  /// Invalid or expired auth token (`20013`).
  pub const INVALID_AUTH: Self = Self(20013);
  /// Account not found (`21100`).
  pub const ACCOUNT_NOT_FOUND: Self = Self(21100);
  /// Account nonce not found (`21101`).
  pub const ACCOUNT_NONCE_NOT_FOUND: Self = Self(21101);
  /// Invalid account index (`21102`).
  pub const INVALID_ACCOUNT_INDEX: Self = Self(21102);
  /// "invalid account l1 address" (`21103`).
  pub const INVALID_ACCOUNT_L1_ADDRESS: Self = Self(21103);
  /// Invalid nonce (`21104`).
  pub const INVALID_NONCE: Self = Self(21104);
  /// Batch transaction nonces are not strictly increasing (`21105`).
  pub const NON_INCREASING_NONCE: Self = Self(21105);
  /// "invalid ToAccount" (`21106`).
  pub const ACCOUNT_INVALID_TO_ACCOUNT: Self = Self(21106);
  /// "invalid account" (`21107`).
  pub const INVALID_ACCOUNT: Self = Self(21107);
  /// "invalid PublicKey,please run changePubKey" (`21108`).
  pub const INVALID_PUBLIC_KEY: Self = Self(21108);
  /// API key not found (`21109`).
  pub const API_KEY_NOT_FOUND: Self = Self(21109);
  /// Invalid API key index (`21110`).
  pub const INVALID_API_KEY_INDEX: Self = Self(21110);
  /// "account is in pre-liquidation and the transaction doesn't increase the account health" (`21111`).
  pub const PRE_LIQUIDATION: Self = Self(21111);
  /// "account is in liquidation" (`21112`).
  pub const ACCOUNT_IS_IN_LIQUIDATION: Self = Self(21112);
  /// "invalid initial margin fraction" (`21113`).
  pub const INVALID_INITIAL_MARGIN_FRACTION: Self = Self(21113);
  /// "account value is over maintenance margin, can't activate liquidation" (`21114`).
  pub const FAULTY_LIQUIDATION: Self = Self(21114);
  /// "withdrawal amount is too small" (`21116`).
  pub const WITHDRAWAL_AMOUNT_TOO_LOW: Self = Self(21116);
  /// "withdrawal amount is too high" (`21117`).
  pub const WITHDRAWAL_AMOUNT_TOO_HIGH: Self = Self(21117);
  /// "transfer amount is too small" (`21118`).
  pub const TRANSFER_AMOUNT_TOO_LOW: Self = Self(21118);
  /// "transfer amount is too high" (`21119`).
  pub const TRANSFER_AMOUNT_TOO_HIGH: Self = Self(21119);
  /// Invalid transaction signature (`21120`).
  pub const INVALID_SIGNATURE: Self = Self(21120);
  /// "all transactions in the batch must have use same account and apikey" (`21121`).
  pub const BATCH_TX_MULTIPLE_OWNER: Self = Self(21121);
  /// "dead man's switch should be triggered" (`21122`).
  pub const DEAD_MANS_SWITCH_SHOULD_BE_TRIGGERED: Self = Self(21122);
  /// "invalid account type" (`21123`).
  pub const INVALID_ACCOUNT_TYPE: Self = Self(21123);
  /// "invalid route type" (`21124`).
  pub const INVALID_ROUTE_TYPE: Self = Self(21124);
  /// "witness not found" (`21125`).
  pub const WITNESS_NOT_FOUND: Self = Self(21125);
  /// "Account with zero collateral can't change PublicKey" (`21126`).
  pub const ACCOUNT_HAS_ZERO_COLLATERAL: Self = Self(21126);
  /// "withdrawal from public pool is not allowed" (`21127`).
  pub const WITHDRAWAL_FROM_PUBLIC_POOL: Self = Self(21127);
  /// "invalid master account index" (`21128`).
  pub const INVALID_MASTER_ACCOUNT_INDEX: Self = Self(21128);
  /// "too many sub accounts" (`21129`).
  pub const TOO_MANY_SUB_ACCOUNTS: Self = Self(21129);
  /// "too many public pools" (`21130`).
  pub const TOO_MANY_PUBLIC_POOLS: Self = Self(21130);
  /// "invalid l1 address" (`21131`).
  pub const INVALID_L1_ADDRESS: Self = Self(21131);
  /// "margin mode change on a market with position or open order is not allowed" (`21132`).
  pub const MARGIN_MODE_CHANGE_ON_ACTIVE_POSITION: Self = Self(21132);
  /// "leverage change rejected: account risk or collateral requirements are not met" (`21133`).
  pub const INVALID_RISK_CHANGE: Self = Self(21133);
  /// "invalid transfer fee: use the fee from the transfer fee endpoint" (`21134`).
  pub const INVALID_FEE: Self = Self(21134);
  /// "asset already exist for given index" (`21135`).
  pub const ASSET_ALREADY_EXIST: Self = Self(21135);
  /// "invalid PublicKey, update the sdk to the latest version" (`21136`).
  pub const PUBLIC_KEY_UPDATE_SDK: Self = Self(21136);
  /// "Withdrawals are restricted for this asset" (`21137`).
  pub const RESTRICTED_WITHDRAWAL: Self = Self(21137);
  /// "maximum pending unlocks per account exceeded" (`21138`).
  pub const MAX_PENDING_UNLOCKS_EXCEEDED: Self = Self(21138);
  /// "no pending unlocks for the account" (`21139`).
  pub const NO_PENDING_UNLOCKS: Self = Self(21139);
  /// "pending unlock is still in waiting period" (`21140`).
  pub const PENDING_UNLOCK_STILL_WAITING: Self = Self(21140);
  /// "only LIT asset can be used for pending unlock" (`21141`).
  pub const PENDING_UNLOCK_INVALID_ASSET: Self = Self(21141);
  /// "new account trading mode is same as current account trading mode" (`21142`).
  pub const ACCOUNT_TRADING_MODE_ALREADY_IN_USE: Self = Self(21142);
  /// "account has open orders in corresponding spot markets, cannot change margin mode" (`21143`).
  pub const ACCOUNT_HAS_LOCKED_BALANCE: Self = Self(21143);
  /// "account reached maximum approved integrators" (`21145`).
  pub const ACCOUNT_REACHED_MAX_APPROVED_INTEGRATORS: Self = Self(21145);
  /// "system account cannot be an integrator except a subaccount of the treasury account" (`21146`).
  pub const SYSTEM_ACCOUNT_CANNOT_BE_INTEGRATOR: Self = Self(21146);
  /// "invalid approval expiry, it should be in the future and within maximum allowed expiry" (`21147`).
  pub const INVALID_APPROVAL_EXPIRY: Self = Self(21147);
  /// "integrator not approved by this account or approval expired; send ApproveIntegrator first" (`21149`).
  pub const INTEGRATOR_IS_NOT_APPROVED: Self = Self(21149);
  /// "integrator fee exceeds the maximum this account approved for this integrator" (`21150`).
  pub const GIVEN_INTEGRATOR_FEE_EXCEEDS_APPROVED_LIMIT: Self = Self(21150);
  /// "invalid integrator account type" (`21151`).
  pub const INVALID_INTEGRATOR_ACCOUNT_TYPE: Self = Self(21151);
  /// "approved integrator fee exceeds the platform maximum" (`21152`).
  pub const INTEGRATOR_FEE_EXCEEDS_SYSTEM_LIMIT: Self = Self(21152);
  /// "integrator account index is required for non-zero fees" (`21153`).
  pub const INTEGRATOR_ACCOUNT_INDEX_REQUIRED_FOR_NON_ZERO_FEES: Self = Self(21153);
  /// "IntegratorAccountIndex is in invalid range" (`21154`).
  pub const INTEGRATOR_ACCOUNT_INDEX_INVALID_RANGE: Self = Self(21154);
  /// "Integrator fees are in invalid range" (`21155`).
  pub const INTEGRATOR_FEE_INVALID_RANGE: Self = Self(21155);
  /// "new account asset margin mode is same as current account asset margin mode" (`21156`).
  pub const ACCOUNT_ASSET_MARGIN_MODE_ALREADY_IN_USE: Self = Self(21156);
  /// "margin mode change is not allowed for simple accounts" (`21157`).
  pub const MARGIN_MODE_DISABLED_FOR_SIMPLE_ACCOUNT: Self = Self(21157);
  /// "cannot exit unified mode with margin assets, please disable margin for all assets first" (`21158`).
  pub const CANNOT_EXIT_UNIFIED_MODE_WITH_MARGIN_ASSETS: Self = Self(21158);
  /// "self-trade specifications are not allowed when there are non-zero fees" (`21159`).
  pub const SELF_TRADE_SPECIFICATION_NOT_ALLOWED_WITH_NON_ZERO_FEES: Self = Self(21159);
  /// "Reduce mode is not allowed with master account index equality mode" (`21160`).
  pub const REDUCE_MODE_NOT_ALLOWED_WITH_MASTER_ACCOUNT_INDEX_EQUALITY_MODE: Self = Self(21160);
  /// "self-trade behavior mode is in invalid range" (`21161`).
  pub const SELF_TRADE_BEHAVIOR_MODE_INVALID_RANGE: Self = Self(21161);
  /// "self-trade equality mode is in invalid range" (`21162`).
  pub const SELF_TRADE_EQUALITY_MODE_INVALID_RANGE: Self = Self(21162);
  /// "margin mode is not compatible with this market's required margin mode" (`21163`).
  pub const MARGIN_MODE_NOT_ALLOWED_ON_MARKET: Self = Self(21163);
  /// "invalid public pool index" (`21200`).
  pub const INVALID_PUBLIC_POOL_INDEX: Self = Self(21200);
  /// "invalid operator fee" (`21201`).
  pub const INVALID_OPERATOR_FEE: Self = Self(21201);
  /// "invalid public pool status" (`21202`).
  pub const INVALID_PUBLIC_POOL_STATUS: Self = Self(21202);
  /// "public pool is frozen, only burning is allowed" (`21203`).
  pub const PUBLIC_POOL_IS_FROZEN: Self = Self(21203);
  /// "invalid pool initial usdc amount" (`21204`).
  pub const POOL_INITIAL_TOTAL_SHARES_INVALID: Self = Self(21204);
  /// "invalid min operator share rate" (`21205`).
  pub const INVALID_MIN_OPERATOR_SHARE_RATE: Self = Self(21205);
  /// "too many invested public pools" (`21206`).
  pub const TOO_MANY_INVESTED_PUBLIC_POOLS: Self = Self(21206);
  /// "insufficient available shares" (`21207`).
  pub const INSUFFICIENT_AVAILABLE_SHARES: Self = Self(21207);
  /// "owner drops below minimum ownership" (`21208`).
  pub const OWNER_DROPS_BELOW_MINIMUM_OWNERSHIP: Self = Self(21208);
  /// "invalid mint share amount" (`21209`).
  pub const INVALID_MINT_SHARE_AMOUNT: Self = Self(21209);
  /// "invalid burn share amount" (`21210`).
  pub const INVALID_BURN_SHARE_AMOUNT: Self = Self(21210);
  /// "burnt share usdc amount is too high" (`21211`).
  pub const SHARE_USDC_AMOUNT_TOO_HIGH: Self = Self(21211);
  /// "entry usdc amount is too high" (`21212`).
  pub const ENTRY_USDC_AMOUNT_TOO_HIGH: Self = Self(21212);
  /// "invalid update public pool status" (`21213`).
  pub const INVALID_UPDATE_PUBLIC_POOL_STATUS: Self = Self(21213);
  /// "invalid pool position to transfer" (`21214`).
  pub const INVALID_POOL_POSITION_TO_TRANSFER: Self = Self(21214);
  /// "only master account can update public pool" (`21215`).
  pub const INVALID_MASTER_ACCOUNT: Self = Self(21215);
  /// "public pool is in liquidation" (`21216`).
  pub const POOL_IN_LIQUIDATION: Self = Self(21216);
  /// "public pool reached maximum invested pools" (`21217`).
  pub const POOL_REACHED_MAXIMUM_INVESTED_POOLS: Self = Self(21217);
  /// "pool creation is disabled" (`21218`).
  pub const POOL_CREATION_DISABLED: Self = Self(21218);
  /// "max llp percentage exceeded" (`21219`).
  pub const MAX_LLP_PERCENTAGE_EXCEEDED: Self = Self(21219);
  /// "public pool has open positions" (`21220`).
  pub const PUBLIC_POOL_HAS_OPEN_POSITIONS: Self = Self(21220);
  /// "public pool has active orders" (`21221`).
  pub const PUBLIC_POOL_HAS_ACTIVE_ORDERS: Self = Self(21221);
  /// "public pool has no shares" (`21222`).
  pub const POOL_HAS_NO_SHARES: Self = Self(21222);
  /// "max llp amount exceeded" (`21223`).
  pub const MAX_LLP_AMOUNT_EXCEEDED: Self = Self(21223);
  /// "staking pool is frozen, only burning is allowed" (`21224`).
  pub const STAKING_POOL_IS_FROZEN: Self = Self(21224);
  /// "invalid staking pool index" (`21225`).
  pub const INVALID_STAKING_POOL_INDEX: Self = Self(21225);
  /// "entry staked amount is too high" (`21226`).
  pub const ENTRY_STAKED_AMOUNT_TOO_HIGH: Self = Self(21226);
  /// "burnt share lit amount is too high" (`21227`).
  pub const SHARE_LIT_AMOUNT_TOO_HIGH: Self = Self(21227);
  /// "insufficient available staking shares" (`21228`).
  pub const INSUFFICIENT_AVAILABLE_STAKING_SHARES: Self = Self(21228);
  /// "invalid unstake amount" (`21229`).
  pub const INVALID_UNSTAKE_AMOUNT: Self = Self(21229);
  /// "staking pool is already initialized" (`21230`).
  pub const STAKING_POOL_ALREADY_INITIALIZED: Self = Self(21230);
  /// "mint share amount exceeds staked LIT value" (`21231`).
  pub const MINT_SHARE_AMOUNT_EXCEEDS_STAKED_LIT: Self = Self(21231);
  /// "invalid stake asset amount" (`21232`).
  pub const INVALID_STAKE_ASSET_AMOUNT: Self = Self(21232);
  /// "invalid unstake asset amount" (`21233`).
  pub const INVALID_UNSTAKE_ASSET_AMOUNT: Self = Self(21233);
  /// "liquidity pool cooldown period has not passed yet" (`21234`).
  pub const LIQUIDITY_POOL_COOLDOWN_PERIOD_NOT_PASSED: Self = Self(21234);
  /// "staking pool does not exist" (`21236`).
  pub const STAKING_POOL_DOES_NOT_EXIST: Self = Self(21236);
  /// "invalid asset amount" (`21300`).
  pub const INVALID_ASSET_AMOUNT: Self = Self(21300);
  /// "not enough collateral" (`21301`).
  pub const NOT_ENOUGH_COLLATERAL: Self = Self(21301);
  /// "invalid receiver asset amount" (`21302`).
  pub const INVALID_RECEIVER_ASSET_AMOUNT: Self = Self(21302);
  /// "invalid fee account asset amount" (`21303`).
  pub const INVALID_FEE_ACCOUNT_ASSET_AMOUNT: Self = Self(21303);
  /// "not enough asset balance" (`21304`).
  pub const NOT_ENOUGH_ASSET_BALANCE: Self = Self(21304);
  /// "not enough asset balance for fee" (`21305`).
  pub const NOT_ENOUGH_ASSET_BALANCE_FOR_FEE: Self = Self(21305);
  /// "asset balance exceeds limit" (`21307`).
  pub const ASSET_BALANCE_EXCEEDS_LIMIT: Self = Self(21307);
  /// "asset margin balance exceeds limit" (`21308`).
  pub const ASSET_MARGIN_BALANCE_EXCEEDS_LIMIT: Self = Self(21308);
  /// "collateral exceeds limit" (`21309`).
  pub const COLLATERAL_EXCEEDS_LIMIT: Self = Self(21309);
  /// "block not found" (`21400`).
  pub const BLOCK_NOT_FOUND: Self = Self(21400);
  /// "invalid block height" (`21401`).
  pub const INVALID_BLOCK_HEIGHT: Self = Self(21401);
  /// Transaction not found (`21500`).
  pub const TX_NOT_FOUND: Self = Self(21500);
  /// Invalid `tx_info` payload (`21501`).
  pub const INVALID_TX_INFO: Self = Self(21501);
  /// "marshal tx failed" (`21502`).
  pub const MARSHAL_TX_FAILED: Self = Self(21502);
  /// "marshal event failed" (`21503`).
  pub const MARSHAL_EVENTS_FAILED: Self = Self(21503);
  /// "fail to l1 signature" (`21504`).
  pub const FAIL_TO_L1_SIGNATURE: Self = Self(21504);
  /// "unsupported tx type" (`21505`).
  pub const UNSUPPORTED_TX_TYPE: Self = Self(21505);
  /// Too many pending transactions (`21506`).
  pub const TOO_MANY_TXS: Self = Self(21506);
  /// "account is below maintenance margin, can't execute transaction" (`21507`).
  pub const ACCOUNT_BELOW_MAINTENANCE_MARGIN: Self = Self(21507);
  /// "account is below initial margin, can't execute transaction" (`21508`).
  pub const ACCOUNT_BELOW_INITIAL_MARGIN: Self = Self(21508);
  /// "invalid tx type for account" (`21511`).
  pub const INVALID_TX_TYPE_FOR_ACCOUNT: Self = Self(21511);
  /// "invalid l1 request id" (`21512`).
  pub const INVALID_L1_REQUEST_ID: Self = Self(21512);
  /// "TxInfos and TxTypes should have the same length" (`21513`).
  pub const TX_INFO_TX_TYPE_LENGTH_MISMATCH: Self = Self(21513);
  /// Maximum 50 transactions allowed per batch (`21514`).
  pub const MAX_BATCH_TX: Self = Self(21514);
  /// "transaction is not allowed" (`21515`).
  pub const CANNOT_CREATE_TX_ON_ASSET: Self = Self(21515);
  /// "outgoing transfers from treasury account are not allowed" (`21516`).
  pub const TREASURY_OUTGOING_TRANSFER_NOT_ALLOWED: Self = Self(21516);
  /// "invalid transaction attributes" (`21518`).
  pub const INVALID_ATTRIBUTES: Self = Self(21518);
  /// "outgoing transfers from a treasury sub account are not allowed" (`21519`).
  pub const TREASURY_SUB_ACCOUNT_OUTGOING_TRANSFER_NOT_ALLOWED: Self = Self(21519);
  /// "integrator fees cannot be charged to Standard accounts; upgrade or set integrator fees to zero" (`21520`).
  pub const INTEGRATOR_CANNOT_CHARGE_FREE_TIER: Self = Self(21520);
  /// "only spot trading is available on this instance" (`21521`).
  pub const ONLY_SPOT_TRADING_ALLOWED: Self = Self(21521);
  /// "given order is not an active limit order" (`21600`).
  pub const INACTIVE_CANCEL: Self = Self(21600);
  /// "order book is full" (`21601`).
  pub const ORDER_BOOK_FULL: Self = Self(21601);
  /// "invalid market index" (`21602`).
  pub const INVALID_MARKET_INDEX: Self = Self(21602);
  /// "invalid min amounts for market" (`21603`).
  pub const INVALID_MIN_AMOUNTS_FOR_MARKET: Self = Self(21603);
  /// "invalid market status" (`21605`).
  pub const INVALID_MARKET_STATUS: Self = Self(21605);
  /// "market already exist for given index" (`21606`).
  pub const MARKET_ALREADY_EXIST: Self = Self(21606);
  /// "invalid market fees" (`21607`).
  pub const INVALID_MARKET_FEES: Self = Self(21607);
  /// "invalid quote multiplier" (`21608`).
  pub const INVALID_QUOTE_MULTIPLIER: Self = Self(21608);
  /// "invalid interest rate" (`21611`).
  pub const INVALID_INTEREST_RATE: Self = Self(21611);
  /// "invalid open interest" (`21612`).
  pub const INVALID_OPEN_INTEREST: Self = Self(21612);
  /// "invalid margin mode" (`21613`).
  pub const INVALID_MARGIN_MODE: Self = Self(21613);
  /// "no position found" (`21614`).
  pub const NO_POSITION_FOUND: Self = Self(21614);
  /// "invalid update margin direction" (`21615`).
  pub const INVALID_UPDATE_MARGIN_DIRECTION: Self = Self(21615);
  /// "asset does not exists for given index" (`21616`).
  pub const ASSET_NOT_EXIST: Self = Self(21616);
  /// "invalid create market parameters" (`21617`).
  pub const INVALID_CREATE_MARKET_PARAMETERS: Self = Self(21617);
  /// "invalid order type for market" (`21618`).
  pub const INVALID_ORDER_TYPE_FOR_MARKET: Self = Self(21618);
  /// "invalid market type" (`21619`).
  pub const INVALID_MARKET_TYPE: Self = Self(21619);
  /// "invalid funding clamp" (`21620`).
  pub const INVALID_FUNDING_CLAMP: Self = Self(21620);
  /// "invalid perps market index" (`21621`).
  pub const INVALID_PERPS_MARKET_INDEX: Self = Self(21621);
  /// "invalid order quote limit" (`21622`).
  pub const INVALID_ORDER_QUOTE_LIMIT: Self = Self(21622);
  /// "invalid open interest limit" (`21623`).
  pub const INVALID_OPEN_INTEREST_LIMIT: Self = Self(21623);
  /// "invalid min base amount" (`21624`).
  pub const INVALID_MIN_BASE_AMOUNT: Self = Self(21624);
  /// "invalid min quote amount" (`21625`).
  pub const INVALID_MIN_QUOTE_AMOUNT: Self = Self(21625);
  /// "invalid margin fraction" (`21626`).
  pub const INVALID_MARGIN_FRACTION: Self = Self(21626);
  /// "account is not the market operator" (`21629`).
  pub const NOT_MARKET_OPERATOR: Self = Self(21629);
  /// "market is outside its trading window" (`21631`).
  pub const MARKET_NOT_IN_TRADING_WINDOW: Self = Self(21631);
  /// "order price must be below the full payout" (`21632`).
  pub const PRICE_EXCEEDS_PAYOUT: Self = Self(21632);
  /// "invalid settlement price" (`21633`).
  pub const INVALID_SETTLEMENT_PRICE: Self = Self(21633);
  /// "market slot was released too recently" (`21634`).
  pub const MARKET_SLOT_RELEASED_RECENTLY: Self = Self(21634);
  /// "market timestamps can not change after the market has started" (`21635`).
  pub const MARKET_ALREADY_STARTED: Self = Self(21635);
  /// "public market index does not match the market slot" (`21637`).
  pub const PUBLIC_MARKET_INDEX_MISMATCH: Self = Self(21637);
  /// Order book is frozen (`21638`).
  pub const ORDER_BOOK_FROZEN: Self = Self(21638);
  /// "invalid order index" (`21700`).
  pub const INVALID_ORDER_INDEX: Self = Self(21700);
  /// "invalid base amount" (`21701`).
  pub const INVALID_BASE_AMOUNT: Self = Self(21701);
  /// "invalid price" (`21702`).
  pub const INVALID_PRICE: Self = Self(21702);
  /// "invalid isAsk" (`21703`).
  pub const INVALID_IS_ASK: Self = Self(21703);
  /// "invalid OrderType" (`21704`).
  pub const INVALID_ORDER_TYPE: Self = Self(21704);
  /// "invalid OrderTimeInForce" (`21705`).
  pub const INVALID_ORDER_TIME_IN_FORCE: Self = Self(21705);
  /// "invalid order base or quote amount" (`21706`).
  pub const INVALID_ORDER_AMOUNT: Self = Self(21706);
  /// "account is not owner of the order" (`21707`).
  pub const INVALID_ORDER_OWNER: Self = Self(21707);
  /// "order is empty" (`21708`).
  pub const EMPTY_ORDER: Self = Self(21708);
  /// "order is inactive" (`21709`).
  pub const INACTIVE_ORDER: Self = Self(21709);
  /// "unsupported order type" (`21710`).
  pub const UNSUPPORTED_ORDER_TYPE: Self = Self(21710);
  /// "invalid expiry" (`21711`).
  pub const INVALID_ORDER_EXPIRY: Self = Self(21711);
  /// "account has a queued cancel all orders request" (`21712`).
  pub const ACCOUNT_HAS_A_QUEUED_CANCEL_ALL_ORDERS_REQUEST: Self = Self(21712);
  /// "invalid cancel all time in force" (`21713`).
  pub const INVALID_CANCEL_ALL_TIME_IN_FORCE: Self = Self(21713);
  /// "invalid cancel all time" (`21714`).
  pub const INVALID_CANCEL_ALL_TIME: Self = Self(21714);
  /// "given order is not an active order" (`21715`).
  pub const INCTIVE_ORDER: Self = Self(21715);
  /// "order is not expired" (`21716`).
  pub const ORDER_NOT_EXPIRED: Self = Self(21716);
  /// "maximum active limit order count reached" (`21717`).
  pub const MAX_ORDERS_PER_ACCOUNT: Self = Self(21717);
  /// "maximum active limit order count per market reached" (`21718`).
  pub const MAX_ORDERS_PER_ACCOUNT_PER_MARKET: Self = Self(21718);
  /// "maximum pending order count reached" (`21719`).
  pub const MAX_PENDING_ORDERS_PER_ACCOUNT: Self = Self(21719);
  /// "maximum pending order count per market reached" (`21720`).
  pub const MAX_PENDING_ORDERS_PER_ACCOUNT_PER_MARKET: Self = Self(21720);
  /// "maximum twap order count reached" (`21721`).
  pub const MAX_TWAP_ORDERS_IN_EXCHANGE: Self = Self(21721);
  /// "maximum conditional order count reached" (`21722`).
  pub const MAX_CONDITIONAL_ORDERS_IN_EXCHANGE: Self = Self(21722);
  /// "invalid account health" (`21723`).
  pub const INVALID_ACCOUNT_HEALTH: Self = Self(21723);
  /// "invalid liquidation size" (`21724`).
  pub const INVALID_LIQUIDATION_SIZE: Self = Self(21724);
  /// "invalid liquidation price" (`21725`).
  pub const INVALID_LIQUIDATION_PRICE: Self = Self(21725);
  /// "insurance fund cannot be partially liquidated" (`21726`).
  pub const INSURANCE_FUND_CANNOT_BE_PARTIALLY_LIQUIDATED: Self = Self(21726);
  /// "invalid client order index" (`21727`).
  pub const INVALID_CLIENT_ORDER_INDEX: Self = Self(21727);
  /// Duplicate client order index (`21728`).
  pub const CLIENT_ORDER_INDEX_EXISTS: Self = Self(21728);
  /// "invalid order trigger price" (`21729`).
  pub const INVALID_ORDER_TRIGGER_PRICE: Self = Self(21729);
  /// "order price flagged as an accidental price" (`21733`).
  pub const FAT_FINGER_PRICE: Self = Self(21733);
  /// "limit order price is too far from the mark price" (`21734`).
  pub const PRICE_TOO_FAR_FROM_MARK_PRICE: Self = Self(21734);
  /// "SL/TP order price is too far from the trigger price" (`21735`).
  pub const PRICE_TOO_FAR_FROM_TRIGGER: Self = Self(21735);
  /// "invalid order trigger status" (`21736`).
  pub const INVALID_ORDER_TRIGGER_STATUS: Self = Self(21736);
  /// "invalid order status" (`21737`).
  pub const INVALID_ORDER_STATUS: Self = Self(21737);
  /// "invalid reduce only direction" (`21738`).
  pub const INVALID_REDUCE_ONLY_DIRECTION: Self = Self(21738);
  /// Not enough margin to create the order (`21739`).
  pub const NOT_ENOUGH_ORDER_MARGIN: Self = Self(21739);
  /// "invalid reduce only mode" (`21740`).
  pub const INVALID_REDUCE_ONLY_MODE: Self = Self(21740);
  /// "invalid grouping type" (`21741`).
  pub const INVALID_GROUPING_TYPE: Self = Self(21741);
  /// "invalid order group size" (`21742`).
  pub const INVALID_ORDER_GROUP_SIZE: Self = Self(21742);
  /// "invalid order info" (`21743`).
  pub const INVALID_ORDER_INFO: Self = Self(21743);
  /// "pools are not allowed to trade in spot markets" (`21744`).
  pub const INVALID_ACCOUNT_TYPE_FOR_SPOT_MARKET: Self = Self(21744);
  /// "only perps markets are allowed for L1 orders" (`21745`).
  pub const INVALID_MARKET_TYPE_FOR_L1_ORDER: Self = Self(21745);
  /// "public pools are not allowed to trade in isolated only markets" (`21747`).
  pub const PUBLIC_POOL_NOT_ALLOWED_IN_ISOLATED_ONLY_MARKET: Self = Self(21747);
  /// "user's margin mode conflicts with this market's required margin mode" (`21748`).
  pub const MARGIN_MODE_CONFLICTS_WITH_MARKET: Self = Self(21748);
  /// "order_version must be greater than the order's current version" (`21751`).
  pub const INVALID_ORDER_ORDER_VERSION: Self = Self(21751);
  /// "pools are not allowed to trade in binary options markets" (`21752`).
  pub const INVALID_ACCOUNT_TYPE_FOR_BINARY_OPTIONS_MARKET: Self = Self(21752);
  /// "order price is too far from the index price" (`21753`).
  pub const PRICE_TOO_FAR_FROM_INDEX_PRICE: Self = Self(21753);
  /// "invalid asset index" (`21801`).
  pub const INVALID_ASSET_INDEX: Self = Self(21801);
  /// "invalid asset margin mode" (`21802`).
  pub const INVALID_ASSET_MARGIN_MODE: Self = Self(21802);
  /// "asset already exists for given index" (`21803`).
  pub const ASSET_ALREADY_EXISTS: Self = Self(21803);
  /// "asset does not exist for given index" (`21804`).
  pub const ASSET_DOES_NOT_EXISTS: Self = Self(21804);
  /// "only usdc transfer supported" (`21805`).
  pub const ONLY_USDC_TRANSFER_SUPPORTED: Self = Self(21805);
  /// "invalid extension multiplier" (`21806`).
  pub const INVALID_EXTENSION_MULTIPLIER: Self = Self(21806);
  /// "invalid min transfer amount" (`21807`).
  pub const INVALID_MIN_TRANSFER_AMOUNT: Self = Self(21807);
  /// "invalid min withdrawal amount" (`21808`).
  pub const INVALID_MIN_WITHDRAWAL_AMOUNT: Self = Self(21808);
  /// "asset not found" (`21809`).
  pub const ASSET_NOT_FOUND: Self = Self(21809);
  /// "asset supply cap exceeded" (`21813`).
  pub const ASSET_SUPPLY_CAP_EXCEEDED: Self = Self(21813);
  /// "deleverage against itself" (`21901`).
  pub const DELEVERAGE_AGAINST_ITSELF: Self = Self(21901);
  /// "deleverage does not match liquidation status" (`21902`).
  pub const DELEVERAGE_DOES_NOT_MATCH_LIQUIDATION_STATUS: Self = Self(21902);
  /// "deleverage with open orders" (`21903`).
  pub const DELEVERAGE_WITH_OPEN_ORDERS: Self = Self(21903);
  /// "invalid deleverage size" (`21904`).
  pub const INVALID_DELEVERAGE_SIZE: Self = Self(21904);
  /// "invalid deleverage price" (`21905`).
  pub const INVALID_DELEVERAGE_PRICE: Self = Self(21905);
  /// "invalid deleverage side" (`21906`).
  pub const INVALID_DELEVERAGE_SIDE: Self = Self(21906);
  /// "invalid timestamps: end_timestamp must be greater than start_timestamp" (`22400`).
  pub const INVALID_TIMESTAMPS: Self = Self(22400);
  /// "invalid timestamp: timestamp must be greater than 0 and less than year 2286" (`22401`).
  pub const INVALID_TIMESTAMP: Self = Self(22401);
  /// "invalid resolution: resolution unsupported" (`22402`).
  pub const INVALID_RESOLUTION: Self = Self(22402);
  /// "time range exceeds maximum allowed range for the specified resolution" (`22403`).
  pub const TIME_RANGE_EXCEEDS_LIMIT: Self = Self(22403);
  /// "start_timestamp must be before end_timestamp" (`22501`).
  pub const EXPORT_INVALID_TIMESTAMP_RANGE: Self = Self(22501);
  /// "both start_timestamp and end_timestamp must be provided" (`22503`).
  pub const EXPORT_TIMESTAMP_REQUIRED: Self = Self(22503);
  /// "no export data found for the given parameters" (`22504`).
  pub const EXPORT_NO_DATA_FOUND: Self = Self(22504);
  /// "export queue is full, please try again later" (`22505`).
  pub const EXPORT_QUEUE_FULL: Self = Self(22505);
  /// "invalid export type" (`22506`).
  pub const EXPORT_INVALID_TYPE: Self = Self(22506);
  /// "export time range exceeds the maximum allowed limit" (`22507`).
  pub const EXPORT_TIMESTAMP_RANGE_TOO_LARGE: Self = Self(22507);
  /// "historical data export is not enabled" (`22509`).
  pub const EXPORT_HISTORICAL_DISABLED: Self = Self(22509);
  /// "historical data export requires a one-time payment" (`22510`).
  pub const EXPORT_PAYMENT_REQUIRED: Self = Self(22510);
  /// "Too Many Requests!" (`23000`).
  pub const TOO_MANY_REQUEST: Self = Self(23000);
  /// "Too Many Subscriptions!" (`23001`).
  pub const TOO_MANY_SUBSCRIPTIONS: Self = Self(23001);
  /// "Too Many Different Accounts!" (`23002`).
  pub const TOO_MANY_DIFFERENT_ACCOUNTS: Self = Self(23002);
  /// "Too Many Connections!" (`23003`).
  pub const TOO_MANY_CONNECTIONS: Self = Self(23003);
  /// "Too Many L2 Withdrawal Requests!" (`23004`).
  pub const TOO_MANY_L2_WITHDRAWALS: Self = Self(23004);
  /// "Too Many Fast Withdrawal Requests!" (`23005`).
  pub const TOO_MANY_FAST_WITHDRAWALS: Self = Self(23005);
  /// "Too Many Gasless Deposit Requests!" (`23006`).
  pub const TOO_MANY_GASLESS_DEPOSITS: Self = Self(23006);
  /// "Another fast withdrawal for this address is in progress, try again shortly" (`23007`).
  pub const FAST_WITHDRAW_IN_PROGRESS: Self = Self(23007);
  /// "this action is not permitted for this account" (`23100`).
  pub const PERMISSION_FORBIDDEN: Self = Self(23100);
  /// "not found" (`29404`).
  pub const NOT_FOUND: Self = Self(29404);
  /// "internal server error" (`29500`).
  pub const INTERNAL: Self = Self(29500);
  /// "Invalid Json" (`30000`).
  pub const WEBSOCKET_INVALID_JSON: Self = Self(30000);
  /// "Invalid Type" (`30001`).
  pub const WEBSOCKET_INVALID_TYPE: Self = Self(30001);
  /// "Not Subscribed to" (`30002`).
  pub const WEBSOCKET_NOT_SUBSCRIBED: Self = Self(30002);
  /// "Already Subscribed to" (`30003`).
  pub const WEBSOCKET_ALREADY_SUBSCRIBED: Self = Self(30003);
  /// "Failed to fetch" (`30004`).
  pub const WEBSOCKET_FETCH_FAILED: Self = Self(30004);
  /// "Invalid Channel" (`30005`).
  pub const WEBSOCKET_INVALID_CHANNEL: Self = Self(30005);
  /// "Operation isn't supported" (`30006`).
  pub const WEBSOCKET_NOT_SUPPORTED: Self = Self(30006);
  /// "Invalid Data" (`30007`).
  pub const WEBSOCKET_INVALID_DATA: Self = Self(30007);
  /// "Invalid account type" (`30008`).
  pub const WEBSOCKET_INVALID_ACCOUNT_TYPE: Self = Self(30008);
  /// "Too Many Websocket Messages!" (`30009`).
  pub const WEBSOCKET_RATE_LIMIT: Self = Self(30009);
  /// "Too Many Inflight Messages!" (`30010`).
  pub const WEBSOCKET_TOO_MANY_INFLIGHT: Self = Self(30010);
  /// "Failed to connect" (`30011`).
  pub const WEBSOCKET_FAILED_TO_CONNECT: Self = Self(30011);
  /// "Failed to subscribe" (`30012`).
  pub const WEBSOCKET_FAILED_TO_SUBSCRIBE: Self = Self(30012);
  /// "Message too large to send, unsubscribed from channel" (`30013`).
  pub const WEBSOCKET_MESSAGE_TOO_LARGE: Self = Self(30013);
  /// "Referral code already exists" (`41001`).
  pub const REFERRAL_ALREADY_EXISTS: Self = Self(41001);
  /// "Referral code is expired" (`41002`).
  pub const REFERRAL_EXPIRED: Self = Self(41002);
  /// "Referral code already used" (`41003`).
  pub const REFERRAL_ALREADY_USED: Self = Self(41003);
  /// "User can already access" (`41004`).
  pub const REFERRAL_USER_HAS_ACCESS: Self = Self(41004);
  /// "User can't invite" (`41005`).
  pub const REFERRAL_USER_CANT_INVITE: Self = Self(41005);
  /// "Invalid referral code" (`41006`).
  pub const REFERRAL_INVALID: Self = Self(41006);
  /// "Referral code is required" (`41007`).
  pub const REFERRAL_REQUIRED: Self = Self(41007);
  /// "Kickback can only be updated once per week" (`41008`).
  pub const REFERRAL_KICKBACK_UPDATE: Self = Self(41008);
  /// "Referral code has already been updated once, cannot update again" (`41009`).
  pub const REFERRAL_CODE_ALREADY_UPDATED: Self = Self(41009);
  /// "Referral code must be 4-14 characters and contain only uppercase letters (A-Z) and numbers (0-9)" (`41010`).
  pub const REFERRAL_CODE_INVALID: Self = Self(41010);
  /// "only main account index is valid, please use the main account" (`41011`).
  pub const REFERRAL_ONLY_MAIN_ACCOUNT: Self = Self(41011);
  /// "cannot use your own referral code" (`41012`).
  pub const REFERRAL_CANNOT_USE_OWN_CODE: Self = Self(41012);
  /// "referral codes can only be used by accounts with less than $10,000 of traded volume" (`41013`).
  pub const REFERRAL_VOLUME_TOO_HIGH: Self = Self(41013);
  /// "account is not whitelisted to create a guild" (`42001`).
  pub const GUILD_CREATION_NOT_ALLOWED: Self = Self(42001);
  /// "account already leads a guild" (`42002`).
  pub const GUILD_ALREADY_LEADER: Self = Self(42002);
  /// "account is already a member of a guild" (`42003`).
  pub const GUILD_ALREADY_MEMBER: Self = Self(42003);
  /// "guild name must be 3-32 characters of letters, numbers, spaces or basic punctuation" (`42004`).
  pub const GUILD_NAME_INVALID: Self = Self(42004);
  /// "guild name is already taken" (`42005`).
  pub const GUILD_NAME_TAKEN: Self = Self(42005);
  /// "guild description must be at most 500 characters" (`42006`).
  pub const GUILD_DESCRIPTION_TOO_LONG: Self = Self(42006);
  /// "account is not a member of a guild" (`42008`).
  pub const GUILD_NOT_MEMBER: Self = Self(42008);
  /// "only the guild leader can do this" (`42009`).
  pub const GUILD_NOT_LEADER: Self = Self(42009);
  /// "guild can only be renamed once every 30 days" (`42010`).
  pub const GUILD_RENAME_COOLDOWN: Self = Self(42010);
  /// "guild still has other members" (`42011`).
  pub const GUILD_NOT_EMPTY: Self = Self(42011);
  /// "only the guild leader or an admin can do this" (`42012`).
  pub const GUILD_NOT_ADMIN: Self = Self(42012);
  /// "guild does not accept join requests" (`42013`).
  pub const GUILD_JOIN_REQUESTS_OFF: Self = Self(42013);
  /// "a pending join request for this guild already exists" (`42014`).
  pub const GUILD_JOIN_REQUEST_EXISTS: Self = Self(42014);
  /// "join request not found or no longer pending" (`42015`).
  pub const GUILD_JOIN_REQUEST_MISSING: Self = Self(42015);
  /// "invite code not found, no longer pending, or not issued to this address" (`42016`).
  pub const GUILD_INVITE_MISSING: Self = Self(42016);
  /// "invite code has expired" (`42017`).
  pub const GUILD_INVITE_EXPIRED: Self = Self(42017);
  /// "a pending invite for this address already exists" (`42018`).
  pub const GUILD_INVITE_EXISTS: Self = Self(42018);
  /// "at most 10 invite codes can be created at once" (`42019`).
  pub const GUILD_TOO_MANY_INVITES: Self = Self(42019);
  /// "invalid l1 address" (`42020`).
  pub const GUILD_INVALID_ADDRESS: Self = Self(42020);
  /// "guild leader must transfer leadership before leaving" (`42021`).
  pub const GUILD_LEADER_CANNOT_LEAVE: Self = Self(42021);
  /// "address is not a member of your guild" (`42022`).
  pub const GUILD_TARGET_NOT_MEMBER: Self = Self(42022);
  /// "not allowed to change or remove this member" (`42023`).
  pub const GUILD_ROLE_NOT_ALLOWED: Self = Self(42023);
  /// "guild has reached its member limit" (`42024`).
  pub const GUILD_FULL: Self = Self(42024);
  /// "max_members cannot be lower than the current member count" (`42025`).
  pub const GUILD_MAX_MEMBERS_TOO_LOW: Self = Self(42025);
  /// "guild duel not found" (`42026`).
  pub const GUILD_DUEL_NOT_FOUND: Self = Self(42026);
  /// "guild already has a duel in progress" (`42027`).
  pub const GUILD_DUEL_ALREADY_ACTIVE: Self = Self(42027);
  /// "the other guild already has a duel in progress" (`42028`).
  pub const GUILD_DUEL_TARGET_BUSY: Self = Self(42028);
  /// "a guild cannot challenge itself" (`42029`).
  pub const GUILD_DUEL_SELF: Self = Self(42029);
  /// "the other guild must respond to the pending offer" (`42030`).
  pub const GUILD_DUEL_NOT_YOUR_TURN: Self = Self(42030);
  /// "offer is no longer pending or its start time is no longer reachable" (`42031`).
  pub const GUILD_DUEL_OFFER_STALE: Self = Self(42031);
  /// "invalid metric, stake, start time, duration or min members" (`42032`).
  pub const GUILD_DUEL_INVALID_TERMS: Self = Self(42032);
  /// "action not allowed in the duel's current status" (`42033`).
  pub const GUILD_DUEL_BAD_STATUS: Self = Self(42033);
  /// "transfer must be an executed USDC transfer from a roster member to the escrow account" (`42034`).
  pub const GUILD_DUEL_INVALID_STAKE: Self = Self(42034);
  /// "transfer memo does not match this duel" (`42035`).
  pub const GUILD_DUEL_MEMO_MISMATCH: Self = Self(42035);
  /// "transfer is already recorded as a stake of this duel" (`42036`).
  pub const GUILD_DUEL_STAKE_EXISTS: Self = Self(42036);
  /// "stake transfer not found or not executed yet" (`42037`).
  pub const GUILD_DUEL_STAKE_TX_NOT_FOUND: Self = Self(42037);
  /// "guild duels are currently disabled" (`42038`).
  pub const GUILD_DUEL_DISABLED: Self = Self(42038);
  /// "roster members cannot leave or be removed while the guild is in a committed duel" (`42039`).
  pub const GUILD_DUEL_IN_PROGRESS: Self = Self(42039);
  /// "transfer reached escrow but cannot be used as the stake; its refund has been queued" (`42040`).
  pub const GUILD_DUEL_REFUND_QUEUED: Self = Self(42040);
  /// "roster is below the minimum size" (`42041`).
  pub const GUILD_DUEL_ROSTER_TOO_SMALL: Self = Self(42041);
  /// "a challenge to this guild is already pending" (`42042`).
  pub const GUILD_DUEL_CHALLENGE_PENDING: Self = Self(42042);
  /// "guild has too many open challenges" (`42043`).
  pub const GUILD_DUEL_TOO_MANY_OUTGOING: Self = Self(42043);
  /// "guild or duel is busy, re-try later" (`42044`).
  pub const GUILD_BUSY: Self = Self(42044);
  /// "Unauthorized use of the API, contact our team if you think you got this in error." (`52001`).
  pub const BLACKLIST_BLOCKS_ACTION: Self = Self(52001);
  /// "You've reached the limit of Standard trading and can now only close or reduce positions. Upgrade to Advanced to keep trading normally. Standard accounts stay free forever for casual use." (`52002`).
  pub const ENCOURAGE_PREMIUM: Self = Self(52002);
  /// "api token expiry is before minimum allowed expiry of 5 minutes" (`61001`).
  pub const API_TOKEN_EXPIRY_BEFORE_MIN_ALLOWED: Self = Self(61001);
  /// "api token expiry is after maximum allowed expiry of 10 years" (`61002`).
  pub const API_TOKEN_EXPIRY_AFTER_MAX_ALLOWED: Self = Self(61002);
  /// "maximum number of 10 api tokens for the account exceeded" (`61003`).
  pub const API_TOKEN_MAX_TOKENS_EXCEEDED: Self = Self(61003);
  /// "custom scopes for api tokens are not supported yet" (`61004`).
  pub const API_TOKEN_CUSTOM_SCOPES_NOT_SUPPORTED: Self = Self(61004);
  /// "api token not found or does not belong to this account" (`61005`).
  pub const API_TOKEN_NOT_FOUND: Self = Self(61005);
  /// "api token has already been revoked" (`61006`).
  pub const API_TOKEN_ALREADY_REVOKED: Self = Self(61006);
  /// "api token name cannot be empty" (`61007`).
  pub const API_TOKEN_NAME_EMPTY: Self = Self(61007);
  /// "api token name cannot exceed 50 characters" (`61008`).
  pub const API_TOKEN_NAME_TOO_LONG: Self = Self(61008);
  /// "api token name can only contain letters, numbers, spaces, hyphens, underscores, and periods" (`61009`).
  pub const API_TOKEN_NAME_INVALID_CHARS: Self = Self(61009);
  /// "tier change already in progress" (`62001`).
  pub const TIER_CHANGE_IN_PROGRESS: Self = Self(62001);
  /// "invalid tier" (`62002`).
  pub const TIER_CHANGE_INVALID_TIER: Self = Self(62002);
  /// "account already part of requested tier" (`62003`).
  pub const TIER_CHANGE_SAME_TIER: Self = Self(62003);
  /// "downgrades require a 24-hour cooldown after the last tier change; try again later" (`62006`).
  pub const TIER_CHANGE_TOO_MANY_REQUEST: Self = Self(62006);
  /// "maker-only api key can only send 0ms delay transactions" (`62007`).
  pub const MAKER_ONLY_KEY_NON_MAKER_TX: Self = Self(62007);
  /// "maker-only api key indexes can only be changed once per hour" (`62008`).
  pub const MAKER_ONLY_CHANGE_TOO_FREQUENT: Self = Self(62008);
  /// "maker-only api key can only be used with advanced accounts" (`62009`).
  pub const MAKER_ONLY_KEY_REQUIRES_PREMIUM: Self = Self(62009);
  /// "account has more sub-accounts than the requested tier allows" (`62010`).
  pub const TIER_CHANGE_TOO_MANY_SUB_ACCOUNTS: Self = Self(62010);
  /// "advanced accounts cannot be force moved to another tier" (`62011`).
  pub const TIER_CHANGE_FORCE_PREMIUM: Self = Self(62011);
  /// "account tier requires orders to carry its integrator with at least the minimum fees" (`62012`).
  pub const TIER_INTEGRATOR_FEE_REQUIRED: Self = Self(62012);
  /// "rfq not found" (`64001`).
  pub const RFQ_NOT_FOUND: Self = Self(64001);
  /// "invalid market_index" (`64002`).
  pub const RFQ_INVALID_MARKET_INDEX: Self = Self(64002);
  /// "base_amount must be a valid positive integer" (`64003`).
  pub const RFQ_INVALID_BASE_AMOUNT: Self = Self(64003);
  /// "insufficient balance for rfq request" (`64004`).
  pub const RFQ_INSUFFICIENT_BALANCE: Self = Self(64004);
  /// "account is not whitelisted for rfq" (`64005`).
  pub const RFQ_NOT_WHITELISTED: Self = Self(64005);
  /// "rfq is already closed" (`64006`).
  pub const RFQ_ALREADY_CLOSED: Self = Self(64006);
  /// "invalid rfq status transition" (`64007`).
  pub const RFQ_INVALID_STATUS_TRANSITION: Self = Self(64007);
  /// "account is not the owner of this rfq" (`64008`).
  pub const RFQ_NOT_OWNER: Self = Self(64008);
  /// "rfq is being processed, please try again" (`64010`).
  pub const RFQ_LOCKED: Self = Self(64010);
  /// "quote_amount must be a valid positive integer" (`64011`).
  pub const RFQ_INVALID_QUOTE_AMOUNT: Self = Self(64011);
  /// "either base_amount or quote_amount must be provided" (`64012`).
  pub const RFQ_MISSING_AMOUNT: Self = Self(64012);
  /// "too many active rfqs already exist for this market" (`64013`).
  pub const RFQ_ACTIVE_EXISTS: Self = Self(64013);
  /// "buying volume quota is not enabled" (`69001`).
  pub const BUY_VOLUME_QUOTA_DISABLED: Self = Self(69001);
  /// "quota must be a positive integer" (`69002`).
  pub const BUY_VOLUME_QUOTA_INVALID_AMOUNT: Self = Self(69002);
  /// "transfer amount does not match quota * price" (`69003`).
  pub const BUY_VOLUME_QUOTA_PAYMENT: Self = Self(69003);
  /// "destination is not a known L1 address" (`69004`).
  pub const BUY_VOLUME_QUOTA_DESTINATION: Self = Self(69004);
  /// "purchase would exceed the maximum volume quota" (`69005`).
  pub const BUY_VOLUME_QUOTA_OVER_CAP: Self = Self(69005);
  /// "volume quota does not apply to this account tier" (`69006`).
  pub const BUY_VOLUME_QUOTA_NOT_ENFORCED: Self = Self(69006);
  /// "purchase is below the minimum USDC transfer amount" (`69007`).
  pub const BUY_VOLUME_QUOTA_BELOW_MINIMUM: Self = Self(69007);
  /// "payment transfer failed; nothing was charged or credited" (`69008`).
  pub const BUY_VOLUME_QUOTA_PAYMENT_FAILED: Self = Self(69008);
  /// "payment transfer is not executed yet; retry with tx_hash once it is" (`69009`).
  pub const BUY_VOLUME_QUOTA_PAYMENT_PENDING: Self = Self(69009);
  /// "payment transfer was already credited" (`69010`).
  pub const BUY_VOLUME_QUOTA_ALREADY_CREDITED: Self = Self(69010);
  /// "no volume quota purchase recorded for tx_hash" (`69011`).
  pub const BUY_VOLUME_QUOTA_UNKNOWN_PURCHASE: Self = Self(69011);
  /// API key restriction: key expired (`71001`).
  pub const API_KEY_EXPIRED: Self = Self(71001);
  /// API key restriction: market not allowed (`71002`).
  pub const API_KEY_MARKET_NOT_ALLOWED: Self = Self(71002);
  /// API key restriction: action not allowed (`71003`).
  pub const API_KEY_ACTION_NOT_ALLOWED: Self = Self(71003);
  /// "api key restriction timestamp must be recent and newer than the current one" (`71004`).
  pub const API_KEY_RESTRICTION_STALE: Self = Self(71004);
  /// "public_key does not match the api key's current public key" (`71005`).
  pub const API_KEY_RESTRICTION_KEY_CHANGED: Self = Self(71005);
  /// API key restriction: IP address not allowed (`71006`).
  pub const API_KEY_IP_NOT_ALLOWED: Self = Self(71006);

  /// Returns `true` if `self == ErrorCode::OK` (`200`).
  #[inline]
  pub const fn is_ok(self) -> bool {
    self.0 == 200
  }
}

/// Lighter transaction type discriminant (`tx_type` in `sendTx`, `EnrichedTx`, and `account_tx`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  is(attrs(inline)),
  unwrap(attrs(inline)),
  try_unwrap(attrs(inline))
)]
#[non_exhaustive]
pub enum TxType {
  /// Empty placeholder transaction (`0`).
  Empty,
  /// L1 deposit (`1`).
  L1Deposit,
  /// L1 change Schnorr public key (`2`).
  L1ChangePubKey,
  /// L1 create market (`3`).
  L1CreateMarket,
  /// L1 update market (`4`).
  L1UpdateMarket,
  /// L1 cancel all orders (`5`).
  L1CancelAllOrders,
  /// L1 withdraw (`6`).
  L1Withdraw,
  /// L1 create order (`7`).
  L1CreateOrder,
  /// L2 change Schnorr public key (`8`).
  L2ChangePubKey,
  /// L2 create sub-account (`9`).
  L2CreateSubAccount,
  /// L2 create public pool (`10`).
  L2CreatePublicPool,
  /// L2 update public pool (`11`).
  L2UpdatePublicPool,
  /// L2 transfer (`12`).
  L2Transfer,
  /// L2 withdraw (`13`).
  L2Withdraw,
  /// L2 create order (`14`).
  L2CreateOrder,
  /// L2 cancel order (`15`).
  L2CancelOrder,
  /// L2 cancel all orders (`16`).
  L2CancelAllOrders,
  /// L2 modify order (`17`).
  L2ModifyOrder,
  /// L2 mint public pool shares (`18`).
  L2MintShares,
  /// L2 burn public pool shares (`19`).
  L2BurnShares,
  /// L2 update leverage (`20`).
  L2UpdateLeverage,
  /// Sequencer internal claim order (`21`).
  InternalClaimOrder,
  /// Sequencer internal cancel order (`22`).
  InternalCancelOrder,
  /// Sequencer internal deleverage (`23`).
  InternalDeleverage,
  /// Sequencer internal exit position (`24`).
  InternalExitPosition,
  /// Sequencer internal cancel all orders (`25`).
  InternalCancelAllOrders,
  /// Sequencer internal liquidate position (`26`).
  InternalLiquidatePosition,
  /// Sequencer internal create order (`27`).
  InternalCreateOrder,
  /// L2 create grouped orders (OTO / OCO / OTOCO) (`28`).
  L2CreateGroupedOrders,
  /// L2 update isolated margin (`29`).
  L2UpdateMargin,
  /// L1 burn shares (`30`).
  L1BurnShares,
  /// L1 register asset (`31`).
  L1RegisterAsset,
  /// L1 update asset (`32`).
  L1UpdateAsset,
  /// L2 create staking pool (`33`).
  L2CreateStakingPool,
  /// L2 stake assets (`35`).
  L2StakeAssets,
  /// L2 unstake assets (`36`).
  L2UnstakeAssets,
  /// L1 unstake assets (`37`).
  L1UnstakeAssets,
  /// L1 set system config (`38`).
  L1SetSystemConfig,
  /// L2 force burn shares (`40`).
  L2ForceBurnShares,
  /// L2 update account trading mode config (`41`).
  L2UpdateAccountConfig,
  /// L2 update account asset margin config (`42`).
  L2UpdateAccountAssetConfig,
  /// L2 strategy transfer (`43`).
  L2StrategyTransfer,
  /// L2 update market config (`44`).
  L2UpdateMarketConfig,
  /// L2 approve integrator (`45`).
  L2ApproveIntegrator,
  /// Binary options operator create market (`49`).
  BinaryOptionsOperatorCreateMarket,
  /// Binary options operator settle market (`50`).
  BinaryOptionsOperatorSettleMarket,
  /// Binary options operator update market (`52`).
  BinaryOptionsOperatorUpdateMarket,
  /// L2 change secp256k1 ECDSA public key (`54`).
  L2ChangeEcdsaPubKey,
  /// Forward-compatible unknown transaction type code (rejected under `strict-serde`).
  Unknown(u8),
}

impl TxType {
  /// Returns the numeric wire transaction type code.
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::Empty => 0,
      Self::L1Deposit => 1,
      Self::L1ChangePubKey => 2,
      Self::L1CreateMarket => 3,
      Self::L1UpdateMarket => 4,
      Self::L1CancelAllOrders => 5,
      Self::L1Withdraw => 6,
      Self::L1CreateOrder => 7,
      Self::L2ChangePubKey => 8,
      Self::L2CreateSubAccount => 9,
      Self::L2CreatePublicPool => 10,
      Self::L2UpdatePublicPool => 11,
      Self::L2Transfer => 12,
      Self::L2Withdraw => 13,
      Self::L2CreateOrder => 14,
      Self::L2CancelOrder => 15,
      Self::L2CancelAllOrders => 16,
      Self::L2ModifyOrder => 17,
      Self::L2MintShares => 18,
      Self::L2BurnShares => 19,
      Self::L2UpdateLeverage => 20,
      Self::InternalClaimOrder => 21,
      Self::InternalCancelOrder => 22,
      Self::InternalDeleverage => 23,
      Self::InternalExitPosition => 24,
      Self::InternalCancelAllOrders => 25,
      Self::InternalLiquidatePosition => 26,
      Self::InternalCreateOrder => 27,
      Self::L2CreateGroupedOrders => 28,
      Self::L2UpdateMargin => 29,
      Self::L1BurnShares => 30,
      Self::L1RegisterAsset => 31,
      Self::L1UpdateAsset => 32,
      Self::L2CreateStakingPool => 33,
      Self::L2StakeAssets => 35,
      Self::L2UnstakeAssets => 36,
      Self::L1UnstakeAssets => 37,
      Self::L1SetSystemConfig => 38,
      Self::L2ForceBurnShares => 40,
      Self::L2UpdateAccountConfig => 41,
      Self::L2UpdateAccountAssetConfig => 42,
      Self::L2StrategyTransfer => 43,
      Self::L2UpdateMarketConfig => 44,
      Self::L2ApproveIntegrator => 45,
      Self::BinaryOptionsOperatorCreateMarket => 49,
      Self::BinaryOptionsOperatorSettleMarket => 50,
      Self::BinaryOptionsOperatorUpdateMarket => 52,
      Self::L2ChangeEcdsaPubKey => 54,
      Self::Unknown(code) => code,
    }
  }

  /// Decodes a numeric transaction type code into a `TxType`.
  #[inline]
  pub const fn from_code(code: u8) -> Self {
    match code {
      0 => Self::Empty,
      1 => Self::L1Deposit,
      2 => Self::L1ChangePubKey,
      3 => Self::L1CreateMarket,
      4 => Self::L1UpdateMarket,
      5 => Self::L1CancelAllOrders,
      6 => Self::L1Withdraw,
      7 => Self::L1CreateOrder,
      8 => Self::L2ChangePubKey,
      9 => Self::L2CreateSubAccount,
      10 => Self::L2CreatePublicPool,
      11 => Self::L2UpdatePublicPool,
      12 => Self::L2Transfer,
      13 => Self::L2Withdraw,
      14 => Self::L2CreateOrder,
      15 => Self::L2CancelOrder,
      16 => Self::L2CancelAllOrders,
      17 => Self::L2ModifyOrder,
      18 => Self::L2MintShares,
      19 => Self::L2BurnShares,
      20 => Self::L2UpdateLeverage,
      21 => Self::InternalClaimOrder,
      22 => Self::InternalCancelOrder,
      23 => Self::InternalDeleverage,
      24 => Self::InternalExitPosition,
      25 => Self::InternalCancelAllOrders,
      26 => Self::InternalLiquidatePosition,
      27 => Self::InternalCreateOrder,
      28 => Self::L2CreateGroupedOrders,
      29 => Self::L2UpdateMargin,
      30 => Self::L1BurnShares,
      31 => Self::L1RegisterAsset,
      32 => Self::L1UpdateAsset,
      33 => Self::L2CreateStakingPool,
      35 => Self::L2StakeAssets,
      36 => Self::L2UnstakeAssets,
      37 => Self::L1UnstakeAssets,
      38 => Self::L1SetSystemConfig,
      40 => Self::L2ForceBurnShares,
      41 => Self::L2UpdateAccountConfig,
      42 => Self::L2UpdateAccountAssetConfig,
      43 => Self::L2StrategyTransfer,
      44 => Self::L2UpdateMarketConfig,
      45 => Self::L2ApproveIntegrator,
      49 => Self::BinaryOptionsOperatorCreateMarket,
      50 => Self::BinaryOptionsOperatorSettleMarket,
      52 => Self::BinaryOptionsOperatorUpdateMarket,
      54 => Self::L2ChangeEcdsaPubKey,
      other => Self::Unknown(other),
    }
  }
}

impl From<u8> for TxType {
  #[inline]
  fn from(code: u8) -> Self {
    Self::from_code(code)
  }
}

impl From<TxType> for u8 {
  #[inline]
  fn from(value: TxType) -> Self {
    value.as_code()
  }
}

#[cfg(feature = "serde")]
mod tx_type_serde {
  use core::fmt;
  use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Visitor};

  use super::TxType;

  impl Serialize for TxType {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      serializer.serialize_u8(self.as_code())
    }
  }

  impl<'de> Deserialize<'de> for TxType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct TxTypeVisitor;

      impl Visitor<'_> for TxTypeVisitor {
        type Value = TxType;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a Lighter transaction type integer (0..=255)")
        }

        fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
        where
          E: serde::de::Error,
        {
          let code = u8::try_from(value)
            .map_err(|_| E::custom(format_args!("tx_type out of range: {value}")))?;
          let parsed = TxType::from_code(code);
          #[cfg(feature = "strict-serde")]
          if parsed.is_unknown() {
            return Err(E::custom(format_args!("unknown Lighter tx_type {code}")));
          }
          Ok(parsed)
        }

        fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
        where
          E: serde::de::Error,
        {
          let code = u8::try_from(value)
            .map_err(|_| E::custom(format_args!("tx_type out of range: {value}")))?;
          self.visit_u64(u64::from(code))
        }
      }

      deserializer.deserialize_u64(TxTypeVisitor)
    }
  }
}

/// Execution status of an L2 transaction (`status` in `EnrichedTx` and `account_tx`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum TxStatus {
  /// Transaction failed (`0`).
  Failed,
  /// Transaction is pending execution (`1`).
  Pending,
  /// Transaction executed (`2`).
  Executed,
  /// Transaction is pending final settlement state (`3`).
  PendingFinalState,
}

impl TxStatus {
  /// Returns the wire integer status code.
  #[inline]
  pub const fn as_code(self) -> i32 {
    match self {
      Self::Failed => 0,
      Self::Pending => 1,
      Self::Executed => 2,
      Self::PendingFinalState => 3,
    }
  }
}

impl TryFrom<i32> for TxStatus {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: i32) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Failed),
      1 => Ok(Self::Pending),
      2 => Ok(Self::Executed),
      3 => Ok(Self::PendingFinalState),
      _ => Err(ParseEnumError::new("TxStatus")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(TxStatus, i32, "a Lighter transaction status (0..=3)");

/// Cryptographic key algorithm registered for an API key slot (`key_type`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum KeyType {
  /// Legacy 40-byte ECgFp5 Schnorr API key (`0`).
  Schnorr,
  /// Default 32-byte secp256k1 ECDSA API key (`1`).
  Ecdsa,
}

impl KeyType {
  /// Returns the wire integer key type (`0` or `1`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::Schnorr => 0,
      Self::Ecdsa => 1,
    }
  }
}

impl TryFrom<u8> for KeyType {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Schnorr),
      1 => Ok(Self::Ecdsa),
      _ => Err(ParseEnumError::new("KeyType")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(
  KeyType,
  u8,
  "a Lighter API key type (0 = Schnorr, 1 = ECDSA)"
);

/// Position margin mode (`margin_mode` integer in positions and `UpdateLeverage`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum MarginMode {
  /// Cross margin (`0`).
  Cross,
  /// Isolated margin (`1`).
  Isolated,
}

impl MarginMode {
  /// Returns the wire integer margin mode (`0` or `1`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::Cross => 0,
      Self::Isolated => 1,
    }
  }
}

impl TryFrom<u8> for MarginMode {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Cross),
      1 => Ok(Self::Isolated),
      _ => Err(ParseEnumError::new("MarginMode")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(
  MarginMode,
  u8,
  "a Lighter margin mode (0 = cross, 1 = isolated)"
);

/// Direction of an isolated-margin adjustment (`UpdateMargin`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum MarginUpdateDirection {
  /// Remove USDC from isolated margin (`0`).
  Remove,
  /// Add USDC to isolated margin (`1`).
  Add,
}

impl MarginUpdateDirection {
  /// Returns the wire integer direction (`0` or `1`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::Remove => 0,
      Self::Add => 1,
    }
  }
}

impl TryFrom<u8> for MarginUpdateDirection {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Remove),
      1 => Ok(Self::Add),
      _ => Err(ParseEnumError::new("MarginUpdateDirection")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(
  MarginUpdateDirection,
  u8,
  "a margin update direction (0 = remove, 1 = add)"
);

/// Account trading mode (`account_trading_mode` integer).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum AccountTradingMode {
  /// Classic / standard trading mode (`0`).
  Classic,
  /// Unified trading account mode (`1`).
  Unified,
}

impl AccountTradingMode {
  /// Returns the wire integer trading mode (`0` or `1`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::Classic => 0,
      Self::Unified => 1,
    }
  }
}

impl TryFrom<u8> for AccountTradingMode {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Classic),
      1 => Ok(Self::Unified),
      _ => Err(ParseEnumError::new("AccountTradingMode")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(
  AccountTradingMode,
  u8,
  "an account trading mode (0 = classic, 1 = unified)"
);

/// Signed position direction (`sign` integer: `-1` for short / NO, `1` for long / YES).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum PositionSign {
  /// Short perpetual position or NO/Down binary-options position (`-1`).
  Short,
  /// Long perpetual position or YES/Up binary-options position (`1`).
  Long,
}

impl PositionSign {
  /// Returns the wire integer sign (`-1` or `1`).
  #[inline]
  pub const fn as_code(self) -> i8 {
    match self {
      Self::Short => -1,
      Self::Long => 1,
    }
  }
}

impl TryFrom<i8> for PositionSign {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: i8) -> Result<Self, Self::Error> {
    match value {
      -1 => Ok(Self::Short),
      1 => Ok(Self::Long),
      _ => Err(ParseEnumError::new("PositionSign")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(PositionSign, i8, "a position sign (-1 or 1)");

/// Grouped order execution type (`GroupingType` in `L2CreateGroupedOrders`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum GroupingType {
  /// Single/ungrouped (`0`).
  None,
  /// One-Triggers-the-Other (`1`).
  OneTriggersTheOther,
  /// One-Cancels-the-Other (`2`).
  OneCancelsTheOther,
  /// One-Triggers-a-One-Cancels-the-Other (`3`).
  OneTriggersAOneCancelsTheOther,
}

impl GroupingType {
  /// Returns the wire integer grouping code (`0..=3`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::None => 0,
      Self::OneTriggersTheOther => 1,
      Self::OneCancelsTheOther => 2,
      Self::OneTriggersAOneCancelsTheOther => 3,
    }
  }
}

impl TryFrom<u8> for GroupingType {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::None),
      1 => Ok(Self::OneTriggersTheOther),
      2 => Ok(Self::OneCancelsTheOther),
      3 => Ok(Self::OneTriggersAOneCancelsTheOther),
      _ => Err(ParseEnumError::new("GroupingType")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(GroupingType, u8, "a grouping type (0..=3)");

/// Time-in-force mode for `L2CancelAllOrders`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum CancelAllTimeInForce {
  /// Cancel all orders immediately (`0`).
  Immediate,
  /// Schedule a dead-man's-switch cancel-all at `Time` (`1`).
  Scheduled,
  /// Abort an existing scheduled cancel-all (`2`).
  AbortScheduled,
}

impl CancelAllTimeInForce {
  /// Returns the wire integer cancel-all time-in-force (`0..=2`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::Immediate => 0,
      Self::Scheduled => 1,
      Self::AbortScheduled => 2,
    }
  }
}

impl TryFrom<u8> for CancelAllTimeInForce {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Immediate),
      1 => Ok(Self::Scheduled),
      2 => Ok(Self::AbortScheduled),
      _ => Err(ParseEnumError::new("CancelAllTimeInForce")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(
  CancelAllTimeInForce,
  u8,
  "a cancel-all time-in-force (0..=2)"
);

/// Asset routing destination/source in L2 transfers and withdrawals.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum AssetRouteType {
  /// Perpetual margin balance route (`0`).
  Perps,
  /// Spot asset balance route (`1`).
  Spot,
}

impl AssetRouteType {
  /// Returns the wire integer route type (`0` or `1`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::Perps => 0,
      Self::Spot => 1,
    }
  }
}

impl TryFrom<u8> for AssetRouteType {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Perps),
      1 => Ok(Self::Spot),
      _ => Err(ParseEnumError::new("AssetRouteType")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(
  AssetRouteType,
  u8,
  "an asset route type (0 = perps, 1 = spot)"
);

/// Self-trade prevention action (`AttributeTypeSelfTradeBehaviorMode = 6`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum SelfTradeBehavior {
  /// Cancel the resting maker order (`0`).
  ExpireMaker,
  /// Cancel the incoming taker order (`1`).
  ExpireTaker,
  /// Cancel both orders (`2`).
  CancelBoth,
  /// Reduce sizes symmetrically (`3`). Not allowed with [`SelfTradeEquality::MasterAccountIndex`].
  Reduce,
}

impl SelfTradeBehavior {
  /// Returns the wire integer behavior mode (`0..=3`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::ExpireMaker => 0,
      Self::ExpireTaker => 1,
      Self::CancelBoth => 2,
      Self::Reduce => 3,
    }
  }
}

impl TryFrom<u8> for SelfTradeBehavior {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::ExpireMaker),
      1 => Ok(Self::ExpireTaker),
      2 => Ok(Self::CancelBoth),
      3 => Ok(Self::Reduce),
      _ => Err(ParseEnumError::new("SelfTradeBehavior")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(SelfTradeBehavior, u8, "a self-trade behavior mode (0..=3)");

/// Self-trade account matching scope (`AttributeTypeSelfTradeEqualityMode = 7`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum SelfTradeEquality {
  /// Prevent self-trades within the same account/sub-account (`0`).
  AccountIndex,
  /// Prevent self-trades across all sub-accounts sharing a master account (`1`).
  MasterAccountIndex,
}

impl SelfTradeEquality {
  /// Returns the wire integer equality mode (`0` or `1`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::AccountIndex => 0,
      Self::MasterAccountIndex => 1,
    }
  }
}

impl TryFrom<u8> for SelfTradeEquality {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::AccountIndex),
      1 => Ok(Self::MasterAccountIndex),
      _ => Err(ParseEnumError::new("SelfTradeEquality")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(SelfTradeEquality, u8, "a self-trade equality mode (0 or 1)");

/// Optional L2 transaction attribute key (`L2TxAttributes` map keys `1..=9`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum L2TxAttributeType {
  /// Integrator fee collector account index (`1`).
  IntegratorAccountIndex,
  /// Integrator taker fee in millionths (`2`).
  IntegratorTakerFee,
  /// Integrator maker fee in millionths (`3`).
  IntegratorMakerFee,
  /// Skip sequential nonce enforcement when set to `1` (`4`).
  SkipTxNonce,
  /// Target a single market ID in `CancelAllOrders` (`5`).
  CancelAllMarketIndex,
  /// Self-trade prevention behavior mode (`6`).
  SelfTradeBehaviorMode,
  /// Self-trade prevention equality scope (`7`).
  SelfTradeEqualityMode,
  /// Monotonic order version for modify/cancel ordering (`8`).
  OrderVersion,
  /// Revoke an API public key without L1 signature (`9`).
  RevokePubKeyWithoutL1Signature,
}

impl L2TxAttributeType {
  /// Returns the wire attribute type ID (`1..=9`).
  #[inline]
  pub const fn as_code(self) -> u8 {
    match self {
      Self::IntegratorAccountIndex => 1,
      Self::IntegratorTakerFee => 2,
      Self::IntegratorMakerFee => 3,
      Self::SkipTxNonce => 4,
      Self::CancelAllMarketIndex => 5,
      Self::SelfTradeBehaviorMode => 6,
      Self::SelfTradeEqualityMode => 7,
      Self::OrderVersion => 8,
      Self::RevokePubKeyWithoutL1Signature => 9,
    }
  }
}

impl TryFrom<u8> for L2TxAttributeType {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: u8) -> Result<Self, Self::Error> {
    match value {
      1 => Ok(Self::IntegratorAccountIndex),
      2 => Ok(Self::IntegratorTakerFee),
      3 => Ok(Self::IntegratorMakerFee),
      4 => Ok(Self::SkipTxNonce),
      5 => Ok(Self::CancelAllMarketIndex),
      6 => Ok(Self::SelfTradeBehaviorMode),
      7 => Ok(Self::SelfTradeEqualityMode),
      8 => Ok(Self::OrderVersion),
      9 => Ok(Self::RevokePubKeyWithoutL1Signature),
      _ => Err(ParseEnumError::new("L2TxAttributeType")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(
  L2TxAttributeType,
  u8,
  "an L2 transaction attribute type (1..=9)"
);

/// Binary-options settlement outcome (`outcome` integer).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum MarketOutcome {
  /// Unsettled or refunded (`0`).
  None,
  /// Settled No / Down (`1`).
  No,
  /// Settled Yes / Up (`2`).
  Yes,
}

impl MarketOutcome {
  /// Returns the wire integer outcome (`0..=2`).
  #[inline]
  pub const fn as_code(self) -> i32 {
    match self {
      Self::None => 0,
      Self::No => 1,
      Self::Yes => 2,
    }
  }
}

impl TryFrom<i32> for MarketOutcome {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: i32) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::None),
      1 => Ok(Self::No),
      2 => Ok(Self::Yes),
      _ => Err(ParseEnumError::new("MarketOutcome")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(MarketOutcome, i32, "a binary-options outcome (0..=2)");

/// Binary-options settlement curve type (`settlement_type` integer).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum SettlementType {
  /// Discrete payout (`0`).
  Discrete,
  /// Continuous payout (`1`).
  Continuous,
}

impl SettlementType {
  /// Returns the wire integer settlement type (`0` or `1`).
  #[inline]
  pub const fn as_code(self) -> i32 {
    match self {
      Self::Discrete => 0,
      Self::Continuous => 1,
    }
  }
}

impl TryFrom<i32> for SettlementType {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: i32) -> Result<Self, Self::Error> {
    match value {
      0 => Ok(Self::Discrete),
      1 => Ok(Self::Continuous),
      _ => Err(ParseEnumError::new("SettlementType")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(SettlementType, i32, "a settlement type (0 or 1)");

/// RFQ trade direction (`-1` = redacted/hidden, `0` = sell, `1` = buy).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum RfqDirection {
  /// Direction redacted from non-requester (`-1`).
  Hidden,
  /// Sell (`0`).
  Sell,
  /// Buy (`1`).
  Buy,
}

impl RfqDirection {
  /// Returns the wire integer RFQ direction (`-1`, `0`, or `1`).
  #[inline]
  pub const fn as_code(self) -> i16 {
    match self {
      Self::Hidden => -1,
      Self::Sell => 0,
      Self::Buy => 1,
    }
  }
}

impl TryFrom<i16> for RfqDirection {
  type Error = ParseEnumError;

  #[inline]
  fn try_from(value: i16) -> Result<Self, Self::Error> {
    match value {
      -1 => Ok(Self::Hidden),
      0 => Ok(Self::Sell),
      1 => Ok(Self::Buy),
      _ => Err(ParseEnumError::new("RfqDirection")),
    }
  }
}

#[cfg(feature = "serde")]
impl_int_enum_serde!(RfqDirection, i16, "an RFQ direction (-1, 0, or 1)");

/// Order type on Lighter (`type` string on REST/WS `Order`, plus numeric `tx_info` conversion).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "kebab-case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum OrderType {
  /// Limit order (`"limit"`, tx code `0`).
  Limit,
  /// Market order (`"market"`, tx code `1`).
  Market,
  /// Stop-loss market order (`"stop-loss"`, tx code `2`).
  StopLoss,
  /// Stop-loss limit order (`"stop-loss-limit"`, tx code `3`).
  StopLossLimit,
  /// Take-profit market order (`"take-profit"`, tx code `4`).
  TakeProfit,
  /// Take-profit limit order (`"take-profit-limit"`, tx code `5`).
  TakeProfitLimit,
  /// TWAP parent order (`"twap"`, tx code `6`).
  Twap,
  /// Internal TWAP child slice (`"twap-sub"`, tx code `7`).
  TwapSub,
  /// Internal liquidation order (`"liquidation"`, tx code `8`).
  Liquidation,
}

impl OrderType {
  /// Returns the numeric code used inside signed `L2CreateOrder` transactions (`0..=8`).
  #[inline]
  pub const fn as_tx_code(self) -> u8 {
    match self {
      Self::Limit => 0,
      Self::Market => 1,
      Self::StopLoss => 2,
      Self::StopLossLimit => 3,
      Self::TakeProfit => 4,
      Self::TakeProfitLimit => 5,
      Self::Twap => 6,
      Self::TwapSub => 7,
      Self::Liquidation => 8,
    }
  }

  /// Decodes a signed `L2CreateOrder` numeric order type (`0..=8`).
  #[inline]
  pub const fn from_tx_code(code: u8) -> Result<Self, ParseEnumError> {
    match code {
      0 => Ok(Self::Limit),
      1 => Ok(Self::Market),
      2 => Ok(Self::StopLoss),
      3 => Ok(Self::StopLossLimit),
      4 => Ok(Self::TakeProfit),
      5 => Ok(Self::TakeProfitLimit),
      6 => Ok(Self::Twap),
      7 => Ok(Self::TwapSub),
      8 => Ok(Self::Liquidation),
      _ => Err(ParseEnumError::new("OrderType")),
    }
  }
}

impl FromStr for OrderType {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "limit" => Ok(Self::Limit),
      "market" => Ok(Self::Market),
      "stop-loss" => Ok(Self::StopLoss),
      "stop-loss-limit" => Ok(Self::StopLossLimit),
      "take-profit" => Ok(Self::TakeProfit),
      "take-profit-limit" => Ok(Self::TakeProfitLimit),
      "twap" => Ok(Self::Twap),
      "twap-sub" => Ok(Self::TwapSub),
      "liquidation" => Ok(Self::Liquidation),
      _ => Err(ParseEnumError::new("OrderType")),
    }
  }
}

/// Order time-in-force (`time_in_force` string on REST/WS `Order`, plus numeric tx code).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TimeInForce {
  /// Immediate-or-Cancel (`"immediate-or-cancel"`, tx code `0`).
  #[view(str = "immediate-or-cancel")]
  #[cfg_attr(feature = "serde", serde(rename = "immediate-or-cancel"))]
  ImmediateOrCancel,
  /// Good-Till-Time (`"good-till-time"`, tx code `1`).
  #[view(str = "good-till-time")]
  #[cfg_attr(feature = "serde", serde(rename = "good-till-time"))]
  GoodTillTime,
  /// Post-Only maker limit (`"post-only"`, tx code `2`).
  #[view(str = "post-only")]
  #[cfg_attr(feature = "serde", serde(rename = "post-only"))]
  PostOnly,
  /// Unknown time-in-force reported by the API (`"Unknown"`).
  #[view(str = "Unknown")]
  #[cfg_attr(feature = "serde", serde(rename = "Unknown"))]
  Unknown,
}

impl TimeInForce {
  /// Returns the numeric code used inside signed `L2CreateOrder` transactions (`0..=2`), or `None` for `Unknown`.
  #[inline]
  pub const fn as_tx_code(self) -> Option<u8> {
    match self {
      Self::ImmediateOrCancel => Some(0),
      Self::GoodTillTime => Some(1),
      Self::PostOnly => Some(2),
      Self::Unknown => None,
    }
  }

  /// Decodes a signed `L2CreateOrder` numeric time-in-force (`0..=2`).
  #[inline]
  pub const fn from_tx_code(code: u8) -> Result<Self, ParseEnumError> {
    match code {
      0 => Ok(Self::ImmediateOrCancel),
      1 => Ok(Self::GoodTillTime),
      2 => Ok(Self::PostOnly),
      _ => Err(ParseEnumError::new("TimeInForce")),
    }
  }
}

/// Lifecycle status of an order (`status` on REST/WS `Order`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "kebab-case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum OrderStatus {
  /// Order registered and in progress (`"in-progress"`).
  InProgress,
  /// Conditional order pending trigger (`"pending"`).
  Pending,
  /// Resting active limit order (`"open"`).
  Open,
  /// Completely filled (`"filled"`).
  Filled,
  /// Canceled by user (`"canceled"`).
  Canceled,
  /// Canceled because post-only order would have crossed (`"canceled-post-only"`).
  CanceledPostOnly,
  /// Canceled by reduce-only constraint (`"canceled-reduce-only"`).
  CanceledReduceOnly,
  /// Canceled because position is not allowed (`"canceled-position-not-allowed"`).
  CanceledPositionNotAllowed,
  /// Canceled due to insufficient margin (`"canceled-margin-not-allowed"`).
  CanceledMarginNotAllowed,
  /// Canceled due to excessive slippage (`"canceled-too-much-slippage"`).
  CanceledTooMuchSlippage,
  /// Canceled due to insufficient liquidity (`"canceled-not-enough-liquidity"`).
  CanceledNotEnoughLiquidity,
  /// Canceled by self-trade prevention (`"canceled-self-trade"`).
  CanceledSelfTrade,
  /// Canceled due to expiry (`"canceled-expired"`).
  CanceledExpired,
  /// Canceled by an OCO sibling fill (`"canceled-oco"`).
  CanceledOco,
  /// Canceled as a child of a canceled grouped order (`"canceled-child"`).
  CanceledChild,
  /// Canceled due to account liquidation (`"canceled-liquidation"`).
  CanceledLiquidation,
  /// Canceled due to invalid spot balance (`"canceled-invalid-balance"`).
  CanceledInvalidBalance,
}

/// Conditional trigger state of an order (`trigger_status`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "kebab-case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum TriggerStatus {
  /// Not a conditional order (`"na"`).
  Na,
  /// Ready to trigger (`"ready"`).
  Ready,
  /// Triggered by mark price (`"mark-price"`).
  MarkPrice,
  /// Triggered on TWAP schedule (`"twap"`).
  Twap,
  /// Triggered by parent order fill (`"parent-order"`).
  ParentOrder,
}

/// Market product category used in order-book metadata (`market_type`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum MarketType {
  /// Perpetual futures market (`"perp"`).
  Perp,
  /// Spot market (`"spot"`).
  Spot,
  /// Binary options market (`"binary_options"`).
  BinaryOptions,
}

/// Market product category used in `Order` and `Trade` payloads (`market_kind`).
///
/// Differs from [`MarketType`] on the wire: `"perps"` / `"spot"` / `"bo"`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum MarketKind {
  /// Perpetual futures market (`"perps"`).
  Perps,
  /// Spot market (`"spot"`).
  Spot,
  /// Binary options market (`"bo"`).
  Bo,
}

/// Lifecycle status of a market (`status` on `OrderBook` and details).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "kebab-case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum MarketStatus {
  /// Market is inactive or delisted (`"inactive"`).
  Inactive,
  /// Market is open for trading (`"active"`).
  Active,
  /// Binary-options market waiting for settlement (`"waiting-for-settlement"`).
  WaitingForSettlement,
  /// Binary-options market currently settling (`"in-settlement"`).
  InSettlement,
  /// Binary-options market settled (`"settled"`).
  Settled,
}

/// Multi-asset collateral margin eligibility (`margin_mode` string on `Asset` and `AccountAsset`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum AssetMarginMode {
  /// Not usable as margin (`"disabled"`).
  Disabled,
  /// Usable as multi-asset margin (`"enabled"`).
  Enabled,
  /// Index-priced only (`"priced_only"`).
  PricedOnly,
}

/// Trade execution kind (`type` on `Trade`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "kebab-case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum TradeType {
  /// Regular CLOB fill (`"trade"`).
  Trade,
  /// Liquidation execution (`"liquidation"`).
  Liquidation,
  /// Auto-deleverage execution (`"deleverage"`).
  Deleverage,
  /// Binary-options settlement record (`"market-settlement"`).
  MarketSettlement,
}

/// Funding payment / position side (`direction` on `Funding`, `position_side` on `PositionFunding`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum FundingDirection {
  /// Long side (`"long"`).
  Long,
  /// Short side (`"short"`).
  Short,
}

/// Candlestick and funding interval resolution.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum CandleResolution {
  /// 1 minute (`"1m"`).
  #[view(str = "1m")]
  #[cfg_attr(feature = "serde", serde(rename = "1m"))]
  OneMinute,
  /// 5 minutes (`"5m"`).
  #[view(str = "5m")]
  #[cfg_attr(feature = "serde", serde(rename = "5m"))]
  FiveMinutes,
  /// 15 minutes (`"15m"`).
  #[view(str = "15m")]
  #[cfg_attr(feature = "serde", serde(rename = "15m"))]
  FifteenMinutes,
  /// 30 minutes (`"30m"`).
  #[view(str = "30m")]
  #[cfg_attr(feature = "serde", serde(rename = "30m"))]
  ThirtyMinutes,
  /// 1 hour (`"1h"`).
  #[view(str = "1h")]
  #[cfg_attr(feature = "serde", serde(rename = "1h"))]
  OneHour,
  /// 4 hours (`"4h"`).
  #[view(str = "4h")]
  #[cfg_attr(feature = "serde", serde(rename = "4h"))]
  FourHours,
  /// 12 hours (`"12h"`).
  #[view(str = "12h")]
  #[cfg_attr(feature = "serde", serde(rename = "12h"))]
  TwelveHours,
  /// 1 day (`"1d"`).
  #[view(str = "1d")]
  #[cfg_attr(feature = "serde", serde(rename = "1d"))]
  OneDay,
  /// 1 week (`"1w"`).
  #[view(str = "1w")]
  #[cfg_attr(feature = "serde", serde(rename = "1w"))]
  OneWeek,
}

impl FromStr for CandleResolution {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "1m" => Ok(Self::OneMinute),
      "5m" => Ok(Self::FiveMinutes),
      "15m" => Ok(Self::FifteenMinutes),
      "30m" => Ok(Self::ThirtyMinutes),
      "1h" => Ok(Self::OneHour),
      "4h" => Ok(Self::FourHours),
      "12h" => Ok(Self::TwelveHours),
      "1d" => Ok(Self::OneDay),
      "1w" => Ok(Self::OneWeek),
      _ => Err(ParseEnumError::new("CandleResolution")),
    }
  }
}

/// Deposit history item status (`deposit/history`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum DepositStatus {
  /// Deposit failed (`"failed"`).
  Failed,
  /// Deposit pending (`"pending"`).
  Pending,
  /// Deposit completed (`"completed"`).
  Completed,
  /// Deposit claimable (`"claimable"`).
  Claimable,
}

/// Withdrawal history item status (`withdraw/history`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum WithdrawStatus {
  /// Withdrawal failed (`"failed"`).
  Failed,
  /// Withdrawal pending (`"pending"`).
  Pending,
  /// Withdrawal ready to claim on L1 (`"claimable"`).
  Claimable,
  /// Fast withdrawal refunded (`"refunded"`).
  Refunded,
  /// Withdrawal completed (`"completed"`).
  Completed,
}

/// Withdrawal settlement path (`withdraw/history`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum WithdrawType {
  /// Standard ZK-verified L1 withdrawal (`"secure"`).
  Secure,
  /// Fast-bridge withdrawal (`"fast"`).
  Fast,
}

/// Route name used in transfer history items (`from_route`, `to_route`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum TransferRoute {
  /// Spot balance route (`"spot"`).
  Spot,
  /// Perpetual margin route (`"perps"`).
  Perps,
}

/// Liquidation event kind (`type` on `Liquidation`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum LiquidationType {
  /// Partial liquidation (`"partial"`).
  Partial,
  /// Auto-deleverage (`"deleverage"`).
  Deleverage,
}

/// L1 rollup proof batch lifecycle status reported by the Explorer API.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum BatchStatus {
  /// Batch data committed on L1 (`"committed"`).
  Committed,
  /// ZK proof verified on L1 (`"verified"`).
  Verified,
  /// Batch finalized/executed on L1 (`"executed"`).
  Executed,
  /// Batch verified with no L1 state exits to execute (`"nothing_to_execute"`).
  NothingToExecute,
}

/// RFQ lifecycle status (`status` on `RfqEntry`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum RfqStatus {
  /// Open for quotes (`"opened"`).
  Opened,
  /// Order created from quote (`"order_created"`).
  OrderCreated,
  /// Closed (`"closed"`).
  Closed,
}

/// RFQ market-maker response status (`status` on `RfqResponseEntry`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum RfqResponseStatus {
  /// Market maker acknowledged the RFQ (`"acknowledged"`).
  Acknowledged,
  /// Liquidity provided (`"liquidity_provided"`).
  LiquidityProvided,
  /// Market maker declined (`"not_interested"`).
  NotInterested,
}

/// Volume quota purchase credit status (`status` on `RespBuyVolumeQuota`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum VolumeQuotaPurchaseStatus {
  /// Quota has been added to the target L1 address (`"credited"`).
  Credited,
  /// Transfer has not yet executed within the synchronous wait window (`"pending"`).
  Pending,
}

/// PnL leaderboard time window (`time_window` query parameter on `GET /api/v1/pnlLeaderboard`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum LeaderboardTimeWindow {
  /// Rolling 24-hour window (`"24h"`).
  #[view(str = "24h")]
  #[cfg_attr(feature = "serde", serde(rename = "24h"))]
  TwentyFourHours,
  /// Rolling 7-day window (`"7d"`).
  #[view(str = "7d")]
  #[cfg_attr(feature = "serde", serde(rename = "7d"))]
  SevenDays,
  /// Rolling 30-day window (`"30d"`).
  #[view(str = "30d")]
  #[cfg_attr(feature = "serde", serde(rename = "30d"))]
  ThirtyDays,
  /// All-time window (`"all"`).
  #[default]
  #[view(str = "all")]
  #[cfg_attr(feature = "serde", serde(rename = "all"))]
  All,
}

impl FromStr for LeaderboardTimeWindow {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "24h" => Ok(Self::TwentyFourHours),
      "7d" => Ok(Self::SevenDays),
      "30d" => Ok(Self::ThirtyDays),
      "all" => Ok(Self::All),
      _ => Err(ParseEnumError::new("LeaderboardTimeWindow")),
    }
  }
}

/// Sort metric for `GET /api/v1/pnlLeaderboard` (`sort_by` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum PnlLeaderboardSortBy {
  /// Sort by realized/unrealized PnL (`"pnl"`).
  #[default]
  Pnl,
  /// Sort by return on investment (`"roi"`).
  Roi,
  /// Sort by trading volume (`"volume"`).
  Volume,
  /// Sort by account value (`"account_value"`).
  AccountValue,
  /// Sort by profitable streak (`"streak"`).
  Streak,
}

/// Execution role of an account on a fill (`role` on `AggregatedTrade` and `aggregatedTrades`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum TradeRole {
  /// Resting maker order (`"maker"`).
  Maker,
  /// Crossing taker order (`"taker"`).
  Taker,
}

/// Role filter accepting `"all"`, `"maker"`, or `"taker"` (`export` and `trades` queries).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum TradeRoleFilter {
  /// Both maker and taker fills (`"all"`).
  #[default]
  All,
  /// Maker fills only (`"maker"`).
  Maker,
  /// Taker fills only (`"taker"`).
  Taker,
}

/// Fill kind returned inside `GET /api/v1/accountOrderFills` (`type` on `OrderFill`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "kebab-case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum OrderFillType {
  /// Filled user order (`"order"`).
  Order,
  /// Auto-deleverage fill (`"deleverage"`).
  Deleverage,
  /// Binary-options market settlement fill (`"market-settlement"`).
  MarketSettlement,
}

/// Market category token accepted in `GET /api/v1/aggregatedTrades` (`market_type` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum MarketFilterKind {
  /// Perpetual futures markets (`"perp"`).
  Perp,
  /// Spot markets (`"spot"`).
  Spot,
  /// Binary-options markets (`"bo"`).
  Bo,
}

/// Record category requested from `GET /api/v1/export` (`type` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum ExportRecordType {
  /// Funding payment history (`"funding"`).
  Funding,
  /// Trade fill history (`"trade"`).
  Trade,
}

/// Side filter accepting `"all"`, `"long"`, or `"short"` (`export` and `positionFunding` queries).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum ExportSideFilter {
  /// Both long and short sides (`"all"`).
  #[default]
  All,
  /// Long side only (`"long"`).
  Long,
  /// Short side only (`"short"`).
  Short,
}

/// Trade type filter accepting `"all"` or a specific [`TradeType`] (`export` and `trades` queries).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "kebab-case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum ExportTradeTypeFilter {
  /// All trade execution types (`"all"`).
  #[default]
  All,
  /// Regular CLOB fill (`"trade"`).
  Trade,
  /// Liquidation execution (`"liquidation"`).
  Liquidation,
  /// Auto-deleverage execution (`"deleverage"`).
  Deleverage,
  /// Binary-options settlement record (`"market-settlement"`).
  MarketSettlement,
}

/// CCTP bridge deposit progress status (`status` on `Deposit` from `GET /api/v1/deposit/latest`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum BridgeDepositStatus {
  /// Bridge deposit is in progress (`"pending"`).
  Pending,
  /// Bridge deposit has completed (`"completed"`).
  Completed,
}

/// CCTP bridge deposit stage (`step` on `Deposit` from `GET /api/v1/deposit/latest`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum BridgeDepositStep {
  /// Stage `0`: waiting for deposit (`"0"`).
  #[view(str = "0")]
  #[cfg_attr(feature = "serde", serde(rename = "0"))]
  WaitingForDeposit,
  /// Stage `1`: deposited (`"1"`).
  #[view(str = "1")]
  #[cfg_attr(feature = "serde", serde(rename = "1"))]
  Deposited,
  /// Stage `2`: CCTP burn initiated (`"2"`).
  #[view(str = "2")]
  #[cfg_attr(feature = "serde", serde(rename = "2"))]
  CctpBurnInitiated,
  /// Stage `4`: fast bridge initiated (`"4"`).
  #[view(str = "4")]
  #[cfg_attr(feature = "serde", serde(rename = "4"))]
  FastBridgeInitiated,
  /// Stage `5`: fast bridge completed (`"5"`).
  #[view(str = "5")]
  #[cfg_attr(feature = "serde", serde(rename = "5"))]
  FastBridgeCompleted,
  /// Stage `6`: attestation ready (`"6"`).
  #[view(str = "6")]
  #[cfg_attr(feature = "serde", serde(rename = "6"))]
  AttestationReady,
  /// Stage `7`: claim initiated (`"7"`).
  #[view(str = "7")]
  #[cfg_attr(feature = "serde", serde(rename = "7"))]
  ClaimInitiated,
  /// Stage `8`: claim completed (`"8"`).
  #[view(str = "8")]
  #[cfg_attr(feature = "serde", serde(rename = "8"))]
  ClaimCompleted,
  /// Stage `9`: bridge completed (`"9"`).
  #[view(str = "9")]
  #[cfg_attr(feature = "serde", serde(rename = "9"))]
  BridgeCompleted,
}

impl FromStr for BridgeDepositStep {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "0" => Ok(Self::WaitingForDeposit),
      "1" => Ok(Self::Deposited),
      "2" => Ok(Self::CctpBurnInitiated),
      "4" => Ok(Self::FastBridgeInitiated),
      "5" => Ok(Self::FastBridgeCompleted),
      "6" => Ok(Self::AttestationReady),
      "7" => Ok(Self::ClaimInitiated),
      "8" => Ok(Self::ClaimCompleted),
      "9" => Ok(Self::BridgeCompleted),
      _ => Err(ParseEnumError::new("BridgeDepositStep")),
    }
  }
}

/// LIT fee-credit lease lifecycle status (`status` on `LeaseEntry` from `GET /api/v1/leases`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum LeaseStatus {
  /// Waiting for the lease fee payment (`"waiting_fee"`).
  WaitingFee,
  /// Lease is currently active (`"leased"`).
  Leased,
  /// Lease duration has elapsed (`"expired"`).
  Expired,
  /// Lease was canceled (`"canceled"`).
  Canceled,
}

/// Reporting period for `GET /api/v1/exchangeMetrics` (`period` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ExchangeMetricPeriod {
  /// Trailing hour (`"h"`, supported for `tps`).
  #[view(str = "h")]
  #[cfg_attr(feature = "serde", serde(rename = "h"))]
  Hour,
  /// Trailing day (`"d"`, supported for `tps`).
  #[view(str = "d")]
  #[cfg_attr(feature = "serde", serde(rename = "d"))]
  Day,
  /// Trailing week (`"w"`).
  #[view(str = "w")]
  #[cfg_attr(feature = "serde", serde(rename = "w"))]
  Week,
  /// Trailing month (`"m"`).
  #[view(str = "m")]
  #[cfg_attr(feature = "serde", serde(rename = "m"))]
  Month,
  /// Trailing quarter (`"q"`).
  #[view(str = "q")]
  #[cfg_attr(feature = "serde", serde(rename = "q"))]
  Quarter,
  /// Trailing year (`"y"`).
  #[view(str = "y")]
  #[cfg_attr(feature = "serde", serde(rename = "y"))]
  Year,
  /// All-time history (`"all"`).
  #[view(str = "all")]
  #[cfg_attr(feature = "serde", serde(rename = "all"))]
  All,
}

impl FromStr for ExchangeMetricPeriod {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "h" => Ok(Self::Hour),
      "d" => Ok(Self::Day),
      "w" => Ok(Self::Week),
      "m" => Ok(Self::Month),
      "q" => Ok(Self::Quarter),
      "y" => Ok(Self::Year),
      "all" => Ok(Self::All),
      _ => Err(ParseEnumError::new("ExchangeMetricPeriod")),
    }
  }
}

/// Metric series selector for `GET /api/v1/exchangeMetrics` (`kind` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ExchangeMetricKind {
  /// Trading volume (`"volume"`).
  Volume,
  /// Maker fees collected (`"maker_fee"`).
  MakerFee,
  /// Taker fees collected (`"taker_fee"`).
  TakerFee,
  /// Liquidation fees collected (`"liquidation_fee"`).
  LiquidationFee,
  /// Number of trades executed (`"trade_count"`).
  TradeCount,
  /// Number of liquidations (`"liquidation_count"`).
  LiquidationCount,
  /// Liquidation trading volume (`"liquidation_volume"`).
  LiquidationVolume,
  /// Deposit inflows (`"inflow"`).
  Inflow,
  /// Withdrawal outflows (`"outflow"`).
  Outflow,
  /// Transfer fees collected (`"transfer_fee"`).
  TransferFee,
  /// Withdrawal fees collected (`"withdraw_fee"`).
  WithdrawFee,
  /// Aggregate open interest (`"open_interest"`).
  OpenInterest,
  /// Total registered accounts (`"account_count"`).
  AccountCount,
  /// Active accounts count (`"active_account_count"`).
  ActiveAccountCount,
  /// Transactions per second (`"tps"`).
  Tps,
  /// Buyback amount (`"buyback"`).
  Buyback,
  /// Buyback USDC value (`"buyback_usdc"`).
  BuybackUsdc,
  /// Integrator-attributed maker fees (`"attribution_maker_fee"`).
  AttributionMakerFee,
  /// Integrator-attributed taker fees (`"attribution_taker_fee"`).
  AttributionTakerFee,
}

/// Filter selector for `GET /api/v1/exchangeMetrics` (`filter` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ExchangeMetricFilter {
  /// Restrict trade-related metrics to a single market symbol (`"byMarket"`).
  #[view(str = "byMarket")]
  #[cfg_attr(feature = "serde", serde(rename = "byMarket"))]
  ByMarket,
}

/// Reporting period for `GET /api/v1/executeStats` (`period` parameter and response field).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ExecuteStatsPeriod {
  /// Trailing day (`"d"`).
  #[view(str = "d")]
  #[cfg_attr(feature = "serde", serde(rename = "d"))]
  Day,
  /// Trailing week (`"w"`).
  #[view(str = "w")]
  #[cfg_attr(feature = "serde", serde(rename = "w"))]
  Week,
  /// Trailing month (`"m"`).
  #[view(str = "m")]
  #[cfg_attr(feature = "serde", serde(rename = "m"))]
  Month,
  /// Trailing quarter (`"q"`).
  #[view(str = "q")]
  #[cfg_attr(feature = "serde", serde(rename = "q"))]
  Quarter,
  /// Trailing year (`"y"`).
  #[view(str = "y")]
  #[cfg_attr(feature = "serde", serde(rename = "y"))]
  Year,
  /// All-time history (`"all"`).
  #[view(str = "all")]
  #[cfg_attr(feature = "serde", serde(rename = "all"))]
  All,
}

impl FromStr for ExecuteStatsPeriod {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "d" => Ok(Self::Day),
      "w" => Ok(Self::Week),
      "m" => Ok(Self::Month),
      "q" => Ok(Self::Quarter),
      "y" => Ok(Self::Year),
      "all" => Ok(Self::All),
      _ => Err(ParseEnumError::new("ExecuteStatsPeriod")),
    }
  }
}

/// Rolling window period for `GET /api/v2/partnerStats` (`period` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PartnerStatsPeriod {
  /// Rolling 7-day window (`"7d"`).
  #[view(str = "7d")]
  #[cfg_attr(feature = "serde", serde(rename = "7d"))]
  SevenDays,
  /// Rolling 30-day window (`"30d"`).
  #[view(str = "30d")]
  #[cfg_attr(feature = "serde", serde(rename = "30d"))]
  ThirtyDays,
}

impl FromStr for PartnerStatsPeriod {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "7d" => Ok(Self::SevenDays),
      "30d" => Ok(Self::ThirtyDays),
      _ => Err(ParseEnumError::new("PartnerStatsPeriod")),
    }
  }
}

/// Token logo image file extension (`logo_extension` on `Token` from `GET /api/v1/tokenlist`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum TokenLogoExtension {
  /// Vector SVG asset (`"svg"`).
  Svg,
  /// Raster PNG asset (`"png"`).
  Png,
}

/// Token market category (`market` on `Token` from `GET /api/v1/tokenlist`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TokenMarketKind {
  /// Spot market token (`"SPOT"`).
  #[view(str = "SPOT")]
  #[cfg_attr(feature = "serde", serde(rename = "SPOT"))]
  Spot,
  /// Perpetual futures market token (`"PERPS"`).
  #[view(str = "PERPS")]
  #[cfg_attr(feature = "serde", serde(rename = "PERPS"))]
  Perps,
}

/// Token asset class (`asset_type` on `Token` from `GET /api/v1/tokenlist`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TokenAssetType {
  /// Crypto-native asset (`"CRYPTO"`).
  #[view(str = "CRYPTO")]
  #[cfg_attr(feature = "serde", serde(rename = "CRYPTO"))]
  Crypto,
  /// Real-world asset (`"RWA"`).
  #[view(str = "RWA")]
  #[cfg_attr(feature = "serde", serde(rename = "RWA"))]
  Rwa,
}

/// Notification category (`kind` on `Notification` and `GET /api/v1/notification/history`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum NotificationKind {
  /// Position liquidation notice (`"liquidation"`).
  Liquidation,
  /// Auto-deleveraging notice (`"deleverage"`).
  Deleverage,
  /// Exchange announcement notice (`"announcement"`).
  Announcement,
  /// Deposit, withdrawal, or transfer cash-flow notice (`"cash_flow"`).
  CashFlow,
  /// Triggered price alert notice (`"price_alert"`).
  PriceAlert,
}

/// Points leaderboard category (`type` query parameter on `GET /api/v1/leaderboard`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum PointsLeaderboardType {
  /// Weekly points leaderboard (`"weekly"`).
  Weekly,
  /// All-time points leaderboard (`"all"`).
  All,
  /// Competition leaderboard (`"competition"`).
  Competition,
}

/// Binary-options event recurrence category (`event_kind` on `EventDetail` and event endpoints).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum EventKind {
  /// Single non-repeating event (`"one_off"`).
  #[default]
  OneOff,
  /// Repeating series event (`"recurrent"`).
  Recurrent,
}

impl FromStr for EventKind {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "one_off" => Ok(Self::OneOff),
      "recurrent" => Ok(Self::Recurrent),
      _ => Err(ParseEnumError::new("EventKind")),
    }
  }
}

/// Sort field for `GET /api/v1/events` (`sort` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum EventSortBy {
  /// Sort by event identifier (`"id"`).
  #[default]
  Id,
  /// Sort by event observation start timestamp (`"start_at"`).
  StartAt,
}

impl FromStr for EventSortBy {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "id" => Ok(Self::Id),
      "start_at" => Ok(Self::StartAt),
      _ => Err(ParseEnumError::new("EventSortBy")),
    }
  }
}

/// Candlestick interval for `GET /api/v1/upDownCandles` and `UpDownCandle` (`"1s"` or `"30s"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum UpDownCandleResolution {
  /// 1-second resolution (exact price observations, `"1s"`).
  #[default]
  #[view(str = "1s")]
  #[cfg_attr(feature = "serde", serde(rename = "1s"))]
  OneSecond,
  /// 30-second OHLC aggregation (`"30s"`).
  #[view(str = "30s")]
  #[cfg_attr(feature = "serde", serde(rename = "30s"))]
  ThirtySeconds,
}

impl FromStr for UpDownCandleResolution {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "1s" => Ok(Self::OneSecond),
      "30s" => Ok(Self::ThirtySeconds),
      _ => Err(ParseEnumError::new("UpDownCandleResolution")),
    }
  }
}

/// Target RFQ status accepted by `POST /api/v1/rfq/update` (`"order_created"` or `"closed"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum RfqUpdateStatus {
  /// Transition RFQ after creating a matching order (`"order_created"`).
  OrderCreated,
  /// Close the RFQ (`"closed"`).
  Closed,
}

impl From<RfqUpdateStatus> for RfqStatus {
  #[inline]
  fn from(value: RfqUpdateStatus) -> Self {
    match value {
      RfqUpdateStatus::OrderCreated => Self::OrderCreated,
      RfqUpdateStatus::Closed => Self::Closed,
    }
  }
}

impl FromStr for RfqUpdateStatus {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "order_created" => Ok(Self::OrderCreated),
      "closed" => Ok(Self::Closed),
      _ => Err(ParseEnumError::new("RfqUpdateStatus")),
    }
  }
}

/// Source used to render a wallet's public display name in guild profiles (`PublicProfile`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum DisplayNameSource {
  /// Display raw L1 Ethereum address (`"address"`).
  Address,
  /// Display custom Lighter username (`"username"`).
  Username,
  /// Display ENS name (`"ens"`).
  Ens,
  /// Display linked X handle (`"x"`).
  X,
}

impl FromStr for DisplayNameSource {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "address" => Ok(Self::Address),
      "username" => Ok(Self::Username),
      "ens" => Ok(Self::Ens),
      "x" => Ok(Self::X),
      _ => Err(ParseEnumError::new("DisplayNameSource")),
    }
  }
}

/// Lifecycle status of a guild duel (`GuildDuel`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum GuildDuelStatus {
  /// Pending challenge or counteroffer awaiting acceptance (`"proposed"`).
  Proposed,
  /// Offer accepted and rosters locked; awaiting stake funding (`"accepted"`).
  Accepted,
  /// Both sides funded escrow; waiting for `start_time` (`"funded"`).
  Funded,
  /// Duel competition currently running (`"live"`).
  Live,
  /// Trading window ended; awaiting payout settlement (`"finished"`).
  Finished,
  /// Escrow settled and payouts confirmed (`"settled"`).
  Settled,
  /// Targeted offer declined by the receiving guild (`"declined"`).
  Declined,
  /// Duel cancelled before completion (`"cancelled"`).
  Cancelled,
  /// Offer expired without acceptance (`"expired"`).
  Expired,
  /// Duel voided and stakes refunded (`"voided"`).
  Voided,
}

impl FromStr for GuildDuelStatus {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "proposed" => Ok(Self::Proposed),
      "accepted" => Ok(Self::Accepted),
      "funded" => Ok(Self::Funded),
      "live" => Ok(Self::Live),
      "finished" => Ok(Self::Finished),
      "settled" => Ok(Self::Settled),
      "declined" => Ok(Self::Declined),
      "cancelled" => Ok(Self::Cancelled),
      "expired" => Ok(Self::Expired),
      "voided" => Ok(Self::Voided),
      _ => Err(ParseEnumError::new("GuildDuelStatus")),
    }
  }
}

/// Scoring metric for a guild duel (`GuildDuelOffer`, `GuildDuelTerms`, and
/// `POST /api/v1/guild/duel/challenge`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum GuildDuelMetric {
  /// Median member ROI (`"median_roi"`).
  MedianRoi,
  /// Aggregate guild ROI (`"guild_roi"`).
  GuildRoi,
  /// Total realized and unrealized PnL (`"pnl"`).
  Pnl,
  /// Total trading volume (`"volume"`).
  Volume,
  /// ROI weighted by square root of volume (`"roi_sqrt_volume"`).
  RoiSqrtVolume,
  /// PnL weighted by square root of capital (`"pnl_sqrt_capital"`).
  PnlSqrtCapital,
}

impl FromStr for GuildDuelMetric {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "median_roi" => Ok(Self::MedianRoi),
      "guild_roi" => Ok(Self::GuildRoi),
      "pnl" => Ok(Self::Pnl),
      "volume" => Ok(Self::Volume),
      "roi_sqrt_volume" => Ok(Self::RoiSqrtVolume),
      "pnl_sqrt_capital" => Ok(Self::PnlSqrtCapital),
      _ => Err(ParseEnumError::new("GuildDuelMetric")),
    }
  }
}

/// Status of a single guild duel offer (`GuildDuelOffer`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum GuildDuelOfferStatus {
  /// Offer awaiting response (`"pending"`).
  Pending,
  /// Offer accepted by the opposing guild (`"accepted"`).
  Accepted,
  /// Offer declined (`"declined"`).
  Declined,
  /// Offer replaced by a counteroffer (`"superseded"`).
  Superseded,
  /// Offer expired before acceptance (`"expired"`).
  Expired,
}

impl FromStr for GuildDuelOfferStatus {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "pending" => Ok(Self::Pending),
      "accepted" => Ok(Self::Accepted),
      "declined" => Ok(Self::Declined),
      "superseded" => Ok(Self::Superseded),
      "expired" => Ok(Self::Expired),
      _ => Err(ParseEnumError::new("GuildDuelOfferStatus")),
    }
  }
}

/// Settlement transfer category inside `GuildDuelPayout` (`"payout"` or `"refund"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum GuildDuelPayoutKind {
  /// Winnings payout (`"payout"`).
  Payout,
  /// Stake refund (`"refund"`).
  Refund,
}

impl FromStr for GuildDuelPayoutKind {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "payout" => Ok(Self::Payout),
      "refund" => Ok(Self::Refund),
      _ => Err(ParseEnumError::new("GuildDuelPayoutKind")),
    }
  }
}

/// Settlement transfer confirmation status inside `GuildDuelPayout` (`"pending"` or
/// `"confirmed"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum GuildDuelPayoutStatus {
  /// Payout transfer queued or in flight (`"pending"`).
  Pending,
  /// Payout transfer confirmed on L2 (`"confirmed"`).
  Confirmed,
}

impl FromStr for GuildDuelPayoutStatus {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "pending" => Ok(Self::Pending),
      "confirmed" => Ok(Self::Confirmed),
      _ => Err(ParseEnumError::new("GuildDuelPayoutStatus")),
    }
  }
}

/// Status filter accepted by `GET /api/v1/guild/duel/list`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum GuildDuelListStatus {
  /// Unexpired open challenges with pending offers (`"open"`).
  Open,
  /// Funded duels waiting to start (`"upcoming"`).
  Upcoming,
  /// Currently live duels (`"live"`).
  Live,
  /// Finished or settled duels (`"finished"`).
  Finished,
  /// All funded, live, finished, and settled duels (`"all"`, default).
  #[default]
  All,
}

impl FromStr for GuildDuelListStatus {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "open" => Ok(Self::Open),
      "upcoming" => Ok(Self::Upcoming),
      "live" => Ok(Self::Live),
      "finished" => Ok(Self::Finished),
      "all" => Ok(Self::All),
      _ => Err(ParseEnumError::new("GuildDuelListStatus")),
    }
  }
}

/// Status filter accepted by `GET /api/v1/guild/myDuels`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum MyGuildDuelsStatus {
  /// Proposals, accepted, and funded duels (`"active"`).
  Active,
  /// Currently live duels (`"live"`).
  Live,
  /// Finished, settled, declined, cancelled, expired, or voided duels (`"finished"`).
  Finished,
  /// All guild duels including proposals (`"all"`, default).
  #[default]
  All,
}

impl FromStr for MyGuildDuelsStatus {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "active" => Ok(Self::Active),
      "live" => Ok(Self::Live),
      "finished" => Ok(Self::Finished),
      "all" => Ok(Self::All),
      _ => Err(ParseEnumError::new("MyGuildDuelsStatus")),
    }
  }
}

impl fmt::Display for TxType {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.as_code())
  }
}

/// Position direction string reported by Explorer `GET /accounts/{param}/positions` (`"short"` or
/// `"long"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum PositionSide {
  /// Short position (`"short"`).
  Short,
  /// Long position (`"long"`).
  Long,
}

impl FromStr for PositionSide {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "short" => Ok(Self::Short),
      "long" => Ok(Self::Long),
      _ => Err(ParseEnumError::new("PositionSide")),
    }
  }
}

/// Result category tag returned by Explorer `GET /search`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "snake_case",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ExplorerSearchResultType {
  /// Account match carrying assets, positions, and recent account logs (`"account"`).
  Account,
  /// Rollup block match (`"block"`).
  Block,
  /// Rollup batch match (`"batch"`).
  Batch,
  /// Single transaction log match (`"log"`).
  Log,
}

impl FromStr for ExplorerSearchResultType {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "account" => Ok(Self::Account),
      "block" => Ok(Self::Block),
      "batch" => Ok(Self::Batch),
      "log" => Ok(Self::Log),
      _ => Err(ParseEnumError::new("ExplorerSearchResultType")),
    }
  }
}

/// Aggregation period accepted by Explorer `GET /stats/tx`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ExplorerStatsPeriod {
  /// Hourly aggregation (`"1h"`).
  #[default]
  #[view(str = "1h")]
  #[cfg_attr(feature = "serde", serde(rename = "1h"))]
  OneHour,
}

impl FromStr for ExplorerStatsPeriod {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "1h" => Ok(Self::OneHour),
      _ => Err(ParseEnumError::new("ExplorerStatsPeriod")),
    }
  }
}

/// Fee tier category filter accepted by `GET /api/v1/feeTiers` (`filter` query parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum FeeTierFilter {
  /// All available fee tiers (`"all"`, default).
  #[default]
  All,
  /// Binary-options volume and LIT staking fee tiers (`"bo"`).
  Bo,
  /// Perpetual futures fee tiers (`"perps"`).
  Perps,
  /// Spot market fee tiers (`"spot"`).
  Spot,
}

impl FromStr for FeeTierFilter {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "all" => Ok(Self::All),
      "bo" => Ok(Self::Bo),
      "perps" => Ok(Self::Perps),
      "spot" => Ok(Self::Spot),
      _ => Err(ParseEnumError::new("FeeTierFilter")),
    }
  }
}

/// Transfer history record filter accepted by `GET /api/v1/transfer/history` (`type` query
/// parameter).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TransferHistoryType {
  /// All transfer history types (`"all"`, default).
  #[default]
  #[view(str = "all")]
  #[cfg_attr(feature = "serde", serde(rename = "all"))]
  All,
  /// Internal L2 asset transfer (`"L2Transfer"`).
  #[view(str = "L2Transfer")]
  #[cfg_attr(feature = "serde", serde(rename = "L2Transfer"))]
  L2Transfer,
  /// Public pool share mint (`"L2MintShares"`).
  #[view(str = "L2MintShares")]
  #[cfg_attr(feature = "serde", serde(rename = "L2MintShares"))]
  L2MintShares,
  /// Public pool share burn (`"L2BurnShares"`).
  #[view(str = "L2BurnShares")]
  #[cfg_attr(feature = "serde", serde(rename = "L2BurnShares"))]
  L2BurnShares,
  /// Staking pool deposit (`"L2StakeAssets"`).
  #[view(str = "L2StakeAssets")]
  #[cfg_attr(feature = "serde", serde(rename = "L2StakeAssets"))]
  L2StakeAssets,
  /// Staking pool unstake (`"L2UnstakeAssets"`).
  #[view(str = "L2UnstakeAssets")]
  #[cfg_attr(feature = "serde", serde(rename = "L2UnstakeAssets"))]
  L2UnstakeAssets,
  /// Public pool creation (`"L2CreatePublicPool"`).
  #[view(str = "L2CreatePublicPool")]
  #[cfg_attr(feature = "serde", serde(rename = "L2CreatePublicPool"))]
  L2CreatePublicPool,
  /// Staking pool creation (`"L2CreateStakingPool"`).
  #[view(str = "L2CreateStakingPool")]
  #[cfg_attr(feature = "serde", serde(rename = "L2CreateStakingPool"))]
  L2CreateStakingPool,
  /// L1-initiated pool share burn (`"L1BurnShares"`).
  #[view(str = "L1BurnShares")]
  #[cfg_attr(feature = "serde", serde(rename = "L1BurnShares"))]
  L1BurnShares,
  /// L1-initiated unstake (`"L1UnstakeAssets"`).
  #[view(str = "L1UnstakeAssets")]
  #[cfg_attr(feature = "serde", serde(rename = "L1UnstakeAssets"))]
  L1UnstakeAssets,
  /// Referral program payout (`"ReferralProgramPayout"`).
  #[view(str = "ReferralProgramPayout")]
  #[cfg_attr(feature = "serde", serde(rename = "ReferralProgramPayout"))]
  ReferralProgramPayout,
}

impl FromStr for TransferHistoryType {
  type Err = ParseEnumError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "all" => Ok(Self::All),
      "L2Transfer" => Ok(Self::L2Transfer),
      "L2MintShares" => Ok(Self::L2MintShares),
      "L2BurnShares" => Ok(Self::L2BurnShares),
      "L2StakeAssets" => Ok(Self::L2StakeAssets),
      "L2UnstakeAssets" => Ok(Self::L2UnstakeAssets),
      "L2CreatePublicPool" => Ok(Self::L2CreatePublicPool),
      "L2CreateStakingPool" => Ok(Self::L2CreateStakingPool),
      "L1BurnShares" => Ok(Self::L1BurnShares),
      "L1UnstakeAssets" => Ok(Self::L1UnstakeAssets),
      "ReferralProgramPayout" => Ok(Self::ReferralProgramPayout),
      _ => Err(ParseEnumError::new("TransferHistoryType")),
    }
  }
}
