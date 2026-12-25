#!/usr/bin/env python3
"""Compare Lighter's live API reference pages against lightercurl's codebase.

Checks four surfaces against https://docs.lighter.xyz:
  1. REST and Explorer HTTP endpoints (method + normalized path)
  2. HTTP operation parameters (path, query, form, and header)
  3. WebSocket channels (whole names for parameterless channels, prefixes for parameterized ones)
  4. Numeric API error codes and messages

Intended to run weekly and on demand via GitHub Actions (never on pull requests).
Uses only the Python 3 standard library.
"""

from __future__ import annotations

import argparse
import concurrent.futures
import json
import re
import sys
import time
import urllib.error
import urllib.request
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Dict, Iterable, List, Set, Tuple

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

# Parameters sent by lightercurl that are not listed in the endpoint's OpenAPI parameter table,
# keyed by (kind, METHOD, normalized_path, location, name).
EXTRA_CODE_PARAMS: Dict[Tuple[str, str, str, str, str], str] = {
    (
        "rest",
        "GET",
        "/api/v1/positionFunding",
        "header",
        "authorization",
    ): "GetPositionFunding sends the Authorization header; server accepts it optionally.",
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


@dataclass(frozen=True)
class CodeOperation:
    """Parsed HTTP operation metadata and wire parameters from lightercurl-proto."""

    struct_name: str
    path_param_count: int
    has_path_interpolation: bool
    params: Set[Tuple[str, str]] = field(default_factory=set)


@dataclass
class DocOperation:
    """Parsed OpenAPI endpoint metadata and parameters from docs.lighter.xyz."""

    page_url: str
    description: str
    path_params: Dict[str, bool] = field(default_factory=dict)
    params: Dict[Tuple[str, str], bool] = field(default_factory=dict)


@dataclass(frozen=True)
class ParamComparison:
    """Parameter comparison result for a single matched HTTP operation."""

    req_missing: List[Tuple[str, str]]
    opt_missing: List[Tuple[str, str]]
    extra: List[Tuple[str, str]]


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


def strip_rust_comments(src: str) -> str:
    """Remove Rust line and nested block comments while preserving string literals."""
    out: List[str] = []
    i = 0
    n = len(src)
    while i < n:
        ch = src[i]
        # Line comment
        if ch == "/" and i + 1 < n and src[i + 1] == "/":
            i += 2
            while i < n and src[i] != "\n":
                i += 1
            continue
        # Nested block comment
        if ch == "/" and i + 1 < n and src[i + 1] == "*":
            depth = 1
            i += 2
            while i < n and depth > 0:
                if src[i] == "/" and i + 1 < n and src[i + 1] == "*":
                    depth += 1
                    i += 2
                elif src[i] == "*" and i + 1 < n and src[i + 1] == "/":
                    depth -= 1
                    i += 2
                else:
                    i += 1
            out.append(" ")
            continue
        # Raw string literal: r"...", r#"..."#, br#"..."#, cr#"..."#
        if ch in ("r", "b", "c"):
            r_pos = i if ch == "r" else (i + 1 if i + 1 < n and src[i + 1] == "r" else -1)
            if r_pos != -1:
                j = r_pos + 1
                while j < n and src[j] == "#":
                    j += 1
                if j < n and src[j] == '"':
                    hashes = j - (r_pos + 1)
                    end_delim = '"' + ("#" * hashes)
                    end_idx = src.find(end_delim, j + 1)
                    if end_idx == -1:
                        out.append(src[i:])
                        break
                    end_pos = end_idx + len(end_delim)
                    out.append(src[i:end_pos])
                    i = end_pos
                    continue
        # Normal quoted string literal
        if ch == '"':
            j = i + 1
            while j < n:
                if src[j] == "\\":
                    j += 2
                    continue
                if src[j] == '"':
                    j += 1
                    break
                j += 1
            out.append(src[i:j])
            i = j
            continue
        out.append(ch)
        i += 1
    return "".join(out)


def parse_code_operations(repo_root: Path) -> Dict[Tuple[str, str, str], CodeOperation]:
    """Extract (kind, METHOD, normalized_path) -> CodeOperation from lightercurl-proto/src/http."""
    http_dir = repo_root / "lightercurl-proto" / "src" / "http"
    operations: Dict[Tuple[str, str, str], CodeOperation] = {}
    skip_files = {"mod.rs", "body.rs", "codec.rs", "operation.rs"}

    for path in sorted(http_dir.rglob("*.rs")):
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

            clean_body = strip_rust_comments(body)
            params: Set[Tuple[str, str]] = set()

            qb_vars = set(
                re.findall(r"\blet\s+(?:mut\s+)?(\w+)\s*=\s*QueryBuilder::new\b", clean_body)
            ) or {"qb"}
            for var in qb_vars:
                for qm in re.finditer(
                    rf"\b{re.escape(var)}\.push_(?:opt_)?(?:str|display|bool)\(\s*\"([^\"]+)\"",
                    clean_body,
                ):
                    params.add(("query", qm.group(1)))

            form_vars = set(
                re.findall(r"\blet\s+(?:mut\s+)?(\w+)\s*=\s*FormBuilder::new\b", clean_body)
            ) or {"form"}
            for var in form_vars:
                for fm in re.finditer(
                    rf"\b{re.escape(var)}\.push_(?:opt_)?(?:str|display|bool)\(\s*\"([^\"]+)\"",
                    clean_body,
                ):
                    params.add(("form", fm.group(1)))

            if re.search(r"\.with_(?:opt_)?auth_token\s*\(", clean_body):
                params.add(("header", "authorization"))

            has_path_interp = bool(
                re.search(
                    r"(?:\bformat!|\bencode_path_segment\b|\bpush_percent_encoded\b)",
                    clean_body,
                )
            )

            key = (kind, method, doc_path)
            if key in operations:
                raise RuntimeError(
                    f"duplicate endpoint {key} for {operations[key].struct_name} and {struct_name}"
                )
            operations[key] = CodeOperation(
                struct_name=struct_name,
                path_param_count=doc_path.count("{}"),
                has_path_interpolation=has_path_interp,
                params=params,
            )

    return operations


def parse_code_endpoints(repo_root: Path) -> Dict[Tuple[str, str, str], str]:
    """Extract (kind, METHOD, normalized_path) -> StructName from lightercurl-proto/src/http."""
    return {k: op.struct_name for k, op in parse_code_operations(repo_root).items()}


def normalize_doc_ws_channel(raw: str) -> str:
    """Normalize a documented WebSocket channel name.

    Parameterless channels (such as `trade/all`, `market_stats/all`,
    `spot_market_stats/all`, `bo_market_stats/all`, `height`, `rfq`) keep
    their whole `/`-delimited name; parameterized channels collapse to their
    leading prefix.
    """
    parts = re.split(r"[/:]", raw)
    if len(parts) == 1:
        return parts[0]
    if all(re.fullmatch(r"[a-z][a-z_]*", part) for part in parts):
        return "/".join(parts)
    return parts[0]


def parse_code_ws_channels_from_source(text: str, source: str = "<string>") -> Set[str]:
    """Extract WebSocket channel names from Rust source containing Subscription::channel_name()."""
    block_m = re.search(
        r"pub fn channel_name\(&self\) -> String \{(.*?)\n  \}",
        text,
        re.DOTALL,
    )
    if not block_m:
        raise RuntimeError(f"could not locate Subscription::channel_name in {source}")
    channels: Set[str] = set()
    for match in re.finditer(r'(?:format!|String::from)\(\s*"([^"]+)"', block_m.group(1)):
        raw = match.group(1)
        channels.add(raw.split("/", 1)[0] if "{" in raw else raw)
    return channels


def parse_code_ws_channels(repo_root: Path) -> Set[str]:
    """Extract WebSocket channel names from Subscription::channel_name()."""
    sub_file = repo_root / "lightercurl-types" / "src" / "ws" / "subscription.rs"
    return parse_code_ws_channels_from_source(sub_file.read_text(encoding="utf-8"), str(sub_file))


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
        seen.add(url)
        urls.append(url)
    return urls


def extract_openapi_specs(md_text: str) -> List[Dict[str, Any]]:
    """Parse all OpenAPI JSON code fences embedded in a markdown documentation page."""
    specs: List[Dict[str, Any]] = []
    for match in re.finditer(r"```json\s*\n(.*?)\n```", md_text, re.DOTALL):
        blob = match.group(1).strip()
        if '"openapi"' not in blob:
            continue
        try:
            spec = json.loads(blob)
        except json.JSONDecodeError:
            continue
        if isinstance(spec, dict) and "paths" in spec:
            specs.append(spec)
    return specs


def resolve_schema_fields(
    schema: Any,
    local_schemas: Dict[str, Any],
    global_schemas: Dict[str, Any],
    seen_refs: Set[str] | None = None,
) -> Tuple[Set[str], Set[str]]:
    """Return (all_field_names, required_field_names) from an OpenAPI schema object."""
    if not isinstance(schema, dict):
        return set(), set()
    seen = set() if seen_refs is None else seen_refs

    if "$ref" in schema and isinstance(schema["$ref"], str):
        ref = schema["$ref"]
        if ref in seen:
            return set(), set()
        name = ref.rsplit("/", 1)[-1]
        target = local_schemas.get(name) or global_schemas.get(name)
        if isinstance(target, dict):
            return resolve_schema_fields(target, local_schemas, global_schemas, seen | {ref})
        return set(), set()

    fields: Set[str] = set()
    required: Set[str] = set()

    props = schema.get("properties")
    if isinstance(props, dict):
        fields.update(str(k) for k in props.keys())
    req_list = schema.get("required")
    if isinstance(req_list, list):
        required.update(str(k) for k in req_list)

    all_of = schema.get("allOf")
    if isinstance(all_of, list):
        for sub in all_of:
            sub_f, sub_r = resolve_schema_fields(sub, local_schemas, global_schemas, seen)
            fields.update(sub_f)
            required.update(sub_r)

    for comb_key in ("oneOf", "anyOf"):
        comb = schema.get(comb_key)
        if isinstance(comb, list) and comb:
            branch_reqs: List[Set[str]] = []
            for sub in comb:
                sub_f, sub_r = resolve_schema_fields(sub, local_schemas, global_schemas, seen)
                fields.update(sub_f)
                branch_reqs.append(sub_r)
            if branch_reqs:
                required.update(set.intersection(*branch_reqs))

    return fields, required


def extract_openapi_operations_from_spec(
    spec: Dict[str, Any],
    page_url: str,
    global_schemas: Dict[str, Any] | None = None,
) -> Dict[Tuple[str, str, str], DocOperation]:
    """Extract (kind, METHOD, normalized_path) -> DocOperation from one parsed OpenAPI spec."""
    components = spec.get("components") if isinstance(spec.get("components"), dict) else {}
    local_schemas = components.get("schemas") if isinstance(components.get("schemas"), dict) else {}
    local_params = (
        components.get("parameters") if isinstance(components.get("parameters"), dict) else {}
    )
    g_schemas = global_schemas or {}

    servers = spec.get("servers") or []
    server_urls = " ".join(
        str(s.get("url", "")) for s in servers if isinstance(s, dict)
    ).lower()
    is_explorer = "explorer" in server_urls or "/api/explorer-api/" in page_url
    kind = "explorer" if is_explorer else "rest"

    def resolve_param_obj(raw: Any) -> Dict[str, Any] | None:
        if not isinstance(raw, dict):
            return None
        if "$ref" in raw and isinstance(raw["$ref"], str):
            pname = raw["$ref"].rsplit("/", 1)[-1]
            target = local_params.get(pname)
            return target if isinstance(target, dict) else None
        return raw

    found: Dict[Tuple[str, str, str], DocOperation] = {}
    for raw_path, path_item in (spec.get("paths") or {}).items():
        if not isinstance(path_item, dict):
            continue
        norm = normalize_path(raw_path)
        item_params = path_item.get("parameters") or []
        for method, op_obj in path_item.items():
            m_upper = method.upper()
            if m_upper not in {"GET", "POST", "PUT", "DELETE", "PATCH"}:
                continue
            if not isinstance(op_obj, dict):
                continue

            merged_params: Dict[Tuple[str, str], bool] = {}
            path_params: Dict[str, bool] = {}
            for raw_p in list(item_params) + list(op_obj.get("parameters") or []):
                p = resolve_param_obj(raw_p)
                if not p or "name" not in p:
                    continue
                loc = str(p.get("in", "query")).lower()
                name = str(p["name"])
                req = bool(p.get("required", loc == "path"))
                if loc == "path":
                    path_params[name] = req
                elif loc == "header":
                    merged_params[("header", name.lower())] = req
                elif loc == "query":
                    merged_params[("query", name)] = req

            rb = op_obj.get("requestBody")
            if isinstance(rb, dict):
                content = rb.get("content") or {}
                if isinstance(content, dict):
                    form_media = (
                        content.get("application/x-www-form-urlencoded")
                        or content.get("multipart/form-data")
                    )
                    if isinstance(form_media, dict) and "schema" in form_media:
                        fields, req_fields = resolve_schema_fields(
                            form_media["schema"], local_schemas, g_schemas
                        )
                        body_required = bool(rb.get("required", False))
                        for fname in fields:
                            merged_params[("form", fname)] = body_required and (fname in req_fields)

            desc = str(op_obj.get("description") or "")
            found[(kind, m_upper, norm)] = DocOperation(
                page_url=page_url,
                description=desc,
                path_params=path_params,
                params=merged_params,
            )

    return found


def extract_openapi_endpoints(md_text: str, page_url: str) -> List[Tuple[str, str, str]]:
    """Extract (kind, METHOD, normalized_path) triples from OpenAPI JSON fences in a doc page."""
    found: List[Tuple[str, str, str]] = []
    for spec in extract_openapi_specs(md_text):
        found.extend(extract_openapi_operations_from_spec(spec, page_url).keys())
    return found


def fetch_doc_operations() -> Dict[Tuple[str, str, str], DocOperation]:
    """Fetch all REST and Explorer endpoints and their OpenAPI parameters from docs.lighter.xyz."""
    llms_txt = fetch_text(DOCS_INDEX_URL)
    urls = discover_api_doc_urls(llms_txt)
    if not urls:
        raise RuntimeError(f"no API doc URLs discovered from {DOCS_INDEX_URL}")

    fetched_specs: List[Tuple[str, List[Dict[str, Any]]]] = []
    global_schemas: Dict[str, Any] = {}

    def worker(url: str) -> Tuple[str, List[Dict[str, Any]]]:
        body = fetch_text(url)
        return url, extract_openapi_specs(body)

    with concurrent.futures.ThreadPoolExecutor(max_workers=FETCH_WORKERS) as pool:
        futures = [pool.submit(worker, url) for url in urls]
        for fut in concurrent.futures.as_completed(futures):
            url, specs = fut.result()
            fetched_specs.append((url, specs))
            for spec in specs:
                comps = spec.get("components")
                if isinstance(comps, dict) and isinstance(comps.get("schemas"), dict):
                    global_schemas.update(comps["schemas"])

    operations: Dict[Tuple[str, str, str], DocOperation] = {}
    for url, specs in fetched_specs:
        for spec in specs:
            for ep, doc_op in extract_openapi_operations_from_spec(
                spec, url, global_schemas=global_schemas
            ).items():
                operations.setdefault(ep, doc_op)

    return operations


def compare_operation_params(
    ep: Tuple[str, str, str],
    doc_op: DocOperation,
    code_op: CodeOperation,
) -> ParamComparison:
    """Compare one matched endpoint's documented parameters against what lightercurl encodes."""
    kind, method, path = ep
    desc_lower = doc_op.description.lower()
    mentions_auth_header = "authorization header" in desc_lower

    req_missing: List[Tuple[str, str]] = []
    opt_missing: List[Tuple[str, str]] = []
    extra: List[Tuple[str, str]] = []

    req_path_params = [name for name, req in sorted(doc_op.path_params.items()) if req]
    if req_path_params and (
        code_op.path_param_count < len(req_path_params) or not code_op.has_path_interpolation
    ):
        for pname in req_path_params:
            req_missing.append(("path", pname))

    for (loc, name), required in sorted(doc_op.params.items()):
        if (loc, name) in code_op.params:
            continue
        if required:
            req_missing.append((loc, name))
        else:
            if (loc, name) == ("header", "authorization"):
                # Every HttpOperation supports optional Authorization via `.authenticated(token)`.
                continue
            if (
                (loc, name) == ("form", "auth")
                and ("header", "authorization") in code_op.params
                and mentions_auth_header
            ):
                continue
            opt_missing.append((loc, name))

    for loc, name in sorted(code_op.params):
        if (loc, name) in doc_op.params:
            continue
        if (loc, name) == ("header", "authorization") and mentions_auth_header:
            continue
        if (kind, method, path, loc, name) in EXTRA_CODE_PARAMS:
            continue
        extra.append((loc, name))

    return ParamComparison(req_missing=req_missing, opt_missing=opt_missing, extra=extra)


def parse_doc_ws_channels(ws_md: str) -> Set[str]:
    """Extract WebSocket channel names from docs.lighter.xyz/api/websocket.md."""
    channels: Set[str] = set()
    # Match `"channel": "<name>..."` in JSON subscribe and update frames.
    for match in re.finditer(r'"channel"\s*:\s*"([a-z][a-z0-9_]*(?:[/:][^"]*)?)"', ws_md):
        channels.add(normalize_doc_ws_channel(match.group(1)))
    # Match `"type": "subscribed/<name>"` or `"update/<name>"` frames.
    for match in re.finditer(r'"type"\s*:\s*"(?:subscribed|update)/([a-z][a-z0-9_]*)"', ws_md):
        channels.add(match.group(1))
    # Match GitBook interactive console embeds (`channel="bo\_market\_stats/all"`).
    for match in re.finditer(
        r'@lighter-ws-console/console\s+channel="([a-z][a-z0-9_\\]*(?:[/:][^"]*)?)"',
        ws_md,
    ):
        channels.add(normalize_doc_ws_channel(match.group(1).replace("\\_", "_")))
    # Match backtick parameterized channel templates such as `bo_market_stats/{MARKET_INDEX}`.
    for match in re.finditer(r"`([a-z][a-z0-9_]*)/\{[^`}]+\}`", ws_md):
        channels.add(match.group(1))
    return channels


def compare_ws_channels(doc_ws: Set[str], code_ws: Set[str]) -> Tuple[List[str], List[str]]:
    """Return (missing_from_code, extra_in_code) WebSocket channel names."""
    doc_ws_eff = doc_ws - set(IGNORED_DOC_WS_CHANNELS.keys())
    code_ws_eff = code_ws - set(EXTRA_CODE_WS_CHANNELS.keys())
    return sorted(doc_ws_eff - code_ws_eff), sorted(code_ws_eff - doc_ws_eff)


def coverage_finds_a_missing_all_channel() -> None:
    """Verify a doc page with `trade/all` reports it missing when code only has `trade/{m}`."""
    page_md = (
        '{"type":"subscribe","channel":"trade/0"}\n'
        '{"type":"subscribe","channel":"trade/all"}\n'
    )
    code_src = (
        "impl Subscription {\n"
        "  pub fn channel_name(&self) -> String {\n"
        "    match self {\n"
        '      Self::Trade(m) => format!("trade/{m}"),\n'
        "    }\n"
        "  }\n"
        "}\n"
    )
    doc_ws = parse_doc_ws_channels(page_md)
    code_ws = parse_code_ws_channels_from_source(code_src)
    new_ws, gone_ws = compare_ws_channels(doc_ws, code_ws)
    assert new_ws == ["trade/all"], f"expected ['trade/all'] missing, got {new_ws}"
    assert gone_ws == [], f"expected no gone channels, got {gone_ws}"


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


def format_param(param: Tuple[str, str]) -> str:
    loc, name = param
    return f"{loc}:{name}"


def run_self_test(repo_root: Path) -> int:
    """Offline verification of local source parsers and OpenAPI/param/WS/error helpers."""
    code_ops = parse_code_operations(repo_root)
    code_ws = parse_code_ws_channels(repo_root)
    code_errs = parse_code_error_codes(repo_root)

    if len(code_ops) < 100:
        print(f"ERROR: expected >= 100 HttpOperation impls, found {len(code_ops)}", file=sys.stderr)
        return 1
    if len(code_ws) < 25:
        print(f"ERROR: expected >= 25 WS channels, found {len(code_ws)}", file=sys.stderr)
        return 1
    if len(code_errs) < 350:
        print(f"ERROR: expected >= 350 ErrorCode constants, found {len(code_errs)}", file=sys.stderr)
        return 1

    # Verify documented EXTRA_CODE_* entries exist in code.
    for ep in EXTRA_CODE_ENDPOINTS:
        if ep not in code_ops:
            print(
                f"ERROR: EXTRA_CODE_ENDPOINTS entry missing from code: {format_ep(ep)}",
                file=sys.stderr,
            )
            return 1
    for kind, method, path, loc, pname in EXTRA_CODE_PARAMS:
        ep = (kind, method, path)
        if ep not in code_ops or (loc, pname) not in code_ops[ep].params:
            print(
                f"ERROR: EXTRA_CODE_PARAMS entry missing from code: "
                f"{format_ep(ep)} {loc}:{pname}",
                file=sys.stderr,
            )
            return 1
    for code in EXTRA_CODE_ERROR_CODES:
        if code not in code_errs:
            print(
                f"ERROR: EXTRA_CODE_ERROR_CODES entry missing from code: {code}",
                file=sys.stderr,
            )
            return 1

    # Verify parsed parameter sets on key operations.
    acc_orders = code_ops[("rest", "GET", "/api/v1/accountOrders")]
    assert acc_orders.params == {
        ("header", "authorization"),
        ("query", "account_index"),
        ("query", "client_order_indexes"),
    }, f"unexpected GetAccountOrders params: {acc_orders.params}"

    assert code_ops[("explorer", "GET", "/blocks")].params == set()
    assert code_ops[("explorer", "GET", "/batches")].params == set()
    assert code_ops[("explorer", "GET", "/blocks/{}")].has_path_interpolation
    assert code_ops[("explorer", "GET", "/batches/{}")].has_path_interpolation
    assert code_ops[("explorer", "GET", "/logs/{}")].has_path_interpolation
    assert ("query", "connect_opens") in code_ops[("rest", "GET", "/api/v1/markPriceCandles")].params
    assert (
        "query",
        "set_timestamp_to_end",
    ) not in code_ops[("rest", "GET", "/api/v1/markPriceCandles")].params
    assert ("query", "asset_id") not in code_ops[("rest", "GET", "/api/v1/transferFeeInfo")].params
    assert ("query", "filter") in code_ops[("rest", "GET", "/api/v1/feeTiers")].params
    assert ("query", "type") in code_ops[("rest", "GET", "/api/v1/transfer/history")].params
    assert {
        ("query", "aggregate"),
        ("query", "ask_filter"),
        ("query", "from"),
        ("query", "integrator_account_index"),
        ("query", "market_type"),
        ("query", "order_index"),
        ("query", "order_index_str"),
        ("query", "role"),
        ("query", "skip_ask_order_id"),
        ("query", "skip_bid_order_id"),
        ("query", "type"),
    }.issubset(code_ops[("rest", "GET", "/api/v1/trades")].params)

    # Verify sample OpenAPI, parameter, allOf, WS, and error-code extraction helpers.
    sample_md = (
        "# Sample\n```json\n"
        '{"openapi":"3.0.0","servers":[{"url":"https://explorer.elliot.ai/api"}],'
        '"paths":{"/accounts/{param}/assets":{"get":{"parameters":['
        '{"name":"param","in":"path","required":true,"schema":{"type":"string"}}'
        "]}}}}\n```\n"
    )
    assert extract_openapi_endpoints(
        sample_md, "https://docs.lighter.xyz/api/explorer-api/x.md"
    ) == [("explorer", "GET", "/accounts/{}/assets")]

    sample_form_spec = {
        "openapi": "3.0.0",
        "servers": [{"url": "https://mainnet.zklighter.elliot.ai"}],
        "paths": {
            "/api/v1/sample": {
                "post": {
                    "parameters": [
                        {"name": "authorization", "in": "header", "required": True},
                        {"name": "opt_q", "in": "query", "required": False},
                    ],
                    "requestBody": {
                        "required": True,
                        "content": {
                            "application/x-www-form-urlencoded": {
                                "schema": {"$ref": "#/components/schemas/Child"}
                            }
                        },
                    },
                }
            }
        },
        "components": {
            "schemas": {
                "Base": {
                    "type": "object",
                    "required": ["req_a"],
                    "properties": {"req_a": {"type": "string"}, "opt_b": {"type": "string"}},
                },
                "Child": {
                    "allOf": [
                        {"$ref": "#/components/schemas/Base"},
                        {
                            "type": "object",
                            "required": ["req_c"],
                            "properties": {"req_c": {"type": "integer"}},
                        },
                    ]
                },
            }
        },
    }
    parsed_form = extract_openapi_operations_from_spec(
        sample_form_spec, "https://docs.lighter.xyz/api/sample.md"
    )
    doc_sample = parsed_form[("rest", "POST", "/api/v1/sample")]
    assert doc_sample.params == {
        ("header", "authorization"): True,
        ("query", "opt_q"): False,
        ("form", "req_a"): True,
        ("form", "opt_b"): False,
        ("form", "req_c"): True,
    }
    cmp_missing_req = compare_operation_params(
        ("rest", "POST", "/api/v1/sample"),
        doc_sample,
        CodeOperation(
            struct_name="Sample",
            path_param_count=0,
            has_path_interpolation=False,
            params={("header", "authorization"), ("form", "req_a"), ("query", "extra_q")},
        ),
    )
    assert cmp_missing_req.req_missing == [("form", "req_c")]
    assert cmp_missing_req.opt_missing == [("form", "opt_b"), ("query", "opt_q")]
    assert cmp_missing_req.extra == [("query", "extra_q")]

    assert {
        "trade/all",
        "market_stats/all",
        "spot_market_stats/all",
        "bo_market_stats/all",
    }.issubset(code_ws), f"expected all-market channels in code_ws: {sorted(code_ws)}"

    sample_ws = (
        '{"type":"subscribe","channel":"account_aggregated_trades/{ACCOUNT_ID}"}\n'
        "Subscribe to `bo_market_stats/{MARKET_INDEX}` or\n"
        '{% @lighter-ws-console/console channel="bo\\_market\\_stats/all" %}'
    )
    assert parse_doc_ws_channels(sample_ws) == {
        "account_aggregated_trades",
        "bo_market_stats",
        "bo_market_stats/all",
    }
    coverage_finds_a_missing_all_channel()
    print("test coverage_finds_a_missing_all_channel ... ok")
    sample_err = 'AppErrInvalidParam = NewBusinessError(20001, "invalid param ")'
    assert parse_doc_error_codes(sample_err) == {20001: ("AppErrInvalidParam", "invalid param ")}

    rest_count = sum(1 for k, _, _ in code_ops if k == "rest")
    exp_count = sum(1 for k, _, _ in code_ops if k == "explorer")
    total_params = sum(len(op.params) for op in code_ops.values())
    print(
        f"Self-test OK: {len(code_ops)} HTTP operations "
        f"({rest_count} REST, {exp_count} Explorer, {total_params} encoded params), "
        f"{len(code_ws)} WebSocket channels, "
        f"{len(code_errs)} ErrorCode constants."
    )
    return 0


def run_live_check(repo_root: Path, warn_only: bool) -> int:
    code_ops = parse_code_operations(repo_root)
    code_ws = parse_code_ws_channels(repo_root)
    code_errs = parse_code_error_codes(repo_root)

    doc_ops = fetch_doc_operations()
    doc_ws = parse_doc_ws_channels(fetch_text(WS_DOCS_URL))
    doc_errs = parse_doc_error_codes(fetch_text(ERRORS_DOCS_URL))

    if not doc_ops or not doc_ws or not doc_errs:
        print(
            f"ERROR: incomplete upstream scrape (endpoints={len(doc_ops)}, "
            f"ws={len(doc_ws)}, errors={len(doc_errs)})",
            file=sys.stderr,
        )
        return 1

    drift = False

    # --- 1. HTTP Endpoints (REST + Explorer) ---
    doc_ep_keys = set(doc_ops.keys()) - set(IGNORED_DOC_ENDPOINTS.keys())
    code_ep_keys = set(code_ops.keys()) - set(EXTRA_CODE_ENDPOINTS.keys())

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
        f"Endpoints: {len(doc_ops)} documented, {len(code_ops)} in code "
        f"({len(EXTRA_CODE_ENDPOINTS)} documented extras, {len(IGNORED_DOC_ENDPOINTS)} documented exclusions)"
    )
    if pure_new_eps:
        drift = True
        print("  NEW in docs (missing from lightercurl):")
        for ep in pure_new_eps:
            print(f"    + {format_ep(ep)}  ({doc_ops[ep].page_url})")
    if pure_gone_eps:
        drift = True
        print("  GONE from docs (present in lightercurl):")
        for ep in pure_gone_eps:
            print(f"    - {format_ep(ep)}  ({code_ops[ep].struct_name})")
    if changed_paths:
        drift = True
        print("  CHANGED HTTP method:")
        for kind, path in changed_paths:
            print(
                f"    ~ {kind} {path}: code={gone_by_path[(kind, path)]} "
                f"docs={new_by_path[(kind, path)]}"
            )

    # --- 2. HTTP Operation Parameters ---
    matched_eps = sorted(doc_ep_keys & code_ep_keys)
    req_missing_by_op: List[Tuple[Tuple[str, str, str], str, List[Tuple[str, str]]]] = []
    opt_missing_by_op: List[Tuple[Tuple[str, str, str], str, List[Tuple[str, str]]]] = []
    extra_params_by_op: List[Tuple[Tuple[str, str, str], str, List[Tuple[str, str]]]] = []

    for ep in matched_eps:
        cmp_res = compare_operation_params(ep, doc_ops[ep], code_ops[ep])
        sname = code_ops[ep].struct_name
        if cmp_res.req_missing:
            req_missing_by_op.append((ep, sname, cmp_res.req_missing))
        if cmp_res.opt_missing:
            opt_missing_by_op.append((ep, sname, cmp_res.opt_missing))
        if cmp_res.extra:
            extra_params_by_op.append((ep, sname, cmp_res.extra))

    req_missing_total = sum(len(items) for _, _, items in req_missing_by_op)
    opt_missing_total = sum(len(items) for _, _, items in opt_missing_by_op)
    extra_params_total = sum(len(items) for _, _, items in extra_params_by_op)
    print(
        f"Operation parameters ({len(matched_eps)} matched operations): "
        f"{req_missing_total} missing required, "
        f"{opt_missing_total} missing optional, "
        f"{extra_params_total} undocumented extra"
    )
    if req_missing_by_op:
        drift = True
        print("  ERROR — REQUIRED parameters in docs never sent by lightercurl:")
        for ep, sname, items in req_missing_by_op:
            formatted = ", ".join(format_param(p) for p in items)
            print(f"    ! {sname} ({format_ep(ep)}): {formatted}")
    if opt_missing_by_op:
        print("  Optional parameters in docs not yet sent by lightercurl:")
        for ep, sname, items in opt_missing_by_op:
            formatted = ", ".join(format_param(p) for p in items)
            print(f"    ~ {sname} ({format_ep(ep)}): {formatted}")
    if extra_params_by_op:
        print("  Extra parameters sent by lightercurl not named in docs:")
        for ep, sname, items in extra_params_by_op:
            formatted = ", ".join(format_param(p) for p in items)
            print(f"    ? {sname} ({format_ep(ep)}): {formatted}")

    # --- 3. WebSocket Channels ---
    new_ws, gone_ws = compare_ws_channels(doc_ws, code_ws)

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

    # --- 4. Error Codes ---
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
    for (kind, method, path, loc, pname), reason in sorted(EXTRA_CODE_PARAMS.items()):
        print(f"  [extra param] {format_ep((kind, method, path))} {loc}:{pname} — {reason}")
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
