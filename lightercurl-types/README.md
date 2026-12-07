<div align="center">
<h1>lightercurl-types</h1>
</div>
<div align="center">

Pure `no_std`-compatible wire data models and `serde` / `strict-serde` codecs for Lighter's REST, Explorer, transaction, and WebSocket APIs — zero HTTP transport, I/O runtime, or cryptographic dependencies.

</div>

## Modules

- `ids`: Strongly-typed protocol identifiers (`MarketId`, `AccountIndex`, `ApiKeyIndex`, `AssetId`, `OrderIndex`, `ClientOrderIndex`, `Nonce`, `BlockHeight`, `BatchNumber`, `TradeId`, `ChainId`) and protocol range constants (pure `core`).
- `enums`: Wire protocol enumerations and `ErrorCode` constants (`TxType`, `TxStatus`, `KeyType`, `MarginMode`, `OrderType`, `TimeInForce`, `OrderStatus`, `MarketType`, `MarketKind`, `CandleResolution`, etc., pure `core`).
- `error`: Parse/validation errors (pure `core`) and `ApiError` (`alloc` or `std`).
- `rest` (`alloc` or `std`): Wire models for Lighter REST and Explorer endpoints (`system`, `market`, `account`, `tx`, `explorer`).
- `ws` (`alloc` or `std`): WebSocket channel subscriptions (`Subscription`), outbound requests (`WsRequest`), and inbound server envelopes (`WsMessage`).

## Quick example

```rust
use core::str::FromStr;
use lightercurl_types::{
  Decimal,
  enums::{CandleResolution, OrderType},
  ids::{AccountIndex, ApiKeyIndex, MarketId},
};

let eth_perp = MarketId::try_new(0).unwrap();
let api_key = ApiKeyIndex::try_new(4).unwrap();
assert_eq!(eth_perp.get(), 0);
assert!(api_key.is_user_assignable());
assert!(AccountIndex::LLP.is_sub_account_or_pool());
assert_eq!(Decimal::from_str("1490.50").unwrap().scale(), 2);
assert_eq!(OrderType::Limit.as_tx_code(), 0);
assert_eq!(CandleResolution::OneMinute.as_str(), "1m");
```

## Feature flags

`std` is enabled by default. `std` and `alloc` are independent capability tiers; `serde` and `strict-serde` never imply a tier.

| Feature | Default | Enables |
|---------|:-------:|---------|
| `std` | yes | standard library support and `rest` / `ws` wire models |
| `alloc` | | heap-backed `rest` / `ws` wire models without `std` |
| `serde` | | `serde` `Serialize` / `Deserialize` implementations |
| `strict-serde` | | `serde` + rejects unknown fields and unknown `TxType` codes during deserialization |

## MSRV

MSRV: **1.95**.

## License

`lightercurl-types` is under the terms of both the MIT license and the Apache License
(Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.
