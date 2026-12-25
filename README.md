<div align="center">

<h1>lightercurl</h1>

[![GitHub][github-badge]][github-url]
[![Crates.io][crates-badge]][crates-url]
[![Docs.rs][docs-badge]][docs-url]
[![CI][ci-badge]][ci-url]
[![Coverage][codecov-badge]][codecov-url]
[![License][license-badge]](#license)

**A Sans-I/O Lighter API client family for Rust.**

Pure wire data models, transport-blind protocol & signing cores, pluggable HTTP/WebSocket drivers, and a CLI for Lighter's ZK rollup CLOB on Ethereum.

</div>

---

## Introduction

`lightercurl` splits Lighter's wire models and protocol logic from I/O, following a three-crate
Sans-I/O architecture:

| Crate | Role |
|-------|------|
| [`lightercurl`] | umbrella facade re-exporting `lightercurl-types` and `lightercurl-proto` alongside future HTTP/WebSocket drivers and CLI |
| [`lightercurl-proto`] | transport-blind Sans-I/O protocol core — endpoint resolution, REST & WebSocket codecs, per-API-key nonce state, rate-limit budgets, and pure-Rust Poseidon2-Goldilocks / secp256k1 ECDSA & ECgFp5 Schnorr signing |
| [`lightercurl-types`] | `no_std`-compatible pure wire data models and `serde` / `strict-serde` codecs for Lighter's REST (`/api/v1/*`, `/`, `/info`), Explorer, transaction, and WebSocket (`/stream`) APIs |

## Status

**Pre-release (`0.0.4`).** Layer 0 wire data models (`lightercurl-types`), Layer 1A Sans-I/O protocol core (`lightercurl-proto`), and Layer 2 HTTP/WebSocket transport clients (`lightercurl`) are available; pure-Rust signing and CLI are under active development.

## Quick example

`SyncHttpClient::execute` and `AsyncHttpClient::execute` return `http::Response<Op::Output>` on
success (call `.into_body()` for the decoded value while preserving status, version, and headers)
and `HttpClientError::Decode(FailedResponse<DecodeError>)` on failure so callers retain the full
`RawHttpResponse` (`Retry-After`, firewall headers such as `x-amzn-waf-action`, status, and raw
body).

Synchronous HTTP client (`ureq` + `serde` features):

```rust,no_run
#[cfg(all(feature = "std", feature = "ureq", feature = "serde"))]
fn sync_example() -> Result<(), Box<dyn std::error::Error>> {
  use lightercurl::{HttpClientError, UreqHttpClient, proto::http::system::GetStatus};

  let client = UreqHttpClient::mainnet();
  match client.execute(&GetStatus) {
    Ok(response) => {
      let status = response.status();
      let headers_len = response.headers().len();
      let body = response.into_body();
      println!("HTTP {status} ({headers_len} headers): {}", body.status());
    }
    Err(HttpClientError::Decode(failed)) => {
      let status = failed.response().status();
      let retry_after = failed.response().retry_after();
      let waf_action = failed
        .response()
        .headers()
        .get("x-amzn-waf-action")
        .and_then(|v| v.to_str().ok());
      eprintln!(
        "HTTP {status} (retry_after={retry_after:?}, waf={waf_action:?}): {}",
        failed.error()
      );
    }
    Err(err) => return Err(err.into()),
  }
  Ok(())
}
```

Asynchronous HTTP client (`reqwest` + `serde` features):

```rust,no_run
#[cfg(all(feature = "std", feature = "reqwest", feature = "serde"))]
async fn async_example() -> Result<(), Box<dyn std::error::Error>> {
  use lightercurl::{ReqwestHttpClient, proto::http::system::GetStatus};

  let client = ReqwestHttpClient::mainnet();
  let response = client.execute(&GetStatus).await?;
  let status = response.status();
  let body = response.into_body();
  println!("HTTP {status}: {}", body.status());
  Ok(())
}
```

### Rate-limit cooldowns

Lighter enforces two distinct cooldowns when rejecting traffic:

- **Firewall cooldown:** `60` seconds from the edge firewall (including HTTP `429`, `403` HTML
  blocks, AWS WAF `202` with `x-amzn-waf-action: challenge`, and `405` with
  `x-amzn-waf-action: captcha`).
- **API server cooldown:** `weight / (total weight / 60)` seconds from the API servers (inspect
  `failed.response().retry_after()` and `failed.error()` on `HttpClientError::Decode`).

## Feature flags

`std` is enabled by default. `std` and `alloc` are independent tiers; `serde` and `strict-serde` never imply a tier.

| Feature | Default | Enables |
|---------|:-------:|---------|
| `std` | yes | standard library integration across workspace crates |
| `alloc` | | heap-backed wire models in `no_std + alloc` environments |
| `serde` | | `serde` `Serialize` / `Deserialize` implementations |
| `strict-serde` | | `serde` + rejects unknown fields and unknown enum variants during deserialization |
| `transport` | | generic `SyncHttpClient`, `AsyncHttpClient`, `SyncWsClient`, `AsyncWsClient` backed by `tidecurl-transport` (requires `std`, plus `serde` for WebSocket sessions) |
| `ureq` | | `transport` + blocking `UreqHttpClient` (`ureq 3`) |
| `reqwest` | | `transport` + async `ReqwestHttpClient` (`reqwest 0.13`) |
| `tungstenite` | | `transport` + blocking `TungsteniteWsClient` (`tungstenite` + `rustls`) |
| `tokio-tungstenite` | | `transport` + async `TokioTungsteniteWsClient` (`tokio-tungstenite` + `rustls`) |

## MSRV

MSRV: **1.95**.

## Disclaimer

This project is an independent, unofficial open-source SDK developed by the TideSift Authors. It is not affiliated with, endorsed by, sponsored by, or officially connected to Lighter or any of its affiliates. All product names, trademarks, and registered trademarks are the property of their respective owners.

This software is provided "as is" and "as available", without warranty of any kind, express or implied, including but not limited to warranties of merchantability, fitness for a particular purpose, accuracy, reliability, or uninterrupted operation.

Digital asset, perpetual futures, and derivatives trading involve substantial risk of loss and are not suitable for every user. You are solely responsible for your API credentials, private keys, trading strategies, order execution, risk management, and compliance with Lighter's terms of service and applicable laws and regulations in your jurisdiction. Test thoroughly on testnet (where available) or with small amounts before using real funds.

Nothing in this repository constitutes financial, investment, legal, or tax advice. To the maximum extent permitted by applicable law, the authors and contributors shall not be liable for any direct, indirect, incidental, special, consequential, or punitive damages, including trading losses, missed executions, liquidations, or loss of funds or data, arising out of or in connection with the use of or inability to use this software, even if advised of the possibility of such damages.

## License

`lightercurl` is under the terms of both the MIT license and the Apache License
(Version 2.0).

See [LICENSE-APACHE](LICENSE-APACHE), [LICENSE-MIT](LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[`lightercurl`]: https://crates.io/crates/lightercurl
[`lightercurl-proto`]: https://crates.io/crates/lightercurl-proto
[`lightercurl-types`]: https://crates.io/crates/lightercurl-types
[github-badge]: https://img.shields.io/badge/github-tidesift%2Flightercurl-312E81?style=flat-square&logo=github&logoColor=A5B4FC&labelColor=0E0E17
[crates-badge]: https://img.shields.io/crates/v/lightercurl?style=flat-square&logo=rust&logoColor=A5B4FC&label=crates.io&labelColor=0E0E17&color=4F46E5
[docs-badge]: https://img.shields.io/docsrs/lightercurl?style=flat-square&logo=docsdotrs&logoColor=A5B4FC&label=docs.rs&labelColor=0E0E17&color=4338CA
[ci-badge]: https://img.shields.io/github/actions/workflow/status/tidesift/lightercurl/ci.yml?branch=main&style=flat-square&logo=githubactions&logoColor=A5B4FC&label=ci&labelColor=0E0E17
[codecov-badge]: https://img.shields.io/codecov/c/github/tidesift/lightercurl?style=flat-square&logo=codecov&logoColor=818CF8&label=coverage&labelColor=0E0E17
[license-badge]: https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-2E2A4A?style=flat-square&labelColor=0E0E17

[github-url]: https://github.com/tidesift/lightercurl
[crates-url]: https://crates.io/crates/lightercurl
[docs-url]: https://docs.rs/lightercurl
[ci-url]: https://github.com/tidesift/lightercurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/lightercurl
