<div align="center">
<h1>lightercurl</h1>
</div>
<div align="center">

A Sans-I/O **Lighter API** client family for Rust — pure wire data models, transport-blind protocol & signing cores, pluggable HTTP/WebSocket drivers, and a CLI for Lighter's ZK rollup CLOB on Ethereum.

[<img alt="github" src="https://img.shields.io/badge/github-tidesift/lightercurl-8da0cb?style=for-the-badge&logo=Github" height="22">][Github-url]
[<img alt="Build" src="https://img.shields.io/github/actions/workflow/status/tidesift/lightercurl/ci.yml?logo=Github-Actions&style=for-the-badge" height="22">][CI-url]
[<img alt="codecov" src="https://img.shields.io/codecov/c/gh/tidesift/lightercurl?style=for-the-badge&logo=codecov" height="22">][codecov-url]

[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-lightercurl-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" height="20">][doc-url]
[<img alt="crates.io" src="https://img.shields.io/crates/v/lightercurl?style=for-the-badge&logo=rust" height="22">][crates-url]
<img alt="license" src="https://img.shields.io/badge/License-Apache%202.0/MIT-blue.svg?style=for-the-badge" height="22">

</div>

## Introduction

`lightercurl` splits Lighter's wire models and protocol logic from I/O, following a three-crate
Sans-I/O architecture:

| Crate | Role |
|-------|------|
| [`lightercurl`] | umbrella facade re-exporting `lightercurl-types` and `lightercurl-proto` alongside future HTTP/WebSocket drivers and CLI |
| [`lightercurl-proto`] | transport-blind Sans-I/O protocol core — endpoint resolution, REST & WebSocket codecs, per-API-key nonce state, rate-limit budgets, and pure-Rust Poseidon2-Goldilocks / secp256k1 ECDSA & ECgFp5 Schnorr signing |
| [`lightercurl-types`] | `no_std`-compatible pure wire data models and `serde` / `strict-serde` codecs for Lighter's REST (`/api/v1/*`, `/`, `/info`), Explorer, transaction, and WebSocket (`/stream`) APIs |

## Status

**Pre-release (`0.0.1`).** Initial workspace scaffold; Layer 0 wire data models, Sans-I/O protocol & signing, and transport clients are under active development.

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

See [LICENSE-APACHE](LICENSE-APACHE), [LICENSE-MIT](LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[`lightercurl`]: https://crates.io/crates/lightercurl
[`lightercurl-proto`]: https://crates.io/crates/lightercurl-proto
[`lightercurl-types`]: https://crates.io/crates/lightercurl-types
[Github-url]: https://github.com/tidesift/lightercurl/
[CI-url]: https://github.com/tidesift/lightercurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/lightercurl/
[doc-url]: https://docs.rs/lightercurl
[crates-url]: https://crates.io/crates/lightercurl
