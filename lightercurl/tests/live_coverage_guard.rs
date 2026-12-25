//! Offline regression guard verifying every `HttpOperation` in `lightercurl-proto` is classified
//! into exactly one of three disjoint buckets — public live reads (`tier0`), token-bearing private
//! live reads (`tier1`), or explicitly excluded with a reason — and that `tests/live_wire.rs`
//! actually exercises every read operation listed for its tier.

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

/// Operations intentionally excluded from the live read tiers (`tier0` and `tier1`), with explicit
/// reasons.
const EXCLUDED_OPS: &[(&str, &str)] = &[
  (
    "AcceptGuildDuel",
    "mutating POST: accepts a guild duel offer and locks rosters",
  ),
  (
    "AckNotification",
    "mutating POST: acknowledges account notifications",
  ),
  (
    "BuyVolumeQuota",
    "mutating POST: spends USDC to purchase volume quota",
  ),
  (
    "ChallengeGuildDuel",
    "mutating POST: creates a guild duel challenge",
  ),
  (
    "ChangeAccountTier",
    "mutating POST: changes account trading tier with 24h cooldown",
  ),
  (
    "CreateApiToken",
    "mutating POST: creates a read-only API token against the account quota",
  ),
  (
    "CreateEvent",
    "mutating POST: creates a binary-options event (slot operators only)",
  ),
  (
    "CreateIntentAddress",
    "mutating POST: allocates a CCTP bridge deposit intent address",
  ),
  (
    "CreateReferralCode",
    "mutating POST: creates a persistent referral code",
  ),
  (
    "CreateRfq",
    "mutating POST: broadcasts a live request for quote",
  ),
  (
    "DeclineGuildDuel",
    "mutating POST: declines a guild duel offer",
  ),
  (
    "FastWithdraw",
    "mutating POST: submits a signed fast-withdrawal transfer to L1",
  ),
  (
    "GetFaucet",
    "mutating GET: creates a testnet account and dispenses test funds; never called by CI",
  ),
  ("LeaveGuild", "mutating POST: leaves the caller's guild"),
  (
    "LitLease",
    "mutating POST: submits a signed LIT fee-credit lease transfer",
  ),
  (
    "RegisterEventOrderBook",
    "mutating POST: binds a binary-options market to an event (operators only)",
  ),
  (
    "RequestJoinGuild",
    "mutating POST: submits a guild join request",
  ),
  (
    "RespondToRfq",
    "mutating POST: records a market-maker response to an RFQ",
  ),
  (
    "RevokeApiToken",
    "mutating POST: revokes an existing read-only API token",
  ),
  (
    "SendTx",
    "mutating POST: exercised only as a signed cancel-all in tier2_testnet_ws_sendtx_cancel_all_roundtrip",
  ),
  (
    "SendTxBatch",
    "mutating POST: submits a batch of signed L2 transactions",
  ),
  (
    "SetAccountMetadata",
    "mutating POST: modifies account display name and metadata",
  ),
  (
    "SetApiKeyRestrictions",
    "mutating POST: replaces API key IP/market/expiry restrictions",
  ),
  (
    "SetMakerOnlyApiKeys",
    "mutating POST: modifies maker-only API key indices with 1h cooldown",
  ),
  (
    "StakeGuildDuel",
    "mutating POST: attaches a USDC escrow transfer to a guild duel",
  ),
  (
    "UpdateEvent",
    "mutating POST: modifies a binary-options event (creators only)",
  ),
  (
    "UpdateReferralCode",
    "mutating POST: one-time rename of an account's referral code",
  ),
  (
    "UpdateReferralKickback",
    "mutating POST: modifies referral kickback rate with weekly cooldown",
  ),
  ("UpdateRfq", "mutating POST: transitions or closes an RFQ"),
  (
    "UseReferralCode",
    "mutating POST: permanently binds a referral code to an L1 address",
  ),
];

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

#[test]
fn scanner_self_test_ignores_comments_strings_and_blanket_impls() {
  let sample = r###"
    // impl HttpOperation for FakeLineComment { }
    /* outer /* impl HttpOperation for FakeNestedBlock { } */ */
    const RAW: &str = r#"impl HttpOperation for FakeRawString { }"#;
    const STR: &str = "impl HttpOperation for FakeString { \"escaped\" }";
    impl<Op: HttpOperation> HttpOperation for Authenticated<Op> {}
    impl<T: HttpOperation + ?Sized> HttpOperation for &T {}
    impl HttpOperation for RealOpA {}
    impl HttpOperation for RealOpB {}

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
  let fns = extract_fn_body_idents(sample);
  let body = fns.get("sample_tier").expect("sample_tier extracted");
  assert!(body.contains("RealOpA"));
  assert!(!body.contains("RealOpB"));
  assert!(!body.contains("FakeInString"));
  assert!(!body.contains("FakeInComment"));
}

#[test]
fn every_http_operation_is_classified_and_exercised_in_live_wire() {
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

  let mut discovered = BTreeSet::new();
  for path in &http_files {
    let src = fs::read_to_string(path)
      .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
    for op in extract_concrete_http_operations(&src) {
      assert!(
        discovered.insert(op.clone()),
        "duplicate HttpOperation impl discovered for `{op}`"
      );
    }
  }
  assert!(
    discovered.len() >= 127,
    "expected at least 127 HttpOperation impls, discovered {}",
    discovered.len()
  );

  // 2. Verify all three lists are duplicate-free, pairwise disjoint, have non-empty reasons, and
  //    partition `discovered` exactly (no missing ops, no stale names).
  let mut public_set = BTreeSet::new();
  for &op in PUBLIC_LIVE_READS {
    assert!(
      public_set.insert(op.to_owned()),
      "duplicate entry `{op}` in PUBLIC_LIVE_READS"
    );
  }

  let mut private_set = BTreeSet::new();
  for &op in PRIVATE_LIVE_READS {
    assert!(
      private_set.insert(op.to_owned()),
      "duplicate entry `{op}` in PRIVATE_LIVE_READS"
    );
    assert!(
      !public_set.contains(op),
      "`{op}` listed in both PUBLIC_LIVE_READS and PRIVATE_LIVE_READS"
    );
  }

  let mut excluded_set = BTreeSet::new();
  for &(op, reason) in EXCLUDED_OPS {
    assert!(
      !reason.trim().is_empty(),
      "excluded operation `{op}` must carry a non-empty reason"
    );
    assert!(
      excluded_set.insert(op.to_owned()),
      "duplicate entry `{op}` in EXCLUDED_OPS"
    );
    assert!(
      !public_set.contains(op),
      "`{op}` listed in both PUBLIC_LIVE_READS and EXCLUDED_OPS"
    );
    assert!(
      !private_set.contains(op),
      "`{op}` listed in both PRIVATE_LIVE_READS and EXCLUDED_OPS"
    );
  }

  let mut classified = BTreeSet::new();
  classified.extend(public_set.iter().cloned());
  classified.extend(private_set.iter().cloned());
  classified.extend(excluded_set.iter().cloned());

  let missing: Vec<&String> = discovered.difference(&classified).collect();
  let stale: Vec<&String> = classified.difference(&discovered).collect();
  assert!(
    missing.is_empty() && stale.is_empty(),
    "HttpOperation classification mismatch:\n  missing from lists: {missing:?}\n  stale in lists: {stale:?}"
  );

  // 3. Parse `lightercurl/tests/live_wire.rs` and assert every listed read is actually referenced
  //    inside its tier's executable function body (never only in imports or comments), and that
  //    `GetFaucet` and uncalled mutating POSTs are never called there.
  let live_wire_path = crate_dir.join("tests").join("live_wire.rs");
  let live_wire_src = fs::read_to_string(&live_wire_path)
    .unwrap_or_else(|err| panic!("failed to read {}: {err}", live_wire_path.display()));
  let fn_bodies = extract_fn_body_idents(&live_wire_src);

  let mut tier0_idents = BTreeSet::new();
  for helper in [
    "pick_active_perp_market_with_symbol",
    "tier0_explorer_reads",
    "tier0_public_rest_strict_serde",
  ] {
    let body = fn_bodies
      .get(helper)
      .unwrap_or_else(|| panic!("missing expected Tier 0 function `{helper}` in live_wire.rs"));
    tier0_idents.extend(body.iter().cloned());
  }

  let tier1_idents = fn_bodies
    .get("tier1_testnet_private_read_strict_serde")
    .expect("missing tier1_testnet_private_read_strict_serde in live_wire.rs");

  let tier2_idents = fn_bodies
    .get("tier2_testnet_ws_sendtx_cancel_all_roundtrip")
    .expect("missing tier2_testnet_ws_sendtx_cancel_all_roundtrip in live_wire.rs");

  let missing_in_tier0: Vec<&str> = PUBLIC_LIVE_READS
    .iter()
    .copied()
    .filter(|&op| !tier0_idents.contains(op))
    .collect();
  assert!(
    missing_in_tier0.is_empty(),
    "PUBLIC_LIVE_READS entries not referenced in Tier 0 live_wire.rs bodies: {missing_in_tier0:?}"
  );

  let missing_in_tier1: Vec<&str> = PRIVATE_LIVE_READS
    .iter()
    .copied()
    .filter(|&op| !tier1_idents.contains(op))
    .collect();
  assert!(
    missing_in_tier1.is_empty(),
    "PRIVATE_LIVE_READS entries not referenced in Tier 1 live_wire.rs body: {missing_in_tier1:?}"
  );

  assert!(
    tier2_idents.contains("SendTx"),
    "expected SendTx to be exercised in tier2_testnet_ws_sendtx_cancel_all_roundtrip"
  );
  assert!(
    !tier0_idents.contains("SendTx") && !tier1_idents.contains("SendTx"),
    "SendTx must not be called in read-only Tier 0 or Tier 1 tests"
  );

  let mut all_live_fn_idents = BTreeSet::new();
  for idents in fn_bodies.values() {
    all_live_fn_idents.extend(idents.iter().cloned());
  }
  for &(op, _) in EXCLUDED_OPS {
    if op == "SendTx" {
      continue;
    }
    assert!(
      !all_live_fn_idents.contains(op),
      "excluded operation `{op}` must not be called in tests/live_wire.rs"
    );
  }
}
