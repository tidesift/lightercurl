//! Offline regression guard verifying every `HttpOperation` in `lightercurl-proto` and every
//! signed L2 `*TxInfo` body model in `lightercurl-types` is classified into one of the disjoint
//! live-verification buckets (`Read`, `Do and undo`, `Pay a little`, `Refused on purpose`, or
//! `Left out`, which must stay empty), and that `tests/live_wire.rs` exercises every classified
//! operation and transaction model in its matching live test function.

#![cfg(all(feature = "std", not(miri)))]

use std::{
  collections::{BTreeMap, BTreeSet},
  fs,
  path::{Path, PathBuf},
};

/// Open public REST and Explorer read operations exercised in `tier0_public_rest_strict_serde`
/// (and its helper functions `pick_active_perp_market_with_symbol` and `tier0_explorer_reads`).
const PUBLIC_LIVE_READS: &[&str] = &[
  "GetAccount",
  "GetAccountMetadata",
  "GetAccountsByL1Address",
  "GetAggregatedTrades",
  "GetAnnouncements",
  "GetApiKeys",
  "GetAssetDetails",
  "GetBridgeSupportedNetworks",
  "GetCandles",
  "GetContractAddress",
  "GetCurrentHeight",
  "GetEvents",
  "GetExchangeMetrics",
  "GetExchangeStats",
  "GetExecuteStats",
  "GetExplorerAccountAssets",
  "GetExplorerAccountLogs",
  "GetExplorerAccountPositions",
  "GetExplorerBatch",
  "GetExplorerBatches",
  "GetExplorerBlock",
  "GetExplorerBlocks",
  "GetExplorerLog",
  "GetExplorerMarketLogs",
  "GetExplorerMarkets",
  "GetExplorerTotal",
  "GetExplorerTxStats",
  "GetFastBridgeInfo",
  "GetFeeTiers",
  "GetFundingRates",
  "GetFundings",
  "GetGuild",
  "GetGuildByReferralCode",
  "GetGuildDuel",
  "GetGuildDuelList",
  "GetGuildDuelMetrics",
  "GetGuildLeaderboard",
  "GetGuildList",
  "GetLatestDeposit",
  "GetLayer1BasicInfo",
  "GetLeaderboard",
  "GetLeaseOptions",
  "GetMarkPriceCandles",
  "GetMarketPriceCharts",
  "GetNextNonce",
  "GetOperatorMarkets",
  "GetOrderBookDetails",
  "GetOrderBookOrders",
  "GetOrderBooks",
  "GetPartnerStats",
  "GetPartnerStatsV2",
  "GetPnlLeaderboard",
  "GetPriceOracleInfo",
  "GetPublicPoolsMetadata",
  "GetRecentTrades",
  "GetStatus",
  "GetSyntheticSpotInfo",
  "GetSystemConfig",
  "GetTokenList",
  "GetTrades",
  "GetTransferFeeInfo",
  "GetTx",
  "GetTxFromL1TxHash",
  "GetUpDownCandles",
  "GetWithdrawalDelay",
  "SearchExplorer",
];

/// Token-bearing private read operations exercised in `tier1_testnet_private_read_strict_serde`.
const PRIVATE_LIVE_READS: &[&str] = &[
  "GetAccountActiveOrders",
  "GetAccountInactiveOrders",
  "GetAccountLimits",
  "GetAccountOrderFills",
  "GetAccountOrders",
  "GetAccountPnL",
  "GetAccountTxs",
  "GetApiTokens",
  "GetBoPnL",
  "GetDepositHistory",
  "GetExport",
  "GetFastWithdrawalInfo",
  "GetGuildMembership",
  "GetHistoricalTradesExport",
  "GetL1Metadata",
  "GetLeases",
  "GetLiquidations",
  "GetLivePointsTotal",
  "GetMakerOnlyApiKeys",
  "GetMyGuildDuel",
  "GetMyGuildDuels",
  "GetNotificationHistory",
  "GetPositionFunding",
  "GetReferralCode",
  "GetReferralPoints",
  "GetReferralStats",
  "GetRfq",
  "GetTransferHistory",
  "GetUserReferrals",
  "GetWithdrawHistory",
  "ListRfqs",
];

/// Mutating HTTP operations exercised and undone in
/// `tier2_testnet_do_and_undo_and_refused_strict_serde`.
const DO_AND_UNDO_OPS: &[&str] = &[
  "CreateApiToken",
  "RevokeApiToken",
  "SendTx",
  "SendTxBatch",
  "SetAccountMetadata",
];

/// Standalone HTTP operations classified as pay-a-little (real fills submit signed L2 transactions
/// through `SendTx`, covered by `TX_PAY_A_LITTLE_OPS`).
const PAY_A_LITTLE_OPS: &[&str] = &[];

/// HTTP operations verified by deliberate refusal in
/// `tier2_testnet_do_and_undo_and_refused_strict_serde`.
const REFUSED_ON_PURPOSE_OPS: &[&str] = &[
  "AcceptGuildDuel",
  "AckNotification",
  "BuyVolumeQuota",
  "ChallengeGuildDuel",
  "ChangeAccountTier",
  "CreateEvent",
  "CreateIntentAddress",
  "CreateReferralCode",
  "CreateRfq",
  "DeclineGuildDuel",
  "FastWithdraw",
  "GetFaucet",
  "LeaveGuild",
  "LitLease",
  "RegisterEventOrderBook",
  "RequestJoinGuild",
  "RespondToRfq",
  "SetApiKeyRestrictions",
  "SetMakerOnlyApiKeys",
  "StakeGuildDuel",
  "UpdateEvent",
  "UpdateReferralCode",
  "UpdateReferralKickback",
  "UpdateRfq",
  "UseReferralCode",
];

/// HTTP operations left out of live verification (must stay empty).
const LEFT_OUT_OPS: &[(&str, &str)] = &[];

/// Signed L2 `*TxInfo` models exercised and undone in `run_do_and_undo_l2_txs`.
const TX_DO_AND_UNDO_OPS: &[&str] = &[
  "CancelAllOrdersTxInfo",
  "CancelOrderTxInfo",
  "CreateGroupedOrdersTxInfo",
  "ModifyOrderTxInfo",
  "UpdateLeverageTxInfo",
];

/// Signed L2 `*TxInfo` models exercised via bounded real fill and margin update in
/// `tier2_testnet_pay_a_little_strict_serde` (with resting `CreateOrderTxInfo` also exercised in
/// `run_do_and_undo_l2_txs`).
const TX_PAY_A_LITTLE_OPS: &[&str] = &["CreateOrderTxInfo", "UpdateMarginTxInfo"];

/// Signed L2 `*TxInfo` models verified by deliberate refusal in `run_refused_l2_txs`.
const TX_REFUSED_ON_PURPOSE_OPS: &[&str] = &[
  "ApproveIntegratorTxInfo",
  "BinaryOptionsOperatorCreateMarketTxInfo",
  "BinaryOptionsOperatorSettleMarketTxInfo",
  "BinaryOptionsOperatorUpdateMarketTxInfo",
  "BurnSharesTxInfo",
  "ChangeEcdsaPubKeyTxInfo",
  "ChangePubKeyTxInfo",
  "CreatePublicPoolTxInfo",
  "CreateSubAccountTxInfo",
  "MintSharesTxInfo",
  "StakeAssetsTxInfo",
  "TransferTxInfo",
  "UnstakeAssetsTxInfo",
  "UpdateAccountAssetConfigTxInfo",
  "UpdateAccountConfigTxInfo",
  "UpdatePublicPoolTxInfo",
  "WithdrawTxInfo",
];

/// Signed L2 `*TxInfo` models left out of live verification (must stay empty).
const TX_LEFT_OUT_OPS: &[(&str, &str)] = &[];

#[derive(Debug, PartialEq, Eq)]
enum Tok {
  Ident(String),
  Punct(char),
}

fn is_ident_start(b: u8) -> bool {
  b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_continue(b: u8) -> bool {
  b.is_ascii_alphanumeric() || b == b'_'
}

/// Tokenizes Rust source into identifiers and single-character punctuation while stripping line
/// comments, nested block comments, normal/byte/raw string literals, and char literals.
fn tokenize(src: &str) -> Vec<Tok> {
  let bytes = src.as_bytes();
  let mut out = Vec::new();
  let mut i = 0usize;

  while i < bytes.len() {
    let b = bytes[i];

    // Whitespace
    if b.is_ascii_whitespace() {
      i += 1;
      continue;
    }

    // Line comment
    if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
      i += 2;
      while i < bytes.len() && bytes[i] != b'\n' {
        i += 1;
      }
      continue;
    }

    // Nested block comment
    if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
      i += 2;
      let mut depth = 1usize;
      while i < bytes.len() && depth > 0 {
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
          depth += 1;
          i += 2;
        } else if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
          depth -= 1;
          i += 2;
        } else {
          i += 1;
        }
      }
      continue;
    }

    // Raw string literal: r"...", r#"..."#, br#"..."#, cr#"..."#
    if let Some(after_raw) = try_skip_raw_string(bytes, i) {
      i = after_raw;
      continue;
    }

    // Byte / C string literal: b"...", c"..."
    if matches!(b, b'b' | b'c') && bytes.get(i + 1) == Some(&b'"') {
      i = skip_quoted_string(bytes, i + 1);
      continue;
    }

    // Normal string literal: "..."
    if b == b'"' {
      i = skip_quoted_string(bytes, i);
      continue;
    }

    // Byte char literal: b'...'
    if b == b'b' && bytes.get(i + 1) == Some(&b'\'') {
      i = skip_char_literal(src, i + 1);
      continue;
    }

    // Char literal vs lifetime ('a)
    if b == b'\'' {
      if let Some(after_char) = try_skip_char_literal(src, i) {
        i = after_char;
      } else {
        out.push(Tok::Punct('\''));
        i += 1;
      }
      continue;
    }

    // Identifier
    if is_ident_start(b) {
      let start = i;
      i += 1;
      while i < bytes.len() && is_ident_continue(bytes[i]) {
        i += 1;
      }
      out.push(Tok::Ident(src[start..i].to_owned()));
      continue;
    }

    // Non-ASCII character (skip safely by UTF-8 char length)
    if !b.is_ascii() {
      if let Some(ch) = src[i..].chars().next() {
        i += ch.len_utf8();
      } else {
        i += 1;
      }
      continue;
    }

    out.push(Tok::Punct(char::from(b)));
    i += 1;
  }

  out
}

fn try_skip_raw_string(bytes: &[u8], start: usize) -> Option<usize> {
  let r_pos = match bytes[start] {
    b'r' => start,
    b'b' | b'c' if bytes.get(start + 1) == Some(&b'r') => start + 1,
    _ => return None,
  };
  let mut j = r_pos + 1;
  while bytes.get(j) == Some(&b'#') {
    j += 1;
  }
  if bytes.get(j) != Some(&b'"') {
    return None;
  }
  let hashes = j - (r_pos + 1);
  j += 1;
  while j < bytes.len() {
    if bytes[j] == b'"' {
      let mut matched = 0usize;
      while matched < hashes && bytes.get(j + 1 + matched) == Some(&b'#') {
        matched += 1;
      }
      if matched == hashes {
        return Some(j + 1 + hashes);
      }
    }
    j += 1;
  }
  Some(bytes.len())
}

fn skip_quoted_string(bytes: &[u8], quote_pos: usize) -> usize {
  let mut i = quote_pos + 1;
  while i < bytes.len() {
    if bytes[i] == b'\\' {
      i = (i + 2).min(bytes.len());
    } else if bytes[i] == b'"' {
      return i + 1;
    } else {
      i += 1;
    }
  }
  bytes.len()
}

fn try_skip_char_literal(src: &str, quote_pos: usize) -> Option<usize> {
  let bytes = src.as_bytes();
  let next = *bytes.get(quote_pos + 1)?;
  if next == b'\\' {
    return Some(skip_char_literal(src, quote_pos));
  }
  let ch = src[quote_pos + 1..].chars().next()?;
  let closing = quote_pos + 1 + ch.len_utf8();
  if bytes.get(closing) == Some(&b'\'') {
    Some(closing + 1)
  } else {
    None
  }
}

fn skip_char_literal(src: &str, quote_pos: usize) -> usize {
  let bytes = src.as_bytes();
  let mut i = quote_pos + 1;
  while i < bytes.len() {
    if bytes[i] == b'\\' {
      i = (i + 2).min(bytes.len());
    } else if bytes[i] == b'\'' {
      return i + 1;
    } else {
      i += 1;
    }
  }
  bytes.len()
}

/// Extracts all concrete `impl HttpOperation for <Name> {` type names from Rust source.
///
/// Blanket generic impls (`impl<Op: HttpOperation> HttpOperation for Authenticated<Op>` and
/// `impl<T: HttpOperation + ?Sized> HttpOperation for &T`) are intentionally excluded because
/// `impl` is followed by `<` rather than `HttpOperation`.
fn extract_concrete_http_operations(src: &str) -> Vec<String> {
  let tokens = tokenize(src);
  let mut ops = Vec::new();
  let mut i = 0usize;
  while i + 4 < tokens.len() {
    if matches!(&tokens[i], Tok::Ident(id) if id == "impl")
      && matches!(&tokens[i + 1], Tok::Ident(id) if id == "HttpOperation")
      && matches!(&tokens[i + 2], Tok::Ident(id) if id == "for")
      && let Tok::Ident(op_name) = &tokens[i + 3]
      && tokens[i + 4] == Tok::Punct('{')
    {
      ops.push(op_name.clone());
      i += 5;
      continue;
    }
    i += 1;
  }
  ops
}

/// Extracts all public signed L2 `*TxInfo` structs (`pub struct <Name>TxInfo {`) from Rust source.
fn extract_tx_info_structs(src: &str) -> Vec<String> {
  let tokens = tokenize(src);
  let mut out = Vec::new();
  let mut i = 0usize;
  while i + 3 < tokens.len() {
    if matches!(&tokens[i], Tok::Ident(id) if id == "pub")
      && matches!(&tokens[i + 1], Tok::Ident(id) if id == "struct")
      && let Tok::Ident(name) = &tokens[i + 2]
      && name.ends_with("TxInfo")
      && tokens[i + 3] == Tok::Punct('{')
    {
      out.push(name.clone());
      i += 4;
      continue;
    }
    i += 1;
  }
  out
}

/// Extracts top-level and item-level `fn <name>(...) { ... }` identifier sets from Rust source,
/// keyed by function name.
fn extract_fn_body_idents(src: &str) -> BTreeMap<String, BTreeSet<String>> {
  let tokens = tokenize(src);
  let mut result = BTreeMap::new();
  let mut i = 0usize;
  while i + 2 < tokens.len() {
    if matches!(&tokens[i], Tok::Ident(id) if id == "fn")
      && let Tok::Ident(fn_name) = &tokens[i + 1]
    {
      let mut j = i + 2;
      while j < tokens.len() && tokens[j] != Tok::Punct('{') && tokens[j] != Tok::Punct(';') {
        j += 1;
      }
      if tokens.get(j) == Some(&Tok::Punct('{')) {
        let mut depth = 1usize;
        let mut k = j + 1;
        let mut idents = BTreeSet::new();
        while k < tokens.len() && depth > 0 {
          match &tokens[k] {
            Tok::Punct('{') => depth += 1,
            Tok::Punct('}') => depth -= 1,
            Tok::Ident(id) => {
              idents.insert(id.clone());
            }
            Tok::Punct(_) => {}
          }
          k += 1;
        }
        result.insert(fn_name.clone(), idents);
        i = k;
        continue;
      }
    }
    i += 1;
  }
  result
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
  let entries =
    fs::read_dir(dir).unwrap_or_else(|err| panic!("failed to read {}: {err}", dir.display()));
  for entry in entries {
    let path = entry
      .unwrap_or_else(|err| panic!("failed to read entry in {}: {err}", dir.display()))
      .path();
    if path.is_dir() {
      collect_rs_files(&path, out);
    } else if path.extension().is_some_and(|ext| ext == "rs") {
      out.push(path);
    }
  }
}

fn assert_disjoint_partition(
  kind: &str,
  discovered: &BTreeSet<String>,
  buckets: &[(&str, &[&str])],
  left_out: &[(&str, &str)],
) {
  let mut seen: BTreeMap<String, &str> = BTreeMap::new();
  for &(bucket_name, entries) in buckets {
    for &item in entries {
      if let Some(prev) = seen.insert(item.to_owned(), bucket_name) {
        panic!("{kind} `{item}` listed in both {prev} and {bucket_name}");
      }
    }
  }
  for &(item, reason) in left_out {
    assert!(
      !reason.trim().is_empty(),
      "left-out {kind} `{item}` must carry a non-empty reason"
    );
    if let Some(prev) = seen.insert(item.to_owned(), "LEFT_OUT") {
      panic!("{kind} `{item}` listed in both {prev} and LEFT_OUT");
    }
  }
  let classified: BTreeSet<String> = seen.keys().cloned().collect();
  let missing: Vec<&String> = discovered.difference(&classified).collect();
  let stale: Vec<&String> = classified.difference(discovered).collect();
  assert!(
    missing.is_empty() && stale.is_empty(),
    "{kind} classification mismatch:\n  missing from lists: {missing:?}\n  stale in lists: {stale:?}"
  );
}

#[test]
fn scanner_self_test_ignores_comments_strings_and_blanket_impls() {
  let sample = r###"
    // impl HttpOperation for FakeLineComment { }
    // pub struct FakeCommentTxInfo { }
    /* outer /* impl HttpOperation for FakeNestedBlock { } */ */
    const RAW: &str = r#"impl HttpOperation for FakeRawString { }"#;
    const STR: &str = "pub struct FakeStringTxInfo { \"escaped\" }";
    impl<Op: HttpOperation> HttpOperation for Authenticated<Op> {}
    impl<T: HttpOperation + ?Sized> HttpOperation for &T {}
    impl HttpOperation for RealOpA {}
    impl HttpOperation for RealOpB {}
    pub struct RealATxInfo { x: i64 }
    struct PrivateTxInfo { x: i64 }
    pub struct OtherModel { x: i64 }

    fn sample_tier<'a>(x: &'a str) {
      let _brace = '{';
      let _esc = '\'';
      let _s = "FakeInString";
      // FakeInComment
      let _ = (x, RealOpA);
    }
  "###;

  assert_eq!(
    extract_concrete_http_operations(sample),
    vec![String::from("RealOpA"), String::from("RealOpB")]
  );
  assert_eq!(
    extract_tx_info_structs(sample),
    vec![String::from("RealATxInfo")]
  );
  let fns = extract_fn_body_idents(sample);
  let body = fns.get("sample_tier").expect("sample_tier extracted");
  assert!(body.contains("RealOpA"));
  assert!(!body.contains("RealOpB"));
  assert!(!body.contains("FakeInString"));
  assert!(!body.contains("FakeInComment"));
}

#[test]
fn every_http_operation_and_tx_info_is_classified_and_exercised_in_live_wire() {
  let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
  let workspace_root = crate_dir
    .parent()
    .expect("lightercurl crate lives under workspace root");
  let http_dir = workspace_root
    .join("lightercurl-proto")
    .join("src")
    .join("http");
  assert!(
    http_dir.is_dir(),
    "expected lightercurl-proto http directory at {}",
    http_dir.display()
  );

  // 1. Discover every concrete `impl HttpOperation for <Name>` across lightercurl-proto/src/http.
  let mut http_files = Vec::new();
  collect_rs_files(&http_dir, &mut http_files);
  http_files.sort();
  assert!(!http_files.is_empty(), "no .rs files found in http_dir");

  let mut discovered_http = BTreeSet::new();
  for path in &http_files {
    let src = fs::read_to_string(path)
      .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
    for op in extract_concrete_http_operations(&src) {
      assert!(
        discovered_http.insert(op.clone()),
        "duplicate HttpOperation impl discovered for `{op}`"
      );
    }
  }
  assert!(
    discovered_http.len() >= 127,
    "expected at least 127 HttpOperation impls, discovered {}",
    discovered_http.len()
  );

  assert!(
    LEFT_OUT_OPS.is_empty(),
    "LEFT_OUT_OPS must stay empty: {LEFT_OUT_OPS:?}"
  );
  assert_disjoint_partition(
    "HttpOperation",
    &discovered_http,
    &[
      ("PUBLIC_LIVE_READS", PUBLIC_LIVE_READS),
      ("PRIVATE_LIVE_READS", PRIVATE_LIVE_READS),
      ("DO_AND_UNDO_OPS", DO_AND_UNDO_OPS),
      ("PAY_A_LITTLE_OPS", PAY_A_LITTLE_OPS),
      ("REFUSED_ON_PURPOSE_OPS", REFUSED_ON_PURPOSE_OPS),
    ],
    LEFT_OUT_OPS,
  );

  // 2. Discover every signed L2 `*TxInfo` struct in lightercurl-types/src/rest/tx.rs.
  let tx_types_path = workspace_root
    .join("lightercurl-types")
    .join("src")
    .join("rest")
    .join("tx.rs");
  let tx_types_src = fs::read_to_string(&tx_types_path)
    .unwrap_or_else(|err| panic!("failed to read {}: {err}", tx_types_path.display()));
  let discovered_txs: BTreeSet<String> =
    extract_tx_info_structs(&tx_types_src).into_iter().collect();
  assert!(
    discovered_txs.len() >= 24,
    "expected at least 24 *TxInfo structs, discovered {}",
    discovered_txs.len()
  );

  assert!(
    TX_LEFT_OUT_OPS.is_empty(),
    "TX_LEFT_OUT_OPS must stay empty: {TX_LEFT_OUT_OPS:?}"
  );
  assert_disjoint_partition(
    "TxInfo",
    &discovered_txs,
    &[
      ("TX_DO_AND_UNDO_OPS", TX_DO_AND_UNDO_OPS),
      ("TX_PAY_A_LITTLE_OPS", TX_PAY_A_LITTLE_OPS),
      ("TX_REFUSED_ON_PURPOSE_OPS", TX_REFUSED_ON_PURPOSE_OPS),
    ],
    TX_LEFT_OUT_OPS,
  );

  // 3. Parse `lightercurl/tests/live_wire.rs` and assert every classified op and `*TxInfo` model
  //    is referenced inside its tier's executable function body (never only in imports/comments).
  let live_wire_path = crate_dir.join("tests").join("live_wire.rs");
  let live_wire_src = fs::read_to_string(&live_wire_path)
    .unwrap_or_else(|err| panic!("failed to read {}: {err}", live_wire_path.display()));
  let fn_bodies = extract_fn_body_idents(&live_wire_src);

  let collect_idents = |names: &[&str]| -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for &name in names {
      let body = fn_bodies
        .get(name)
        .unwrap_or_else(|| panic!("missing expected function `{name}` in live_wire.rs"));
      set.extend(body.iter().cloned());
    }
    set
  };

  let tier0_idents = collect_idents(&[
    "pick_active_perp_market_with_symbol",
    "tier0_explorer_reads",
    "tier0_public_rest_strict_serde",
  ]);
  let tier1_idents = collect_idents(&["tier1_testnet_private_read_strict_serde"]);
  let tier2_do_undo_idents = collect_idents(&[
    "submit_and_expect_executed",
    "run_do_and_undo_http_ops",
    "run_do_and_undo_l2_txs",
    "tier2_testnet_do_and_undo_and_refused_strict_serde",
  ]);
  let tier2_refused_idents = collect_idents(&[
    "submit_and_expect_tx_refusal",
    "run_refused_http_ops",
    "run_refused_l2_txs",
    "tier2_testnet_do_and_undo_and_refused_strict_serde",
  ]);
  let tier2_pay_idents = collect_idents(&[
    "submit_and_expect_executed",
    "tier2_testnet_pay_a_little_strict_serde",
  ]);

  let missing_tier0: Vec<&str> = PUBLIC_LIVE_READS
    .iter()
    .copied()
    .filter(|&op| !tier0_idents.contains(op))
    .collect();
  assert!(
    missing_tier0.is_empty(),
    "PUBLIC_LIVE_READS not referenced in Tier 0 live_wire.rs bodies: {missing_tier0:?}"
  );

  let missing_tier1: Vec<&str> = PRIVATE_LIVE_READS
    .iter()
    .copied()
    .filter(|&op| !tier1_idents.contains(op))
    .collect();
  assert!(
    missing_tier1.is_empty(),
    "PRIVATE_LIVE_READS not referenced in Tier 1 live_wire.rs body: {missing_tier1:?}"
  );

  let missing_do_undo: Vec<&str> = DO_AND_UNDO_OPS
    .iter()
    .copied()
    .filter(|&op| !tier2_do_undo_idents.contains(op))
    .collect();
  assert!(
    missing_do_undo.is_empty(),
    "DO_AND_UNDO_OPS not referenced in Tier 2 do-and-undo bodies: {missing_do_undo:?}"
  );

  let missing_refused: Vec<&str> = REFUSED_ON_PURPOSE_OPS
    .iter()
    .copied()
    .filter(|&op| !tier2_refused_idents.contains(op))
    .collect();
  assert!(
    missing_refused.is_empty(),
    "REFUSED_ON_PURPOSE_OPS not referenced in Tier 2 refused bodies: {missing_refused:?}"
  );

  let missing_tx_do_undo: Vec<&str> = TX_DO_AND_UNDO_OPS
    .iter()
    .copied()
    .filter(|&tx| !tier2_do_undo_idents.contains(tx))
    .collect();
  assert!(
    missing_tx_do_undo.is_empty(),
    "TX_DO_AND_UNDO_OPS not referenced in Tier 2 do-and-undo bodies: {missing_tx_do_undo:?}"
  );

  let missing_tx_pay: Vec<&str> = TX_PAY_A_LITTLE_OPS
    .iter()
    .copied()
    .filter(|&tx| !tier2_pay_idents.contains(tx))
    .collect();
  assert!(
    missing_tx_pay.is_empty(),
    "TX_PAY_A_LITTLE_OPS not referenced in Tier 2 pay-a-little body: {missing_tx_pay:?}"
  );

  let missing_tx_refused: Vec<&str> = TX_REFUSED_ON_PURPOSE_OPS
    .iter()
    .copied()
    .filter(|&tx| !tier2_refused_idents.contains(tx))
    .collect();
  assert!(
    missing_tx_refused.is_empty(),
    "TX_REFUSED_ON_PURPOSE_OPS not referenced in Tier 2 refused bodies: {missing_tx_refused:?}"
  );

  // Read-only tiers must never invoke mutating or refused operations.
  for &op in DO_AND_UNDO_OPS
    .iter()
    .chain(PAY_A_LITTLE_OPS.iter())
    .chain(REFUSED_ON_PURPOSE_OPS.iter())
  {
    assert!(
      !tier0_idents.contains(op) && !tier1_idents.contains(op),
      "non-read operation `{op}` must not be called in read-only Tier 0 or Tier 1 tests"
    );
  }
}
