#!/usr/bin/env python3
"""Compare Lighter's live API reference pages against lightercurl's codebase.

Checks three surfaces against https://docs.lighter.xyz:
  1. REST and Explorer HTTP endpoints (method + normalized path)
  2. WebSocket channel prefixes
  3. Numeric API error codes and messages

Intended to run weekly and on demand via GitHub Actions (never on pull requests).
Uses only the Python 3 standard library.
"""

from __future__ import annotations

import argparse
import concurrent.futures
import json
import os
import re
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path
from typing import Dict, Iterable, List, Set, Tuple

DOCS_INDEX_URL = "https://docs.lighter.xyz/llms.txt"
WS_DOCS_URL = "https://docs.lighter.xyz/api/websocket.md"
ERRORS_DOCS_URL = (
    "https://docs.lighter.xyz/developers/reference/data-structures-constants-and-errors.md"
)
USER_AGENT = "lightercurl-api-coverage/0.1"
FETCH_WORKERS = 8
FETCH_TIMEOUT_SECS = 20
FETCH_RETRIES = 3

# Endpoints implemented in lightercurl that are not published as individual pages under
# docs.lighter.xyz/api/* (they come from Lighter's legacy OpenAPI spec or developer guides).
EXTRA_CODE_ENDPOINTS: Dict[Tuple[str, str, str], str] = {
    (
        "rest",
        "GET",
        "/api/v1/accountTxs",
    ): "Present in the legacy Lighter OpenAPI spec and active on mainnet/testnet.",
    (
        "rest",
        "GET",
        "/api/v1/currentHeight",
    ): "Documented in Lighter developer guides and active on mainnet/testnet.",
    (
        "rest",
        "GET",
        "/api/v1/faucet",
    ): "Testnet-only account bootstrap endpoint documented in Lighter developer guides.",
}

# Endpoints intentionally excluded from lightercurl if referenced by upstream docs or specs.
IGNORED_DOC_ENDPOINTS: Dict[Tuple[str, str, str], str] = {
    ("rest", "GET", "/api/v1/block"): "Legacy OpenAPI-only path superseded by the Explorer API.",
    ("rest", "GET", "/api/v1/blocks"): "Legacy OpenAPI-only path superseded by the Explorer API.",
    ("rest", "GET", "/api/v1/blockTxs"): "Legacy OpenAPI-only path superseded by the Explorer API.",
    ("rest", "GET", "/api/v1/txs"): "Legacy OpenAPI-only path superseded by the Explorer API.",
    (
        "rest",
        "GET",
        "/api/v1/tv/history",
    ): "Named only in Lighter's rate-limit weight table; no public API reference schema.",
    (
        "rest",
        "GET",
        "/api/v1/tv/streaming",
    ): "Named only in Lighter's rate-limit weight table; no public API reference schema.",
}

# Non-error status constants defined on ErrorCode alongside documented business error codes.
EXTRA_CODE_ERROR_CODES: Dict[int, str] = {
    0: "ErrorCode::ZERO — nested account item default code, not an error.",
    200: "ErrorCode::OK — standard HTTP/envelope success code, not an error.",
}

# Documented error codes intentionally omitted (if any).
IGNORED_DOC_ERROR_CODES: Dict[int, str] = {}

# WebSocket channels intentionally excluded (if any).
IGNORED_DOC_WS_CHANNELS: Dict[str, str] = {}

# Extra WebSocket channels in code not listed on docs.lighter.xyz/api/websocket.md (if any).
EXTRA_CODE_WS_CHANNELS: Dict[str, str] = {}


def normalize_path(path: str) -> str:
    """Normalize OpenAPI / doc path parameter names ({blockId}, {param}, ...) to {}."""
    path = path.strip()
    if "?" in path:
        path = path.split("?", 1)[0]
    path = re.sub(r"\{[^}]+\}", "{}", path)
    if path != "/" and path.endswith("/"):
        path = path[:-1]
    return path


def fetch_text(url: str) -> str:
    last_err: Exception | None = None
    for attempt in range(1, FETCH_RETRIES + 1):
        req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
        try:
            with urllib.request.urlopen(req, timeout=FETCH_TIMEOUT_SECS) as resp:
                return resp.read().decode("utf-8", errors="replace")
        except (urllib.error.URLError, TimeoutError, OSError) as err:
            last_err = err
            if attempt < FETCH_RETRIES:
                time.sleep(0.5 * attempt)
    raise RuntimeError(f"failed to fetch {url}: {last_err}")


def parse_code_endpoints(repo_root: Path) -> Dict[Tuple[str, str, str], str]:
    """Extract (kind, METHOD, normalized_path) -> StructName from lightercurl-proto/src/http/*.rs."""
    http_dir = repo_root / "lightercurl-proto" / "src" / "http"
    endpoints: Dict[Tuple[str, str, str], str] = {}
    skip_files = {"mod.rs", "body.rs", "codec.rs", "operation.rs"}

    for path in sorted(http_dir.glob("*.rs")):
        if path.name in skip_files:
            continue
        text = path.read_text(encoding="utf-8")

        struct_docs: Dict[str, Tuple[str, str]] = {}
        for match in re.finditer(
            r"((?:^\s*///.*\n)+)(?:^\s*#\[.*\n)*^\s*pub struct (\w+)",
            text,
            re.MULTILINE,
        ):
            docs, struct_name = match.group(1), match.group(2)
            ep_match = re.search(r"`(GET|POST|PUT|DELETE|PATCH)\s+([^`\s]+)`", docs)
            if ep_match:
                struct_docs[struct_name] = (
                    ep_match.group(1).upper(),
                    normalize_path(ep_match.group(2)),
                )

        for match in re.finditer(
            r"impl\s+HttpOperation\s+for\s+(\w+)\s*\{(.*?)^\}",
            text,
            re.MULTILINE | re.DOTALL,
        ):
            struct_name, body = match.group(1), match.group(2)
            kind_m = re.search(r"const\s+ENDPOINT:\s*EndpointKind\s*=\s*EndpointKind::(\w+);", body)
            meth_m = re.search(r"const\s+METHOD:\s*HttpMethod\s*=\s*HttpMethod::(\w+);", body)
            if not kind_m or not meth_m:
                raise RuntimeError(f"could not parse ENDPOINT/METHOD for {struct_name} in {path}")
            kind = kind_m.group(1).lower()
            method = meth_m.group(1).upper()
            if struct_name not in struct_docs:
                raise RuntimeError(
                    f"missing doc endpoint signature (`METHOD /path`) on {struct_name} in {path}"
                )
            doc_method, doc_path = struct_docs[struct_name]
            if doc_method != method:
                raise RuntimeError(
                    f"method mismatch on {struct_name} in {path}: doc={doc_method}, impl={method}"
                )
            key = (kind, method, doc_path)
            if key in endpoints:
                raise RuntimeError(
                    f"duplicate endpoint {key} for {endpoints[key]} and {struct_name}"
                )
            endpoints[key] = struct_name

    return endpoints


def parse_code_ws_channels(repo_root: Path) -> Set[str]:
    """Extract WebSocket channel prefixes from Subscription::channel_name()."""
    sub_file = repo_root / "lightercurl-types" / "src" / "ws" / "subscription.rs"
    text = sub_file.read_text(encoding="utf-8")
    block_m = re.search(
        r"pub fn channel_name\(&self\) -> String \{(.*?)\n  \}",
        text,
        re.DOTALL,
    )
    if not block_m:
        raise RuntimeError(f"could not locate Subscription::channel_name in {sub_file}")
    channels: Set[str] = set()
    for match in re.finditer(r'(?:format!|String::from)\(\s*"([^"]+)"', block_m.group(1)):
        raw = match.group(1)
        channels.add(raw.split("/", 1)[0])
    return channels


def parse_code_error_codes(repo_root: Path) -> Dict[int, Tuple[str, str]]:
    """Extract numeric code -> (CONST_NAME, doc_line) from ErrorCode constants."""
    enums_file = repo_root / "lightercurl-types" / "src" / "enums.rs"
    text = enums_file.read_text(encoding="utf-8")
    block_m = re.search(r"impl ErrorCode \{(.*?)\n\}", text, re.DOTALL)
    if not block_m:
        raise RuntimeError(f"could not locate impl ErrorCode in {enums_file}")
    codes: Dict[int, Tuple[str, str]] = {}
    for match in re.finditer(
        r"((?:^\s*///.*\n)+)\s*pub const (\w+):\s*Self\s*=\s*Self\((\d+)\);",
        block_m.group(1),
        re.MULTILINE,
    ):
        doc_lines, name, num_str = match.group(1), match.group(2), match.group(3)
        code = int(num_str)
        doc_clean = " ".join(line.strip().lstrip("/").strip() for line in doc_lines.splitlines())
        codes[code] = (name, doc_clean)
    return codes


def discover_api_doc_urls(llms_txt: str) -> List[str]:
    """Find unique API endpoint markdown URLs listed in docs.lighter.xyz/llms.txt."""
    skip_exact = {
        "https://docs.lighter.xyz/api/readme.md",
        "https://docs.lighter.xyz/api/models.md",
        "https://docs.lighter.xyz/api/websocket.md",
    }
    urls: List[str] = []
    seen: Set[str] = set()
    for match in re.finditer(r"https://docs\.lighter\.xyz/api/[A-Za-z0-9_./-]+\.md", llms_txt):
        url = match.group(0)
        if url in skip_exact or url in seen:
            continue
        # Category index pages sit directly at /api/<category>.md or /api/explorer-api/<cat>.md
        # and have no OpenAPI block; fetching them is harmless, or we only keep leaf pages.
        seen.add(url)
        urls.append(url)
    return urls


def extract_openapi_endpoints(md_text: str, page_url: str) -> List[Tuple[str, str, str]]:
    """Extract (kind, METHOD, normalized_path) triples from OpenAPI JSON fences in a doc page."""
    found: List[Tuple[str, str, str]] = []
    for match in re.finditer(r"```json\s*\n(.*?)\n```", md_text, re.DOTALL):
        blob = match.group(1).strip()
        if '"openapi"' not in blob:
            continue
        try:
            spec = json.loads(blob)
        except json.JSONDecodeError:
            continue
        if not isinstance(spec, dict) or "paths" not in spec:
            continue
        servers = spec.get("servers") or []
        server_urls = " ".join(
            str(s.get("url", "")) for s in servers if isinstance(s, dict)
        ).lower()
        is_explorer = "explorer" in server_urls or "/api/explorer-api/" in page_url
        kind = "explorer" if is_explorer else "rest"
        for raw_path, path_item in (spec.get("paths") or {}).items():
            if not isinstance(path_item, dict):
                continue
            norm = normalize_path(raw_path)
            for method in path_item:
                m_upper = method.upper()
                if m_upper in {"GET", "POST", "PUT", "DELETE", "PATCH"}:
                    found.append((kind, m_upper, norm))
    return found


def fetch_doc_endpoints() -> Dict[Tuple[str, str, str], str]:
    """Fetch all REST and Explorer endpoints from docs.lighter.xyz."""
    llms_txt = fetch_text(DOCS_INDEX_URL)
    urls = discover_api_doc_urls(llms_txt)
    if not urls:
        raise RuntimeError(f"no API doc URLs discovered from {DOCS_INDEX_URL}")

    endpoints: Dict[Tuple[str, str, str], str] = {}

    def worker(url: str) -> Tuple[str, List[Tuple[str, str, str]]]:
        body = fetch_text(url)
        return url, extract_openapi_endpoints(body, url)

    with concurrent.futures.ThreadPoolExecutor(max_workers=FETCH_WORKERS) as pool:
        futures = [pool.submit(worker, url) for url in urls]
        for fut in concurrent.futures.as_completed(futures):
            url, items = fut.result()
            for ep in items:
                endpoints.setdefault(ep, url)

    return endpoints


def parse_doc_ws_channels(ws_md: str) -> Set[str]:
    """Extract WebSocket channel prefixes from docs.lighter.xyz/api/websocket.md."""
    channels: Set[str] = set()
    # Match `"channel": "<name>..."` in JSON subscribe frames.
    for match in re.finditer(r'"channel"\s*:\s*"([a-z][a-z0-9_]*)(?:[/:][^"]*)?"', ws_md):
        channels.add(match.group(1))
    # Match `"type": "subscribed/<name>"` or `"update/<name>"` frames.
    for match in re.finditer(r'"type"\s*:\s*"(?:subscribed|update)/([a-z][a-z0-9_]*)"', ws_md):
        channels.add(match.group(1))
    # Match GitBook interactive console embeds (`channel="bo\_market\_stats/all"`).
    for match in re.finditer(
        r'@lighter-ws-console/console\s+channel="([a-z][a-z0-9_\\]*)(?:[/:][^"]*)?"',
        ws_md,
    ):
        channels.add(match.group(1).replace("\\_", "_"))
    return channels


def parse_doc_error_codes(errors_md: str) -> Dict[int, Tuple[str, str]]:
    """Extract numeric error code -> (GoConstName, message) from Lighter reference docs."""
    codes: Dict[int, Tuple[str, str]] = {}
    for match in re.finditer(
        r"(AppErr\w+)\s*=\s*NewBusinessError\(\s*(\d+)\s*,\s*\"((?:[^\"\\]|\\.)*)\"\s*\)",
        errors_md,
    ):
        go_name = match.group(1)
        code = int(match.group(2))
        message = match.group(3).replace('\\"', '"')
        codes[code] = (go_name, message)
    return codes


def format_ep(ep: Tuple[str, str, str]) -> str:
    kind, method, path = ep
    return f"{kind} {method} {path}"


def run_self_test(repo_root: Path) -> int:
    """Offline verification of local source parsers and OpenAPI/WS/error parser helpers."""
    code_eps = parse_code_endpoints(repo_root)
    code_ws = parse_code_ws_channels(repo_root)
    code_errs = parse_code_error_codes(repo_root)

    if len(code_eps) < 100:
        print(f"ERROR: expected >= 100 HttpOperation impls, found {len(code_eps)}", file=sys.stderr)
        return 1
    if len(code_ws) < 25:
        print(f"ERROR: expected >= 25 WS channels, found {len(code_ws)}", file=sys.stderr)
        return 1
    if len(code_errs) < 350:
        print(f"ERROR: expected >= 350 ErrorCode constants, found {len(code_errs)}", file=sys.stderr)
        return 1

    # Verify documented EXTRA_CODE_* entries exist in code.
    for ep in EXTRA_CODE_ENDPOINTS:
        if ep not in code_eps:
            print(f"ERROR: EXTRA_CODE_ENDPOINTS entry missing from code: {format_ep(ep)}", file=sys.stderr)
            return 1
    for code in EXTRA_CODE_ERROR_CODES:
        if code not in code_errs:
            print(f"ERROR: EXTRA_CODE_ERROR_CODES entry missing from code: {code}", file=sys.stderr)
            return 1

    # Verify sample OpenAPI, WS, and error-code extraction helpers.
    sample_md = (
        '# Sample\n```json\n'
        '{"openapi":"3.0.0","servers":[{"url":"https://explorer.elliot.ai/api"}],'
        '"paths":{"/accounts/{param}/assets":{"get":{}}}}\n'
        '```\n'
    )
    assert extract_openapi_endpoints(sample_md, "https://docs.lighter.xyz/api/explorer-api/x.md") == [
        ("explorer", "GET", "/accounts/{}/assets")
    ]
    sample_ws = (
        '{"type":"subscribe","channel":"account_aggregated_trades/{ACCOUNT_ID}"}\n'
        '{% @lighter-ws-console/console channel="bo\\_market\\_stats/all" %}'
    )
    assert parse_doc_ws_channels(sample_ws) == {"account_aggregated_trades", "bo_market_stats"}
    sample_err = 'AppErrInvalidParam = NewBusinessError(20001, "invalid param ")'
    assert parse_doc_error_codes(sample_err) == {20001: ("AppErrInvalidParam", "invalid param ")}

    rest_count = sum(1 for k, _, _ in code_eps if k == "rest")
    exp_count = sum(1 for k, _, _ in code_eps if k == "explorer")
    print(
        f"Self-test OK: {len(code_eps)} HTTP operations "
        f"({rest_count} REST, {exp_count} Explorer), "
        f"{len(code_ws)} WebSocket channels, "
        f"{len(code_errs)} ErrorCode constants."
    )
    return 0


def run_live_check(repo_root: Path, warn_only: bool) -> int:
    code_eps = parse_code_endpoints(repo_root)
    code_ws = parse_code_ws_channels(repo_root)
    code_errs = parse_code_error_codes(repo_root)

    doc_eps = fetch_doc_endpoints()
    doc_ws = parse_doc_ws_channels(fetch_text(WS_DOCS_URL))
    doc_errs = parse_doc_error_codes(fetch_text(ERRORS_DOCS_URL))

    if not doc_eps or not doc_ws or not doc_errs:
        print(
            f"ERROR: incomplete upstream scrape (endpoints={len(doc_eps)}, "
            f"ws={len(doc_ws)}, errors={len(doc_errs)})",
            file=sys.stderr,
        )
        return 1

    drift = False

    # --- 1. HTTP Endpoints (REST + Explorer) ---
    doc_ep_keys = set(doc_eps.keys()) - set(IGNORED_DOC_ENDPOINTS.keys())
    code_ep_keys = set(code_eps.keys()) - set(EXTRA_CODE_ENDPOINTS.keys())

    new_eps = sorted(doc_ep_keys - code_ep_keys)
    gone_eps = sorted(code_ep_keys - doc_ep_keys)

    # Detect method changes on the same (kind, path).
    new_by_path: Dict[Tuple[str, str], List[str]] = {}
    for kind, method, path in new_eps:
        new_by_path.setdefault((kind, path), []).append(method)
    gone_by_path: Dict[Tuple[str, str], List[str]] = {}
    for kind, method, path in gone_eps:
        gone_by_path.setdefault((kind, path), []).append(method)
    changed_paths = sorted(set(new_by_path.keys()) & set(gone_by_path.keys()))
    changed_path_set = set(changed_paths)
    pure_new_eps = [ep for ep in new_eps if (ep[0], ep[2]) not in changed_path_set]
    pure_gone_eps = [ep for ep in gone_eps if (ep[0], ep[2]) not in changed_path_set]

    print(
        f"Endpoints: {len(doc_eps)} documented, {len(code_eps)} in code "
        f"({len(EXTRA_CODE_ENDPOINTS)} documented extras, {len(IGNORED_DOC_ENDPOINTS)} documented exclusions)"
    )
    if pure_new_eps:
        drift = True
        print("  NEW in docs (missing from lightercurl):")
        for ep in pure_new_eps:
            print(f"    + {format_ep(ep)}  ({doc_eps[ep]})")
    if pure_gone_eps:
        drift = True
        print("  GONE from docs (present in lightercurl):")
        for ep in pure_gone_eps:
            print(f"    - {format_ep(ep)}  ({code_eps[ep]})")
    if changed_paths:
        drift = True
        print("  CHANGED HTTP method:")
        for kind, path in changed_paths:
            print(
                f"    ~ {kind} {path}: code={gone_by_path[(kind, path)]} "
                f"docs={new_by_path[(kind, path)]}"
            )

    # --- 2. WebSocket Channels ---
    doc_ws_eff = doc_ws - set(IGNORED_DOC_WS_CHANNELS.keys())
    code_ws_eff = code_ws - set(EXTRA_CODE_WS_CHANNELS.keys())
    new_ws = sorted(doc_ws_eff - code_ws_eff)
    gone_ws = sorted(code_ws_eff - doc_ws_eff)

    print(f"WebSocket channels: {len(doc_ws)} documented, {len(code_ws)} in code")
    if new_ws:
        drift = True
        print("  NEW in docs (missing from lightercurl):")
        for ch in new_ws:
            print(f"    + {ch}")
    if gone_ws:
        drift = True
        print("  GONE from docs (present in lightercurl):")
        for ch in gone_ws:
            print(f"    - {ch}")

    # --- 3. Error Codes ---
    doc_err_eff = set(doc_errs.keys()) - set(IGNORED_DOC_ERROR_CODES.keys())
    code_err_eff = set(code_errs.keys()) - set(EXTRA_CODE_ERROR_CODES.keys())
    new_errs = sorted(doc_err_eff - code_err_eff)
    gone_errs = sorted(code_err_eff - doc_err_eff)

    print(
        f"Error codes: {len(doc_errs)} documented, {len(code_errs)} in code "
        f"({len(EXTRA_CODE_ERROR_CODES)} non-error status constants)"
    )
    if new_errs:
        drift = True
        print("  NEW in docs (missing from ErrorCode):")
        for code in new_errs:
            go_name, msg = doc_errs[code]
            print(f"    + {code} {go_name}: {msg!r}")
    if gone_errs:
        drift = True
        print("  GONE from docs (present on ErrorCode):")
        for code in gone_errs:
            const_name, _ = code_errs[code]
            print(f"    - {code} {const_name}")

    # Print exceptions summary for auditability.
    print("\nDocumented exceptions:")
    for ep, reason in sorted(EXTRA_CODE_ENDPOINTS.items()):
        print(f"  [extra endpoint] {format_ep(ep)} — {reason}")
    for ep, reason in sorted(IGNORED_DOC_ENDPOINTS.items()):
        print(f"  [excluded endpoint] {format_ep(ep)} — {reason}")
    for code, reason in sorted(EXTRA_CODE_ERROR_CODES.items()):
        print(f"  [extra status code] {code} — {reason}")

    if drift:
        print("\nRESULT: API coverage drift detected.")
        return 0 if warn_only else 1

    print("\nRESULT: lightercurl matches Lighter's documented API cleanly.")
    return 0


def main(argv: Iterable[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Check lightercurl API coverage against docs.lighter.xyz."
    )
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="Run offline parser self-test against the local repository without network access.",
    )
    parser.add_argument(
        "--warn-only",
        action="store_true",
        help="Report drift without returning a non-zero exit code.",
    )
    parser.add_argument(
        "--repo-root",
        type=Path,
        default=Path(__file__).resolve().parent.parent,
        help="Path to the lightercurl repository root.",
    )
    args = parser.parse_args(list(argv) if argv is not None else None)

    if args.self_test:
        return run_self_test(args.repo_root)
    return run_live_check(args.repo_root, warn_only=args.warn_only)


if __name__ == "__main__":
    raise SystemExit(main())
