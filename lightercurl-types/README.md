<div align="center">
<h1>lightercurl-types</h1>
</div>
<div align="center">

Pure `no_std`-compatible wire data models and `serde` / `strict-serde` codecs for Lighter's REST, Explorer, transaction, and WebSocket APIs — zero HTTP transport, I/O runtime, or cryptographic dependencies.

</div>

## Feature flags

`std` is enabled by default. `std` and `alloc` are independent capability tiers; `serde` and `strict-serde` never imply a tier.

| Feature | Default | Enables |
|---------|:-------:|---------|
| `std` | yes | standard library support |
| `alloc` | | heap-backed wire models without `std` |
| `serde` | | `serde` `Serialize` / `Deserialize` implementations |
| `strict-serde` | | `serde` + rejects unknown fields and unknown enum variants during deserialization |

## MSRV

MSRV: **1.95**.

## License

`lightercurl-types` is under the terms of both the MIT license and the Apache License
(Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.
