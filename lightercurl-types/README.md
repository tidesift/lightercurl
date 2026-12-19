<div align="center">

<h1>lightercurl-types</h1>

[![GitHub][github-badge]][github-url]
[![Crates.io][crates-badge]][crates-url]
[![Docs.rs][docs-badge]][docs-url]
[![CI][ci-badge]][ci-url]
[![Coverage][codecov-badge]][codecov-url]
[![License][license-badge]](#license)

**Pure `no_std`-compatible wire data models and `serde` codecs for Lighter's APIs.**

Typed models for REST, Explorer, signed transactions, and WebSocket streams with zero HTTP transport, I/O runtime, or cryptographic dependencies.

</div>

---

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

## Disclaimer

This project is an independent, unofficial open-source SDK developed by the TideSift Authors. It is not affiliated with, endorsed by, sponsored by, or officially connected to Lighter or any of its affiliates. All product names, trademarks, and registered trademarks are the property of their respective owners.

This software is provided "as is" and "as available", without warranty of any kind, express or implied, including but not limited to warranties of merchantability, fitness for a particular purpose, accuracy, reliability, or uninterrupted operation.

Digital asset, perpetual futures, and derivatives trading involve substantial risk of loss and are not suitable for every user. You are solely responsible for your API credentials, private keys, trading strategies, order execution, risk management, and compliance with Lighter's terms of service and applicable laws and regulations in your jurisdiction. Test thoroughly on testnet (where available) or with small amounts before using real funds.

Nothing in this repository constitutes financial, investment, legal, or tax advice. To the maximum extent permitted by applicable law, the authors and contributors shall not be liable for any direct, indirect, incidental, special, consequential, or punitive damages, including trading losses, missed executions, liquidations, or loss of funds or data, arising out of or in connection with the use of or inability to use this software, even if advised of the possibility of such damages.

## License

`lightercurl-types` is under the terms of both the MIT license and the Apache License
(Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[github-badge]: https://img.shields.io/badge/github-tidesift%2Flightercurl-312E81?style=flat-square&logo=github&logoColor=A5B4FC&labelColor=0E0E17
[crates-badge]: https://img.shields.io/crates/v/lightercurl-types?style=flat-square&logo=rust&logoColor=A5B4FC&label=crates.io&labelColor=0E0E17&color=4F46E5
[docs-badge]: https://img.shields.io/docsrs/lightercurl-types?style=flat-square&logo=docsdotrs&logoColor=A5B4FC&label=docs.rs&labelColor=0E0E17&color=4338CA
[ci-badge]: https://img.shields.io/github/actions/workflow/status/tidesift/lightercurl/ci.yml?branch=main&style=flat-square&logo=githubactions&logoColor=A5B4FC&label=ci&labelColor=0E0E17
[codecov-badge]: https://img.shields.io/codecov/c/github/tidesift/lightercurl?style=flat-square&logo=codecov&logoColor=818CF8&label=coverage&labelColor=0E0E17
[license-badge]: https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-2E2A4A?style=flat-square&labelColor=0E0E17

[github-url]: https://github.com/tidesift/lightercurl
[crates-url]: https://crates.io/crates/lightercurl-types
[docs-url]: https://docs.rs/lightercurl-types
[ci-url]: https://github.com/tidesift/lightercurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/lightercurl
