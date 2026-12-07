<div align="center">
<h1>lightercurl</h1>
</div>
<div align="center">

A Sans-I/O **Lighter API** client family for Rust — pure wire data models, transport-blind protocol & signing cores, pluggable HTTP/WebSocket drivers, and a CLI for Lighter's ZK rollup CLOB on Ethereum.

</div>

## Overview

`lightercurl` is the umbrella facade re-exporting [`lightercurl-types`] (`types`) and
[`lightercurl-proto`] (`proto`).

## Feature flags

`std` is enabled by default. `std` and `alloc` are independent tiers; `serde` and `strict-serde` never imply a tier.

| Feature | Default | Enables |
|---------|:-------:|---------|
| `std` | yes | standard library integration across workspace crates |
| `alloc` | | heap-backed wire models in `no_std + alloc` environments |
| `serde` | | `serde` `Serialize` / `Deserialize` implementations |
| `strict-serde` | | `serde` + rejects unknown fields and unknown enum variants during deserialization |

## MSRV

MSRV: **1.95**.

## License

`lightercurl` is under the terms of both the MIT license and the Apache License
(Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[`lightercurl-proto`]: https://crates.io/crates/lightercurl-proto
[`lightercurl-types`]: https://crates.io/crates/lightercurl-types
