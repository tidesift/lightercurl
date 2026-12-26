#!/usr/bin/env python3
"""External signer and Testnet account lifecycle helper for `.github/workflows/testnet-live.yml`.

Subcommands:
- `auth-token`: verifies the delegated Testnet API key and writes a masked short-lived auth token
  to `GITHUB_ENV`.
- `ephemeral-auth-token`: mints a short-lived auth token and L1/L2 material from a fresh random
  ephemeral key on unregistered slot 254 (never touches the CI private key).
- `cleanup`: cancels all open orders, closes any open position via reduce-only IOC, revokes any
  residual `ci-live-ephemeral*` read-only API tokens, and (when a pre-run state file exists)
  restores original account metadata and tracked market leverage/margin mode. Used identically
  both BEFORE and AFTER every live run.
- `snapshot-before`: records pre-run USDC balance, metadata, and per-market margin settings into
  the state file, prints only the before balance (never account index, L1 address, key, or token),
  and outputs `allow_pay=true|false` (`false` with a warning when balance < 100 USDC).
- `verify-after`: compares post-run state against the snapshot, prints only before/after/spent
  balances (never account index, L1 address, key, or token), and exits non-zero if more than
  1.0 USDC is gone, any position or order remains, metadata/settings changed, or an ephemeral API
  token was left active.
- `sign`: signs a single guarded L2 transaction on demand for `lightercurl/tests/live_wire.rs`,
  hard-rejecting risky refusal transaction types unless `--ephemeral` is set.
- `--self-test`: offline unit tests verifying all signing guards, post-run invariant checks,
  low-balance gating, and log redaction without importing `lighter-sdk` or accessing the network.
"""

from __future__ import annotations

import argparse
import asyncio
import base64
from decimal import Decimal, InvalidOperation
import inspect
import json
import math
import os
import re
import secrets
import sys
import time
import unittest
import urllib.error
import urllib.parse
import urllib.request
from typing import Any

TESTNET_URL = "https://api.testnet.lighter.xyz"
TESTNET_CHAIN_ID = 300
EPHEMERAL_API_KEY_INDEX = 254
NONEXISTENT_POOL_INDEX = (1 << 47) + 1  # Valid sub-account/pool range; never LLP (2^48 - 2).
EPHEMERAL_TOKEN_PREFIX = "ci-live-ephemeral"

MAX_ALLOWED_SPENT_USDC = Decimal("1.0")
MIN_PAY_BALANCE_USDC = Decimal("100.0")
MAX_RESTING_EXPIRY_MS = 600_000  # 10 minutes.
MAX_IOC_NOTIONAL_USD = Decimal("25.0")
MAX_UPDATE_MARGIN_UNITS = 1_000_000  # 1.000000 USDC (6 decimals).

SECP256K1_P = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEFFFFFC2F
SECP256K1_N = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141
SECP256K1_GX = 0x79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798
SECP256K1_GY = 0x483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8
ECDSA_ADDRESS_DOMAIN = b"LIGHTER_L2_ECDSA_V1"
CHECK_MISMATCH_RE = re.compile(
    r"ownPubKey:\s*(?:0x)?([0-9a-fA-F]{40})\s+response:\s*(?:0x)?([0-9a-fA-F]{66})\b"
)

# Operations permitted to use the CI Testnet API key (bounded, undoable, or small-cost).
CI_SIGNER_ALLOWED_OPS = frozenset(
    {
        "cancel_all_orders",
        "create_order_resting",
        "create_order_ioc",
        "modify_order",
        "cancel_order",
        "create_grouped_orders",
        "update_leverage",
        "update_margin",
    }
)

# Non-destructive refusal operations permitted with the CI key ONLY against NONEXISTENT_POOL_INDEX
# so we also exercise real-key domain rejection and post-refusal GetNextNonce recovery.
CI_SIGNER_BENIGN_REFUSAL_OPS = frozenset(
    {
        "update_public_pool",
        "burn_shares",
        "unstake_assets",
    }
)

# High-risk refusal operations: if accepted by a server, these could cost > 1 USDC or make an
# irreversible account change. The guard HARD-REQUIRES `--ephemeral` and NEVER reads the CI key.
EPHEMERAL_ONLY_OPS = frozenset(
    {
        "change_pub_key",
        "change_ecdsa_pub_key",
        "create_sub_account",
        "create_public_pool",
        "transfer",
        "withdraw",
        "mint_shares",
        "stake_assets",
        "update_account_config",
        "update_account_asset_config",
        "approve_integrator",
        "bo_create_market",
        "bo_settle_market",
        "bo_update_market",
    }
)

ALL_SIGN_OPS = CI_SIGNER_ALLOWED_OPS | CI_SIGNER_BENIGN_REFUSAL_OPS | EPHEMERAL_ONLY_OPS

_KECCAK_RC = (
    0x0000000000000001, 0x0000000000008082, 0x800000000000808A, 0x8000000080008000,
    0x000000000000808B, 0x0000000080000001, 0x8000000080008081, 0x8000000000008009,
    0x000000000000008A, 0x0000000000000088, 0x0000000080008009, 0x000000008000000A,
    0x000000008000808B, 0x800000000000008B, 0x8000000000008089, 0x8000000000008003,
    0x8000000000008002, 0x8000000000000080, 0x000000000000800A, 0x800000008000000A,
    0x8000000080008081, 0x8000000000008080, 0x0000000080000001, 0x8000000080008008,
)
_KECCAK_ROT = (
    (0, 36, 3, 41, 18),
    (1, 44, 10, 45, 2),
    (62, 6, 43, 15, 61),
    (28, 55, 25, 21, 56),
    (27, 20, 39, 8, 14),
)
_U64_MASK = (1 << 64) - 1


class GuardError(ValueError):
    """Raised when a signing request violates a safety guard."""


def _keccak256(msg: bytes) -> bytes:
    rate = 136
    padded = bytearray(msg)
    padded.append(0x01)
    while len(padded) % rate != rate - 1:
        padded.append(0)
    padded.append(0x80)
    state = [[0] * 5 for _ in range(5)]
    for off in range(0, len(padded), rate):
        block = padded[off : off + rate]
        for i in range(rate // 8):
            state[i % 5][i // 5] ^= int.from_bytes(block[8 * i : 8 * i + 8], "little")
        for rc in _KECCAK_RC:
            c = [
                state[x][0] ^ state[x][1] ^ state[x][2] ^ state[x][3] ^ state[x][4]
                for x in range(5)
            ]
            d = [
                c[(x - 1) % 5]
                ^ (((c[(x + 1) % 5] << 1) | (c[(x + 1) % 5] >> 63)) & _U64_MASK)
                for x in range(5)
            ]
            for x in range(5):
                for y in range(5):
                    state[x][y] ^= d[x]
            b = [[0] * 5 for _ in range(5)]
            for x in range(5):
                for y in range(5):
                    rot = _KECCAK_ROT[x][y]
                    val = state[x][y]
                    b[y][(2 * x + 3 * y) % 5] = (
                        ((val << rot) | (val >> (64 - rot))) & _U64_MASK if rot else val
                    )
            for x in range(5):
                for y in range(5):
                    state[x][y] = b[x][y] ^ (
                        (~b[(x + 1) % 5][y] & _U64_MASK) & b[(x + 2) % 5][y]
                    )
            state[0][0] ^= rc
    out = bytearray()
    for i in range(4):
        out += state[i % 5][i // 5].to_bytes(8, "little")
    return bytes(out)


def _secp256k1_add(
    p1: tuple[int, int] | None, p2: tuple[int, int] | None
) -> tuple[int, int] | None:
    if p1 is None:
        return p2
    if p2 is None:
        return p1
    x1, y1 = p1
    x2, y2 = p2
    if x1 == x2 and (y1 + y2) % SECP256K1_P == 0:
        return None
    if x1 == x2 and y1 == y2:
        lam = (3 * x1 * x1 * pow(2 * y1, SECP256K1_P - 2, SECP256K1_P)) % SECP256K1_P
    else:
        lam = ((y2 - y1) * pow((x2 - x1) % SECP256K1_P, SECP256K1_P - 2, SECP256K1_P)) % SECP256K1_P
    x3 = (lam * lam - x1 - x2) % SECP256K1_P
    y3 = (lam * (x1 - x3) - y1) % SECP256K1_P
    return (x3, y3)


def _secp256k1_pubkey_from_privkey(priv_int: int) -> tuple[bytes, str]:
    """Return `(33-byte compressed SEC1 pubkey, EIP-55 checksummed L1 address)`."""
    if not (1 <= priv_int < SECP256K1_N):
        raise ValueError("private key out of secp256k1 scalar range")
    result: tuple[int, int] | None = None
    addend: tuple[int, int] | None = (SECP256K1_GX, SECP256K1_GY)
    k = priv_int
    while k:
        if k & 1:
            result = _secp256k1_add(result, addend)
        addend = _secp256k1_add(addend, addend)
        k >>= 1
    assert result is not None
    x, y = result
    prefix = b"\x02" if (y & 1) == 0 else b"\x03"
    compressed = prefix + x.to_bytes(32, "big")
    uncompressed = x.to_bytes(32, "big") + y.to_bytes(32, "big")
    raw_hex = _keccak256(uncompressed)[12:].hex()
    hash_hex = _keccak256(raw_hex.encode("ascii")).hex()
    checksummed = "0x" + "".join(
        ch.upper() if ch in "abcdef" and int(hash_hex[idx], 16) >= 8 else ch
        for idx, ch in enumerate(raw_hex)
    )
    return compressed, checksummed


def _generate_ephemeral_secp256k1() -> tuple[str, bytes, str]:
    """Generate `(64-hex private key, 33-byte compressed SEC1 pubkey, checksummed L1 address)`."""
    while True:
        raw = secrets.token_bytes(32)
        priv_int = int.from_bytes(raw, "big")
        if 1 <= priv_int < SECP256K1_N:
            compressed, l1_addr = _secp256k1_pubkey_from_privkey(priv_int)
            return raw.hex(), compressed, l1_addr


def _derive_ecdsa_address_from_sec1(compressed_hex: str) -> str | None:
    raw = bytes.fromhex(compressed_hex)
    if len(raw) != 33 or raw[0] not in (2, 3):
        return None
    x = int.from_bytes(raw[1:], "big")
    if x == 0 or x >= SECP256K1_P:
        return None
    y2 = (pow(x, 3, SECP256K1_P) + 7) % SECP256K1_P
    y = pow(y2, (SECP256K1_P + 1) // 4, SECP256K1_P)
    if pow(y, 2, SECP256K1_P) != y2:
        return None
    if (y & 1) != (raw[0] & 1):
        y = SECP256K1_P - y
    uncompressed_xy = x.to_bytes(32, "big") + y.to_bytes(32, "big")
    return _keccak256(ECDSA_ADDRESS_DOMAIN + uncompressed_xy)[12:].hex()


def _matches_legacy_sec1_ecdsa_check(check_err: str) -> bool:
    """Return True iff `lighter-sdk >= 1.3.2` rejected a valid Testnet 33-byte SEC1 pubkey.

    `lighter-sdk` 1.3.2 (`lighter-go@b1223ce`) compares the 20-byte `LIGHTER_L2_ECDSA_V1`
    address against `/api/v1/apikeys`, whereas Testnet may still return the 33-byte compressed
    SEC1 public key for `key_type == 1` while ECDSA transaction signing itself is unchanged.
    """
    match = CHECK_MISMATCH_RE.search(check_err)
    if not match:
        return False
    own_addr, server_sec1 = match.group(1).lower(), match.group(2)
    derived = _derive_ecdsa_address_from_sec1(server_sec1)
    return derived == own_addr


def sanitize_text(text: str, sensitive: list[str] | None = None) -> str:
    """Redact any sensitive identifiers (account index, L1 address, keys, tokens) from output."""
    out = text
    for secret in sensitive or []:
        if secret and len(secret) >= 2:
            out = out.replace(secret, "[REDACTED]")
    out = re.sub(r"0x[0-9a-fA-F]{40,}", "[REDACTED_HEX]", out)
    return out


def format_balance_before(balance_before: Decimal) -> str:
    return f"balance_before={balance_before:.6f} USDC"


def format_balance_summary(balance_before: Decimal, balance_after: Decimal) -> str:
    spent = balance_before - balance_after
    return (
        f"balance_before={balance_before:.6f} USDC | "
        f"balance_after={balance_after:.6f} USDC | "
        f"spent={spent:.6f} USDC"
    )


def should_allow_pay(balance_before: Decimal) -> bool:
    return balance_before >= MIN_PAY_BALANCE_USDC


def _require_int(params: dict[str, Any], key: str) -> int:
    if key not in params or isinstance(params[key], bool) or not isinstance(params[key], int):
        raise GuardError(f"parameter '{key}' must be an integer")
    return params[key]


def _check_far_from_price(price: int, ref_price: int, is_ask: int, label: str) -> None:
    if price <= 0 or ref_price <= 0:
        raise GuardError(f"{label}: price and ref_price must be positive")
    if is_ask not in (0, 1):
        raise GuardError(f"{label}: is_ask must be 0 or 1")
    if is_ask == 0:
        # Resting bid must be at least 15% below reference price.
        if price * 100 > ref_price * 85:
            raise GuardError(
                f"{label}: resting bid price {price} is too close to ref_price {ref_price} "
                f"(must be <= 85% of ref_price)"
            )
    else:
        # Resting ask must be at least 15% above reference price.
        if price * 100 < ref_price * 115:
            raise GuardError(
                f"{label}: resting ask price {price} is too close to ref_price {ref_price} "
                f"(must be >= 115% of ref_price)"
            )


def _check_short_expiry(order_expiry: int, now_ms: int, label: str) -> None:
    delta = order_expiry - now_ms
    if delta <= 0 or delta > MAX_RESTING_EXPIRY_MS:
        raise GuardError(
            f"{label}: order_expiry delta {delta}ms must be within (0, {MAX_RESTING_EXPIRY_MS}]ms"
        )


def validate_sign_request(
    op: str,
    params: dict[str, Any],
    *,
    ephemeral: bool,
    now_ms: int,
) -> None:
    """Enforce hard safety guards on every signing request."""
    if op not in ALL_SIGN_OPS:
        raise GuardError(f"unsupported sign op '{op}'")

    if op in EPHEMERAL_ONLY_OPS:
        if not ephemeral:
            raise GuardError(
                f"op '{op}' is a high-risk refusal and MUST be signed with --ephemeral "
                f"(never with the CI account key)"
            )
        return

    if op in CI_SIGNER_BENIGN_REFUSAL_OPS:
        if not ephemeral:
            pool_idx = _require_int(params, "pool_index")
            if pool_idx != NONEXISTENT_POOL_INDEX:
                raise GuardError(
                    f"op '{op}' with CI signer must target NONEXISTENT_POOL_INDEX "
                    f"({NONEXISTENT_POOL_INDEX}), got {pool_idx}"
                )
        return

    if op == "cancel_all_orders":
        tif = _require_int(params, "time_in_force")
        ts_ms = _require_int(params, "timestamp_ms")
        if tif != 0 or ts_ms != 0:
            raise GuardError(
                "cancel_all_orders only permits IMMEDIATE (time_in_force=0, timestamp_ms=0)"
            )
        return

    if op == "create_order_resting":
        _require_int(params, "market_index")
        _require_int(params, "client_order_index")
        base_amount = _require_int(params, "base_amount")
        price = _require_int(params, "price")
        ref_price = _require_int(params, "ref_price")
        is_ask = _require_int(params, "is_ask")
        order_type = _require_int(params, "order_type")
        tif = _require_int(params, "time_in_force")
        reduce_only = _require_int(params, "reduce_only")
        order_expiry = _require_int(params, "order_expiry")
        if base_amount <= 0:
            raise GuardError("create_order_resting: base_amount must be > 0")
        if order_type != 0:
            raise GuardError("create_order_resting: order_type must be 0 (LIMIT)")
        if tif != 2:
            raise GuardError("create_order_resting: time_in_force must be 2 (POST_ONLY)")
        if reduce_only != 0:
            raise GuardError("create_order_resting: reduce_only must be 0")
        _check_far_from_price(price, ref_price, is_ask, "create_order_resting")
        _check_short_expiry(order_expiry, now_ms, "create_order_resting")
        return

    if op == "create_order_ioc":
        _require_int(params, "market_index")
        _require_int(params, "client_order_index")
        base_amount = _require_int(params, "base_amount")
        price = _require_int(params, "price")
        is_ask = _require_int(params, "is_ask")
        order_type = _require_int(params, "order_type")
        tif = _require_int(params, "time_in_force")
        reduce_only = _require_int(params, "reduce_only")
        order_expiry = _require_int(params, "order_expiry")
        size_decimals = _require_int(params, "size_decimals")
        price_decimals = _require_int(params, "price_decimals")
        if base_amount <= 0 or price <= 0:
            raise GuardError("create_order_ioc: base_amount and price must be > 0")
        if is_ask not in (0, 1) or reduce_only not in (0, 1):
            raise GuardError("create_order_ioc: is_ask and reduce_only must be 0 or 1")
        if order_type not in (0, 1):
            raise GuardError("create_order_ioc: order_type must be 0 (LIMIT) or 1 (MARKET)")
        if tif != 0:
            raise GuardError("create_order_ioc: time_in_force must be 0 (IOC)")
        if order_expiry != 0:
            raise GuardError("create_order_ioc: order_expiry must be 0")
        if not (0 <= size_decimals <= 12 and 0 <= price_decimals <= 12):
            raise GuardError("create_order_ioc: decimals out of range")
        notional = (Decimal(base_amount) / (Decimal(10) ** size_decimals)) * (
            Decimal(price) / (Decimal(10) ** price_decimals)
        )
        if notional > MAX_IOC_NOTIONAL_USD:
            raise GuardError(
                f"create_order_ioc: notional {notional:.4f} USD exceeds cap "
                f"{MAX_IOC_NOTIONAL_USD} USD"
            )
        return

    if op == "modify_order":
        _require_int(params, "market_index")
        order_index = _require_int(params, "order_index")
        base_amount = _require_int(params, "base_amount")
        price = _require_int(params, "price")
        ref_price = _require_int(params, "ref_price")
        is_ask = _require_int(params, "is_ask")
        if order_index <= 0 or base_amount <= 0:
            raise GuardError("modify_order: order_index and base_amount must be > 0")
        _check_far_from_price(price, ref_price, is_ask, "modify_order")
        return

    if op == "cancel_order":
        _require_int(params, "market_index")
        order_index = _require_int(params, "order_index")
        if order_index <= 0:
            raise GuardError("cancel_order: order_index must be > 0")
        return

    if op == "create_grouped_orders":
        grouping_type = _require_int(params, "grouping_type")
        ref_price = _require_int(params, "ref_price")
        orders = params.get("orders")
        if grouping_type != 1:
            raise GuardError("create_grouped_orders: only grouping_type=1 (OTO) is permitted")
        if not isinstance(orders, list) or len(orders) != 2:
            raise GuardError("create_grouped_orders: OTO requires exactly 2 legs")
        parent, child = orders[0], orders[1]
        if not isinstance(parent, dict) or not isinstance(child, dict):
            raise GuardError("create_grouped_orders: legs must be objects")
        p_type = _require_int(parent, "order_type")
        p_tif = _require_int(parent, "time_in_force")
        p_ro = _require_int(parent, "reduce_only")
        p_ask = _require_int(parent, "is_ask")
        p_price = _require_int(parent, "price")
        p_base = _require_int(parent, "base_amount")
        p_exp = _require_int(parent, "order_expiry")
        if p_type != 0 or p_tif != 2 or p_ro != 0 or p_base <= 0:
            raise GuardError(
                "create_grouped_orders: parent leg must be LIMIT POST_ONLY non-reduce-only with base_amount > 0"
            )
        _check_far_from_price(p_price, ref_price, p_ask, "create_grouped_orders[0]")
        _check_short_expiry(p_exp, now_ms, "create_grouped_orders[0]")

        c_type = _require_int(child, "order_type")
        c_ro = _require_int(child, "reduce_only")
        c_ask = _require_int(child, "is_ask")
        c_base = _require_int(child, "base_amount")
        c_exp = _require_int(child, "order_expiry")
        if c_type not in (2, 3, 4, 5) or c_ro != 1 or c_ask == p_ask or c_base != 0:
            raise GuardError(
                "create_grouped_orders: child leg must be opposite-side reduce-only SL/TP with base_amount == 0"
            )
        _check_short_expiry(c_exp, now_ms, "create_grouped_orders[1]")
        return

    if op == "update_leverage":
        _require_int(params, "market_index")
        fraction = _require_int(params, "initial_margin_fraction")
        margin_mode = _require_int(params, "margin_mode")
        if margin_mode not in (0, 1):
            raise GuardError("update_leverage: margin_mode must be 0 (Cross) or 1 (Isolated)")
        if not (100 <= fraction <= 10_000):
            raise GuardError("update_leverage: initial_margin_fraction must be in 100..=10000")
        return

    if op == "update_margin":
        _require_int(params, "market_index")
        usdc_amount = _require_int(params, "usdc_amount")
        direction = _require_int(params, "direction")
        if direction not in (0, 1):
            raise GuardError("update_margin: direction must be 0 (Remove) or 1 (Add)")
        if not (1 <= usdc_amount <= MAX_UPDATE_MARGIN_UNITS):
            raise GuardError(
                f"update_margin: usdc_amount {usdc_amount} exceeds 1.0 USDC cap "
                f"({MAX_UPDATE_MARGIN_UNITS})"
            )
        return

    raise GuardError(f"unhandled op '{op}'")


def _parse_decimal(value: Any, field: str) -> Decimal:
    try:
        return Decimal(str(value))
    except (InvalidOperation, ValueError) as exc:
        raise RuntimeError(f"invalid decimal for {field}: {value!r}") from exc


def _imf_pct_to_ticks(imf_pct_str: Any) -> int:
    return int((_parse_decimal(imf_pct_str, "initial_margin_fraction") * Decimal(100)).to_integral_value())


def evaluate_post_run_state(
    snapshot: dict[str, Any],
    after_account: dict[str, Any],
    after_metadata: dict[str, Any],
    after_tokens: list[dict[str, Any]],
) -> tuple[Decimal, Decimal, list[str]]:
    """Evaluate all post-run money and cleanliness invariants.

    Returns `(balance_before, balance_after, violations)`.
    """
    violations: list[str] = []
    balance_before = _parse_decimal(snapshot["balance_before"], "balance_before")
    balance_after = _parse_decimal(after_account["total_asset_value"], "total_asset_value")
    spent = balance_before - balance_after
    if spent > MAX_ALLOWED_SPENT_USDC:
        violations.append(
            f"account spent {spent:.6f} USDC, exceeding {MAX_ALLOWED_SPENT_USDC} USDC limit"
        )

    for pos in after_account.get("positions") or []:
        size = _parse_decimal(pos.get("position", "0"), "position")
        if size != 0:
            violations.append(
                f"open perpetual position remains on market_id={pos.get('market_id')} "
                f"(size={size})"
            )

    for bo_pos in after_account.get("bo_positions") or []:
        size = _parse_decimal(bo_pos.get("size", "0"), "bo_position.size")
        if size != 0:
            violations.append(
                f"open binary-options position remains on market_id={bo_pos.get('market_id')} "
                f"(size={size})"
            )

    total_orders = int(after_account.get("total_order_count") or 0)
    pending_orders = int(after_account.get("pending_order_count") or 0)
    if total_orders != 0 or pending_orders != 0:
        violations.append(
            f"orders remain open after cleanup (total_order_count={total_orders}, "
            f"pending_order_count={pending_orders})"
        )

    before_meta = snapshot.get("metadata") or {}
    for key in ("name", "description", "color"):
        if str(after_metadata.get(key, "")) != str(before_meta.get(key, "")):
            violations.append(f"account metadata field '{key}' was not restored to pre-run value")

    after_positions_by_mkt: dict[str, dict[str, Any]] = {
        str(p["market_id"]): p for p in (after_account.get("positions") or []) if "market_id" in p
    }
    for mkt_id_str, expected in (snapshot.get("tracked_markets") or {}).items():
        pos = after_positions_by_mkt.get(str(mkt_id_str))
        if pos is None:
            continue
        got_imf = _imf_pct_to_ticks(pos.get("initial_margin_fraction", "0"))
        got_mode = int(pos.get("margin_mode", 0))
        exp_imf = int(expected["initial_margin_fraction"])
        exp_mode = int(expected["margin_mode"])
        if got_imf != exp_imf or got_mode != exp_mode:
            violations.append(
                f"market_id={mkt_id_str} margin settings not restored "
                f"(expected imf={exp_imf} mode={exp_mode}, got imf={got_imf} mode={got_mode})"
            )

    for tok in after_tokens:
        name = str(tok.get("name", ""))
        revoked = bool(tok.get("revoked", False))
        if name.startswith(EPHEMERAL_TOKEN_PREFIX) and not revoked:
            violations.append(
                f"ephemeral read-only API token id={tok.get('token_id')} was not revoked"
            )

    return balance_before, balance_after, violations


# ---------------------------------------------------------------------------
# Network / Lighter REST & SDK helpers (only imported/invoked in live commands)
# ---------------------------------------------------------------------------


def _http_json(
    method: str,
    path: str,
    *,
    query: dict[str, Any] | None = None,
    form: dict[str, Any] | None = None,
    auth_token: str | None = None,
    sensitive: list[str] | None = None,
) -> dict[str, Any]:
    url = f"{TESTNET_URL}{path}"
    if query:
        url = f"{url}?{urllib.parse.urlencode(query)}"
    data = urllib.parse.urlencode(form).encode("utf-8") if form is not None else None
    headers = {"Accept": "application/json"}
    if data is not None:
        headers["Content-Type"] = "application/x-www-form-urlencoded"
    if auth_token:
        headers["Authorization"] = auth_token
    req = urllib.request.Request(url, data=data, headers=headers, method=method)
    try:
        with urllib.request.urlopen(req, timeout=20) as resp:
            return json.loads(resp.read().decode("utf-8"))
    except urllib.error.HTTPError as exc:
        raw_body = exc.read().decode("utf-8", errors="replace")
        try:
            return json.loads(raw_body)
        except json.JSONDecodeError as dec_err:
            safe = sanitize_text(raw_body[:200], sensitive)
            raise RuntimeError(f"HTTP {exc.code} on {path}: {safe}") from dec_err


def fetch_next_nonce(account_index: int, api_key_index: int, sensitive: list[str]) -> int:
    payload = _http_json(
        "GET",
        "/api/v1/nextNonce",
        query={"account_index": account_index, "api_key_index": api_key_index},
        sensitive=sensitive,
    )
    if payload.get("code") != 200 or "nonce" not in payload:
        raise RuntimeError(
            f"unexpected nextNonce response: {sanitize_text(json.dumps(payload), sensitive)}"
        )
    return int(payload["nonce"])


def fetch_account(account_index: int, sensitive: list[str]) -> dict[str, Any]:
    payload = _http_json(
        "GET",
        "/api/v1/account",
        query={"by": "index", "value": account_index},
        sensitive=sensitive,
    )
    accounts = payload.get("accounts") or []
    if payload.get("code") != 200 or not accounts:
        raise RuntimeError(
            f"unexpected account response: {sanitize_text(json.dumps(payload), sensitive)}"
        )
    return accounts[0]


def fetch_account_metadata(
    account_index: int, auth_token: str, sensitive: list[str]
) -> dict[str, str]:
    payload = _http_json(
        "GET",
        "/api/v1/accountMetadata",
        query={"by": "index", "value": account_index},
        auth_token=auth_token,
        sensitive=sensitive,
    )
    metas = payload.get("account_metadatas") or []
    if payload.get("code") != 200 or not metas:
        raise RuntimeError(
            f"unexpected accountMetadata response: {sanitize_text(json.dumps(payload), sensitive)}"
        )
    meta = metas[0]
    sub = meta.get("metadata") or {}
    return {
        "name": str(meta.get("name") or ""),
        "description": str(meta.get("description") or ""),
        "color": str(sub.get("color") or ""),
    }


def fetch_api_tokens(
    account_index: int, auth_token: str, sensitive: list[str]
) -> list[dict[str, Any]]:
    payload = _http_json(
        "GET",
        "/api/v1/tokens",
        query={"account_index": account_index},
        auth_token=auth_token,
        sensitive=sensitive,
    )
    if payload.get("code") != 200:
        raise RuntimeError(
            f"unexpected tokens response: {sanitize_text(json.dumps(payload), sensitive)}"
        )
    return list(payload.get("api_tokens") or [])


def submit_tx_and_wait(
    tx_type: int,
    tx_info: str,
    sensitive: list[str],
    *,
    price_protection: bool = True,
    timeout_sec: float = 20.0,
) -> dict[str, Any]:
    resp = _http_json(
        "POST",
        "/api/v1/sendTx",
        form={
            "tx_type": str(tx_type),
            "tx_info": tx_info,
            "price_protection": "true" if price_protection else "false",
        },
        sensitive=sensitive,
    )
    if resp.get("code") != 200 or not resp.get("tx_hash"):
        raise RuntimeError(
            f"sendTx (tx_type={tx_type}) failed: {sanitize_text(json.dumps(resp), sensitive)}"
        )
    tx_hash = str(resp["tx_hash"])
    deadline = time.monotonic() + timeout_sec
    last_tx: dict[str, Any] = {}
    while time.monotonic() < deadline:
        time.sleep(1.0)
        tx = _http_json(
            "GET",
            "/api/v1/tx",
            query={"by": "hash", "value": tx_hash},
            sensitive=sensitive,
        )
        last_tx = tx
        status = tx.get("status")
        if status in (0, 2):
            return tx
    raise RuntimeError(
        f"tx {tx_hash} did not settle within {timeout_sec}s (last status={last_tx.get('status')})"
    )


def write_github_env(env_path: str, name: str, value: str, *, mask: bool = False) -> None:
    if mask and value:
        print(f"::add-mask::{value}", flush=True)
    delimiter = f"LIGHTERCURL_EOF_{secrets.token_hex(12)}"
    with open(env_path, "a", encoding="utf-8") as fh:
        fh.write(f"{name}<<{delimiter}\n{value}\n{delimiter}\n")


def _load_ci_env() -> tuple[str, int, int, list[str]]:
    private_key = os.environ["LIGHTERCURL_TESTNET_API_PRIVATE_KEY"].strip()
    if private_key.startswith(("0x", "0X")):
        private_key = private_key[2:]
    account_index_str = os.environ["LIGHTERCURL_TESTNET_ACCOUNT_INDEX"].strip()
    account_index = int(account_index_str)
    api_key_index = int(os.environ.get("LIGHTERCURL_TESTNET_API_KEY_INDEX", "4"))
    sensitive = [private_key, account_index_str]
    if os.environ.get("LIGHTERCURL_TESTNET_AUTH_TOKEN"):
        sensitive.append(os.environ["LIGHTERCURL_TESTNET_AUTH_TOKEN"])
    return private_key, account_index, api_key_index, sensitive


async def _make_ci_signer(
    private_key: str, account_index: int, api_key_index: int, *, verify: bool = False
) -> Any:
    import lighter

    signer = lighter.SignerClient(
        url=TESTNET_URL,
        account_index=account_index,
        api_private_keys={api_key_index: private_key},
    )
    if verify:
        check_err = signer.check_client()
        if inspect.isawaitable(check_err):
            check_err = await check_err
        if check_err:
            if _matches_legacy_sec1_ecdsa_check(str(check_err)):
                print(
                    "Verified ECDSA key matches Testnet 33-byte SEC1 pubkey via "
                    "LIGHTER_L2_ECDSA_V1 address derivation."
                )
            else:
                await _close_signer(signer)
                raise RuntimeError(f"SignerClient check_client failed: {check_err}")
    return signer


def _make_ephemeral_signer(
    account_index: int,
    api_key_index: int = EPHEMERAL_API_KEY_INDEX,
    *,
    schnorr: bool = False,
) -> tuple[Any, str, bytes, str, str | None]:
    """Create a local-only `SignerClient` backed by a fresh random key (zero network calls).

    Returns `(client, eph_eth_priv_hex, eph_ecdsa_pub_sec1, eph_l1_addr, eph_schnorr_pub_hex)`.
    """
    import lighter
    from lighter import signer_client as sc

    eph_eth_priv_hex, eph_pub_sec1, eph_l1_addr = _generate_ephemeral_secp256k1()
    client = object.__new__(lighter.SignerClient)
    client.url = TESTNET_URL
    client.chain_id = TESTNET_CHAIN_ID
    client.account_index = account_index
    client.api_client = None
    client.nonce_manager = None
    if hasattr(sc, "get_signer"):
        client.signer = sc.get_signer()
    elif hasattr(sc, "initialize_signer"):
        client.signer = sc.initialize_signer()
    else:
        raise RuntimeError(
            "lighter.signer_client exposes neither get_signer nor initialize_signer"
        )

    eph_schnorr_pub: str | None = None
    if schnorr:
        gen_schnorr = getattr(sc, "create_schnorr_api_key", None) or getattr(
            lighter, "create_schnorr_api_key", None
        )
        if gen_schnorr is None:
            raise RuntimeError("lighter-sdk does not expose create_schnorr_api_key")
        s_priv, s_pub, s_err = gen_schnorr()
        if s_err or not s_priv or not s_pub:
            raise RuntimeError(f"create_schnorr_api_key failed: {s_err}")
        l2_priv = s_priv[2:] if s_priv.lower().startswith("0x") else s_priv
        eph_schnorr_pub = s_pub[2:] if s_pub.lower().startswith("0x") else s_pub
        client.api_key_dict = {api_key_index: l2_priv}
    else:
        client.api_key_dict = {api_key_index: eph_eth_priv_hex}

    client.create_client(api_key_index)
    return client, eph_eth_priv_hex, eph_pub_sec1, eph_l1_addr, eph_schnorr_pub


async def _close_signer(signer: Any) -> None:
    if getattr(signer, "api_client", None) is None:
        return
    close_res = signer.close()
    if inspect.isawaitable(close_res):
        await close_res


def _synthetic_sig_b64() -> str:
    return base64.b64encode(secrets.token_bytes(64)).decode("ascii")


def _sign_with_client(
    signer: Any,
    op: str,
    params: dict[str, Any],
    nonce: int,
    account_index: int,
    api_key_index: int,
    eph_priv_hex: str | None,
    eph_pub_sec1: bytes | None,
    eph_schnorr_pub: str | None = None,
) -> tuple[int, str]:
    import lighter
    from lighter import signer_client as sc

    now_ms = int(time.time() * 1000)
    expired_at = now_ms + 300_000

    if op == "cancel_all_orders":
        tx_type, tx_info, _h, err = signer.sign_cancel_all_orders(
            time_in_force=0,
            timestamp_ms=0,
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op in ("create_order_resting", "create_order_ioc"):
        tx_type, tx_info, _h, err = signer.sign_create_order(
            market_index=int(params["market_index"]),
            client_order_index=int(params["client_order_index"]),
            base_amount=int(params["base_amount"]),
            price=int(params["price"]),
            is_ask=bool(params["is_ask"]),
            order_type=int(params["order_type"]),
            time_in_force=int(params["time_in_force"]),
            reduce_only=bool(params["reduce_only"]),
            trigger_price=int(params.get("trigger_price", 0)),
            order_expiry=int(params["order_expiry"]),
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "modify_order":
        tx_type, tx_info, _h, err = signer.sign_modify_order(
            market_index=int(params["market_index"]),
            order_index=int(params["order_index"]),
            base_amount=int(params["base_amount"]),
            price=int(params["price"]),
            trigger_price=int(params.get("trigger_price", 0)),
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "cancel_order":
        tx_type, tx_info, _h, err = signer.sign_cancel_order(
            market_index=int(params["market_index"]),
            order_index=int(params["order_index"]),
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "create_grouped_orders":
        req_cls = sc.CreateOrderTxReq
        reqs = [
            req_cls(
                MarketIndex=int(leg["market_index"]),
                ClientOrderIndex=int(leg.get("client_order_index", 0)),
                BaseAmount=int(leg["base_amount"]),
                Price=int(leg["price"]),
                IsAsk=int(leg["is_ask"]),
                Type=int(leg["order_type"]),
                TimeInForce=int(leg["time_in_force"]),
                ReduceOnly=int(leg["reduce_only"]),
                TriggerPrice=int(leg.get("trigger_price", 0)),
                OrderExpiry=int(leg["order_expiry"]),
            )
            for leg in params["orders"]
        ]
        tx_type, tx_info, _h, err = signer.sign_create_grouped_orders(
            grouping_type=int(params["grouping_type"]),
            orders=reqs,
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "update_leverage":
        tx_type, tx_info, _h, err = signer.sign_update_leverage(
            market_index=int(params["market_index"]),
            fraction=int(params["initial_margin_fraction"]),
            margin_mode=int(params["margin_mode"]),
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "update_margin":
        tx_type, tx_info, _h, err = signer.sign_update_margin(
            market_index=int(params["market_index"]),
            usdc_amount=int(params["usdc_amount"]),
            direction=int(params["direction"]),
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "change_pub_key":
        assert eph_priv_hex is not None and eph_schnorr_pub is not None
        # 40-byte Schnorr public key (`0x` + 80 hex chars) triggers SignChangePubKey (tx_type = 8).
        tx_type, tx_info, _h, err = signer.sign_change_api_key(
            eth_private_key=eph_priv_hex,
            new_pubkey="0x" + eph_schnorr_pub,
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "change_ecdsa_pub_key":
        assert eph_priv_hex is not None and eph_pub_sec1 is not None
        # 33-byte compressed SEC1 pubkey (`0x` + 66 hex chars) triggers SignChangeECDSAPubKey (tx_type = 54).
        tx_type, tx_info, _h, err = signer.sign_change_api_key(
            eth_private_key=eph_priv_hex,
            new_pubkey="0x" + eph_pub_sec1.hex(),
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "create_sub_account":
        tx_type, tx_info, _h, err = signer.sign_create_sub_account(
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "create_public_pool":
        tx_type, tx_info, _h, err = signer.sign_create_public_pool(
            operator_fee=int(params.get("operator_fee", 10_000)),
            initial_total_shares=int(params.get("initial_total_shares", 1_000)),
            min_operator_share_rate=int(params.get("min_operator_share_rate", 500)),
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "update_public_pool":
        tx_type, tx_info, _h, err = signer.sign_update_public_pool(
            public_pool_index=int(params.get("pool_index", NONEXISTENT_POOL_INDEX)),
            status=int(params.get("status", 1)),
            operator_fee=int(params.get("operator_fee", 10_000)),
            min_operator_share_rate=int(params.get("min_operator_share_rate", 500)),
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "transfer":
        assert eph_priv_hex is not None
        tx_type, tx_info, _h, err = signer.sign_transfer(
            eth_private_key=eph_priv_hex,
            to_account_index=int(params.get("to_account_index", NONEXISTENT_POOL_INDEX)),
            asset_id=int(params.get("asset_id", 3)),
            route_from=int(params.get("route_from", 0)),
            route_to=int(params.get("route_to", 0)),
            usdc_amount=int(params.get("amount", 1)),
            fee=int(params.get("fee", 0)),
            memo=str(params.get("memo", "0" * 32)),
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "withdraw":
        tx_type, tx_info, _h, err = signer.sign_withdraw(
            asset_index=int(params.get("asset_index", 3)),
            route_type=int(params.get("route_type", 0)),
            amount=int(params.get("amount", 1)),
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "mint_shares":
        tx_type, tx_info, _h, err = signer.sign_mint_shares(
            public_pool_index=int(params.get("pool_index", NONEXISTENT_POOL_INDEX)),
            share_amount=int(params.get("share_amount", 1)),
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "burn_shares":
        tx_type, tx_info, _h, err = signer.sign_burn_shares(
            public_pool_index=int(params.get("pool_index", NONEXISTENT_POOL_INDEX)),
            share_amount=int(params.get("share_amount", 1)),
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "stake_assets":
        tx_type, tx_info, _h, err = signer.sign_stake_assets(
            staking_pool_index=int(params.get("pool_index", NONEXISTENT_POOL_INDEX)),
            share_amount=int(params.get("share_amount", 1)),
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "unstake_assets":
        tx_type, tx_info, _h, err = signer.sign_unstake_assets(
            staking_pool_index=int(params.get("pool_index", NONEXISTENT_POOL_INDEX)),
            share_amount=int(params.get("share_amount", 1)),
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "update_account_config":
        if hasattr(signer, "sign_update_account_config"):
            tx_type, tx_info, _h, err = signer.sign_update_account_config(
                account_trading_mode=int(params.get("account_trading_mode", 0)),
                nonce=nonce,
                api_key_index=api_key_index,
            )
        else:
            tx_type, err = 41, None
            tx_info = json.dumps(
                {
                    "AccountIndex": account_index,
                    "ApiKeyIndex": api_key_index,
                    "AccountTradingMode": int(params.get("account_trading_mode", 0)),
                    "ExpiredAt": expired_at,
                    "Nonce": nonce,
                    "Sig": _synthetic_sig_b64(),
                },
                separators=(",", ":"),
            )
    elif op == "update_account_asset_config":
        if hasattr(signer, "sign_update_account_asset_config"):
            tx_type, tx_info, _h, err = signer.sign_update_account_asset_config(
                asset_index=int(params.get("asset_index", 1)),
                asset_margin_mode=int(params.get("asset_margin_mode", 0)),
                nonce=nonce,
                api_key_index=api_key_index,
            )
        else:
            tx_type, err = 42, None
            tx_info = json.dumps(
                {
                    "AccountIndex": account_index,
                    "ApiKeyIndex": api_key_index,
                    "AssetIndex": int(params.get("asset_index", 1)),
                    "AssetMarginMode": int(params.get("asset_margin_mode", 0)),
                    "ExpiredAt": expired_at,
                    "Nonce": nonce,
                    "Sig": _synthetic_sig_b64(),
                },
                separators=(",", ":"),
            )
    elif op == "approve_integrator":
        assert eph_priv_hex is not None
        tx_type, tx_info, _h, err = signer.sign_approve_integrator(
            eth_private_key=eph_priv_hex,
            integrator_account_index=int(
                params.get("integrator_account_index", NONEXISTENT_POOL_INDEX)
            ),
            max_perps_taker_fee=int(params.get("max_perps_taker_fee", 100)),
            max_perps_maker_fee=int(params.get("max_perps_maker_fee", 100)),
            max_spot_taker_fee=int(params.get("max_spot_taker_fee", 100)),
            max_spot_maker_fee=int(params.get("max_spot_maker_fee", 100)),
            approval_expiry=expired_at,
            nonce=nonce,
            api_key_index=api_key_index,
        )
    elif op == "bo_create_market":
        sym = list(b"CI-PROBE".ljust(32, b"\x00"))
        tx_type, err = 49, None
        tx_info = json.dumps(
            {
                "AccountIndex": account_index,
                "ApiKeyIndex": api_key_index,
                "MarketIndex": 1,
                "MarketType": 2,
                "BaseAssetId": 0,
                "QuoteAssetId": 3,
                "StartTimestamp": now_ms + 60_000,
                "EndTimestamp": now_ms + 3_660_000,
                "SizeExtensionMultiplier": 1,
                "QuoteExtensionMultiplier": 1,
                "SettlementCap": 1_000_000,
                "SettlementType": 0,
                "DefaultPrice": 500_000,
                "TakerFee": 100,
                "MakerFee": 0,
                "MinBaseAmount": 1,
                "MinQuoteAmount": 1,
                "OrderQuoteLimit": 1_000_000,
                "OpenInterestLimit": 1_000_000,
                "IsFrozen": 0,
                "Symbol": sym,
                "SizeDecimals": 2,
                "PriceDecimals": 6,
                "ExpiredAt": expired_at,
                "Nonce": nonce,
                "Sig": _synthetic_sig_b64(),
            },
            separators=(",", ":"),
        )
    elif op == "bo_settle_market":
        tx_type, err = 50, None
        tx_info = json.dumps(
            {
                "AccountIndex": account_index,
                "ApiKeyIndex": api_key_index,
                "MarketIndex": 1,
                "PublicMarketIndex": 999_999,
                "SettlementPrice": 500_000,
                "IsRefund": 0,
                "ExpiredAt": expired_at,
                "Nonce": nonce,
                "Sig": _synthetic_sig_b64(),
            },
            separators=(",", ":"),
        )
    elif op == "bo_update_market":
        tx_type, err = 52, None
        tx_info = json.dumps(
            {
                "AccountIndex": account_index,
                "ApiKeyIndex": api_key_index,
                "MarketIndex": 1,
                "PublicMarketIndex": 999_999,
                "StartTimestamp": now_ms + 60_000,
                "EndTimestamp": now_ms + 3_660_000,
                "TakerFee": 100,
                "MakerFee": 0,
                "LiquidationFee": 0,
                "MinBaseAmount": 1,
                "MinQuoteAmount": 1,
                "OrderQuoteLimit": 1_000_000,
                "OpenInterestLimit": 1_000_000,
                "IsFrozen": 0,
                "ExpiredAt": expired_at,
                "Nonce": nonce,
                "Sig": _synthetic_sig_b64(),
            },
            separators=(",", ":"),
        )
    else:
        raise GuardError(f"unsupported op '{op}'")

    if err or not tx_info:
        raise RuntimeError(f"signer error for op '{op}': {err}")
    return int(tx_type), str(tx_info)


# ---------------------------------------------------------------------------
# Subcommand handlers
# ---------------------------------------------------------------------------


async def cmd_auth_token() -> int:
    private_key, account_index, api_key_index, sensitive = _load_ci_env()
    github_env = os.environ["GITHUB_ENV"]
    signer = await _make_ci_signer(private_key, account_index, api_key_index, verify=True)
    try:
        auth_token, auth_err = signer.create_auth_token_with_expiry(
            deadline=900,
            api_key_index=api_key_index,
        )
        if auth_err or not auth_token:
            raise RuntimeError(f"failed to create auth token: {sanitize_text(str(auth_err), sensitive)}")
    finally:
        await _close_signer(signer)

    write_github_env(github_env, "LIGHTERCURL_TESTNET_AUTH_TOKEN", str(auth_token), mask=True)
    print("Minted short-lived Testnet auth token (15m TTL).")
    return 0


def cmd_ephemeral_auth_token() -> int:
    account_index = int(os.environ["LIGHTERCURL_TESTNET_ACCOUNT_INDEX"].strip())
    signer, _eph_priv, eph_pub_sec1, eph_l1_addr, _schnorr = _make_ephemeral_signer(
        account_index, EPHEMERAL_API_KEY_INDEX
    )
    auth_token, auth_err = signer.create_auth_token_with_expiry(
        deadline=600,
        api_key_index=EPHEMERAL_API_KEY_INDEX,
    )
    if auth_err or not auth_token:
        raise RuntimeError(f"failed to create ephemeral auth token: {auth_err}")
    # Synthetic 65-byte L1 signature (v = 27) paired with the ephemeral address/key for refusal.
    fake_l1_sig = "0x" + secrets.token_hex(64) + "1b"
    print(
        json.dumps(
            {
                "auth_token": str(auth_token),
                "api_key_index": EPHEMERAL_API_KEY_INDEX,
                "l1_address": eph_l1_addr,
                "pub_key_hex": eph_pub_sec1.hex(),
                "l1_signature": fake_l1_sig,
            }
        )
    )
    return 0


async def cmd_cleanup(state_file: str | None) -> int:
    private_key, account_index, api_key_index, sensitive = _load_ci_env()
    signer = await _make_ci_signer(private_key, account_index, api_key_index, verify=False)
    try:
        auth_token = os.environ.get("LIGHTERCURL_TESTNET_AUTH_TOKEN", "").strip()
        if not auth_token:
            tok, tok_err = signer.create_auth_token_with_expiry(
                deadline=300, api_key_index=api_key_index
            )
            if tok_err or not tok:
                raise RuntimeError("cleanup: failed to mint temporary auth token")
            auth_token = str(tok)
            sensitive.append(auth_token)

        # 1. Cancel all resting and pending orders immediately.
        nonce = fetch_next_nonce(account_index, api_key_index, sensitive)
        tx_type, tx_info, _h, err = signer.sign_cancel_all_orders(
            time_in_force=0,
            timestamp_ms=0,
            nonce=nonce,
            api_key_index=api_key_index,
        )
        if err or not tx_info:
            raise RuntimeError(f"cleanup: failed to sign cancel_all_orders: {err}")
        submit_tx_and_wait(int(tx_type), str(tx_info), sensitive)
        print("Cleanup: submitted immediate cancel-all orders.")

        # 2. Close any non-zero perpetual position via reduce-only IOC.
        account = fetch_account(account_index, sensitive)
        closed_positions = 0
        for pos in account.get("positions") or []:
            size = _parse_decimal(pos.get("position", "0"), "position")
            if size == 0:
                continue
            mid = int(pos["market_id"])
            sign = int(pos.get("sign", 1))
            details_resp = _http_json(
                "GET", "/api/v1/orderBookDetails", query={"market_id": mid}, sensitive=sensitive
            )
            details = (details_resp.get("order_book_details") or [None])[0]
            if not details:
                raise RuntimeError(f"cleanup: orderBookDetails missing for market_id={mid}")
            size_dec = int(details["size_decimals"])
            price_dec = int(details["price_decimals"])
            ob = _http_json(
                "GET",
                "/api/v1/orderBookOrders",
                query={"market_id": mid, "limit": 5},
                sensitive=sensitive,
            )
            is_ask = sign > 0
            if is_ask:
                ref = _parse_decimal(
                    (ob.get("bids") or [{}])[0].get("price", details["mark_price"]), "bid"
                )
                limit_px = max(1, int(math.floor(float(ref * Decimal("0.96")) * (10**price_dec))))
            else:
                ref = _parse_decimal(
                    (ob.get("asks") or [{}])[0].get("price", details["mark_price"]), "ask"
                )
                limit_px = max(1, int(math.ceil(float(ref * Decimal("1.04")) * (10**price_dec))))
            base_scaled = max(1, int((abs(size) * (Decimal(10) ** size_dec)).to_integral_value()))
            nonce = fetch_next_nonce(account_index, api_key_index, sensitive)
            c_type, c_info, _ch, c_err = signer.sign_create_order(
                market_index=mid,
                client_order_index=int(time.time() * 1000) % (1 << 40),
                base_amount=base_scaled,
                price=limit_px,
                is_ask=is_ask,
                order_type=0,
                time_in_force=0,
                reduce_only=True,
                trigger_price=0,
                order_expiry=0,
                nonce=nonce,
                api_key_index=api_key_index,
            )
            if c_err or not c_info:
                raise RuntimeError(f"cleanup: failed to sign close order for market_id={mid}: {c_err}")
            submit_tx_and_wait(int(c_type), str(c_info), sensitive, price_protection=False)
            closed_positions += 1
        print(f"Cleanup: closed {closed_positions} open position(s).")

        # 3. Revoke any residual ci-live-ephemeral* read-only API tokens.
        revoked_count = 0
        for tok in fetch_api_tokens(account_index, auth_token, sensitive):
            name = str(tok.get("name", ""))
            if name.startswith(EPHEMERAL_TOKEN_PREFIX) and not bool(tok.get("revoked", False)):
                token_id = int(tok["token_id"])
                _http_json(
                    "POST",
                    "/api/v1/tokens/revoke",
                    form={"token_id": str(token_id), "account_index": str(account_index)},
                    auth_token=auth_token,
                    sensitive=sensitive,
                )
                revoked_count += 1
        print(f"Cleanup: revoked {revoked_count} ephemeral API token(s).")

        # 4. If a pre-run state snapshot exists, restore metadata and tracked market leverage.
        if state_file and os.path.exists(state_file):
            with open(state_file, "r", encoding="utf-8") as fh:
                snapshot = json.load(fh)

            before_meta = snapshot.get("metadata") or {}
            current_meta = fetch_account_metadata(account_index, auth_token, sensitive)
            if current_meta != before_meta:
                master_idx = int(snapshot.get("master_account_index", account_index))
                meta_payload = json.dumps(
                    {
                        "name": before_meta.get("name", ""),
                        "description": before_meta.get("description", ""),
                        "metadata": {"color": before_meta.get("color", "")},
                    },
                    separators=(",", ":"),
                )
                res = _http_json(
                    "POST",
                    "/api/v1/setAccountMetadata",
                    form={
                        "master_account_index": str(master_idx),
                        "target_account_index": str(account_index),
                        "api_key_index": str(api_key_index),
                        "metadata": meta_payload,
                    },
                    auth_token=auth_token,
                    sensitive=sensitive,
                )
                if res.get("code") != 200:
                    raise RuntimeError(
                        f"cleanup: failed to restore metadata: "
                        f"{sanitize_text(json.dumps(res), sensitive)}"
                    )
                print("Cleanup: restored pre-run account metadata.")

            account_after = fetch_account(account_index, sensitive)
            by_mkt = {
                str(p["market_id"]): p
                for p in (account_after.get("positions") or [])
                if "market_id" in p
            }
            restored_markets = 0
            for mkt_id_str, expected in (snapshot.get("tracked_markets") or {}).items():
                pos = by_mkt.get(str(mkt_id_str))
                exp_imf = int(expected["initial_margin_fraction"])
                exp_mode = int(expected["margin_mode"])
                if pos is not None:
                    got_imf = _imf_pct_to_ticks(pos.get("initial_margin_fraction", "0"))
                    got_mode = int(pos.get("margin_mode", 0))
                    if got_imf == exp_imf and got_mode == exp_mode:
                        continue
                nonce = fetch_next_nonce(account_index, api_key_index, sensitive)
                l_type, l_info, _lh, l_err = signer.sign_update_leverage(
                    market_index=int(mkt_id_str),
                    fraction=exp_imf,
                    margin_mode=exp_mode,
                    nonce=nonce,
                    api_key_index=api_key_index,
                )
                if l_err or not l_info:
                    raise RuntimeError(
                        f"cleanup: failed to sign leverage restore for market_id={mkt_id_str}: {l_err}"
                    )
                submit_tx_and_wait(int(l_type), str(l_info), sensitive)
                restored_markets += 1
            if restored_markets:
                print(f"Cleanup: restored leverage/margin mode on {restored_markets} market(s).")
    finally:
        await _close_signer(signer)
    return 0


def cmd_snapshot_before(state_file: str) -> int:
    account_index_str = os.environ["LIGHTERCURL_TESTNET_ACCOUNT_INDEX"].strip()
    account_index = int(account_index_str)
    auth_token = os.environ["LIGHTERCURL_TESTNET_AUTH_TOKEN"].strip()
    sensitive = [account_index_str, auth_token]

    account = fetch_account(account_index, sensitive)
    if account.get("l1_address"):
        sensitive.append(str(account["l1_address"]))
    meta = fetch_account_metadata(account_index, auth_token, sensitive)

    balance_before = _parse_decimal(account["total_asset_value"], "total_asset_value")
    master_index = account_index
    if account_index >= (1 << 47) and account.get("l1_address"):
        subs = _http_json(
            "GET",
            "/api/v1/accountsByL1Address",
            query={"l1_address": account["l1_address"]},
            sensitive=sensitive,
        )
        if subs.get("sub_accounts"):
            master_index = int(subs["sub_accounts"][0]["index"])

    # Fail fast if pre-run cleanup could not clear positions or open orders.
    for pos in account.get("positions") or []:
        if _parse_decimal(pos.get("position", "0"), "position") != 0:
            raise RuntimeError(
                f"pre-run state is dirty: open position remains on market_id={pos.get('market_id')}"
            )
    if int(account.get("total_order_count") or 0) != 0:
        raise RuntimeError("pre-run state is dirty: active orders remain after pre-run cleanup")

    snapshot = {
        "balance_before": str(balance_before),
        "master_account_index": master_index,
        "metadata": meta,
        "tracked_markets": {},
    }
    with open(state_file, "w", encoding="utf-8") as fh:
        json.dump(snapshot, fh, indent=2)

    print(format_balance_before(balance_before))
    allow_pay = should_allow_pay(balance_before)
    if not allow_pay:
        print(
            f"::warning::Testnet balance is below {MIN_PAY_BALANCE_USDC} USDC "
            f"({balance_before:.6f} USDC); skipping pay-a-little live fill tests."
        )
    github_output = os.environ.get("GITHUB_OUTPUT")
    if github_output:
        with open(github_output, "a", encoding="utf-8") as fh:
            fh.write(f"allow_pay={'true' if allow_pay else 'false'}\n")
    return 0


def cmd_verify_after(state_file: str) -> int:
    account_index_str = os.environ["LIGHTERCURL_TESTNET_ACCOUNT_INDEX"].strip()
    account_index = int(account_index_str)
    auth_token = os.environ["LIGHTERCURL_TESTNET_AUTH_TOKEN"].strip()
    sensitive = [account_index_str, auth_token]

    if not os.path.exists(state_file):
        print("FAIL: pre-run state snapshot file is missing; cannot verify balance delta.")
        return 1

    with open(state_file, "r", encoding="utf-8") as fh:
        snapshot = json.load(fh)

    account = fetch_account(account_index, sensitive)
    if account.get("l1_address"):
        sensitive.append(str(account["l1_address"]))
    after_meta = fetch_account_metadata(account_index, auth_token, sensitive)
    after_tokens = fetch_api_tokens(account_index, auth_token, sensitive)

    balance_before, balance_after, violations = evaluate_post_run_state(
        snapshot, account, after_meta, after_tokens
    )
    print(format_balance_summary(balance_before, balance_after))
    if violations:
        for violation in violations:
            print(f"::error::{sanitize_text(violation, sensitive)}")
        return 1
    print("Post-run verification passed: balance within 1.0 USDC cap and account state clean.")
    return 0


async def cmd_sign(op: str, nonce: int, ephemeral: bool, params_json: str) -> int:
    params = json.loads(params_json) if params_json else {}
    if not isinstance(params, dict):
        raise GuardError("--params-json must decode to a JSON object")
    now_ms = int(time.time() * 1000)
    validate_sign_request(op, params, ephemeral=ephemeral, now_ms=now_ms)

    account_index = int(os.environ["LIGHTERCURL_TESTNET_ACCOUNT_INDEX"].strip())
    if ephemeral:
        # NEVER read LIGHTERCURL_TESTNET_API_PRIVATE_KEY when ephemeral=True.
        signer, eph_priv, eph_pub, _eph_addr, eph_schnorr_pub = _make_ephemeral_signer(
            account_index,
            EPHEMERAL_API_KEY_INDEX,
            schnorr=(op == "change_pub_key"),
        )
        tx_type, tx_info = _sign_with_client(
            signer,
            op,
            params,
            nonce,
            account_index,
            EPHEMERAL_API_KEY_INDEX,
            eph_priv,
            eph_pub,
            eph_schnorr_pub,
        )
    else:
        private_key, account_index, api_key_index, _sensitive = _load_ci_env()
        signer = await _make_ci_signer(private_key, account_index, api_key_index, verify=False)
        try:
            tx_type, tx_info = _sign_with_client(
                signer,
                op,
                params,
                nonce,
                account_index,
                api_key_index,
                None,
                None,
            )
        finally:
            await _close_signer(signer)

    print(json.dumps({"tx_type": tx_type, "tx_info": tx_info}))
    return 0


# ---------------------------------------------------------------------------
# Offline self-test suite (no lighter-sdk import, no network, no secrets)
# ---------------------------------------------------------------------------


class MintTestnetTxSelfTest(unittest.TestCase):
    def test_ephemeral_only_ops_rejected_without_ephemeral_flag(self) -> None:
        now_ms = 1_800_000_000_000
        self.assertEqual(len(EPHEMERAL_ONLY_OPS), 14)
        for op in sorted(EPHEMERAL_ONLY_OPS):
            with self.assertRaises(GuardError, msg=f"{op} must fail without --ephemeral"):
                validate_sign_request(op, {}, ephemeral=False, now_ms=now_ms)
            # Succeeds when ephemeral=True.
            validate_sign_request(op, {}, ephemeral=True, now_ms=now_ms)

    def test_unknown_op_rejected(self) -> None:
        with self.assertRaises(GuardError):
            validate_sign_request("l2_steal_money", {}, ephemeral=False, now_ms=1_800_000_000_000)
        with self.assertRaises(GuardError):
            validate_sign_request("l2_steal_money", {}, ephemeral=True, now_ms=1_800_000_000_000)

    def test_ci_benign_refusals_require_nonexistent_pool(self) -> None:
        now_ms = 1_800_000_000_000
        llp = (1 << 48) - 2
        for op in sorted(CI_SIGNER_BENIGN_REFUSAL_OPS):
            with self.assertRaises(GuardError):
                validate_sign_request(op, {"pool_index": llp}, ephemeral=False, now_ms=now_ms)
            validate_sign_request(
                op, {"pool_index": NONEXISTENT_POOL_INDEX}, ephemeral=False, now_ms=now_ms
            )

    def test_cancel_all_guard(self) -> None:
        now_ms = 1_800_000_000_000
        validate_sign_request(
            "cancel_all_orders", {"time_in_force": 0, "timestamp_ms": 0}, ephemeral=False, now_ms=now_ms
        )
        with self.assertRaises(GuardError):
            validate_sign_request(
                "cancel_all_orders",
                {"time_in_force": 1, "timestamp_ms": now_ms + 60_000},
                ephemeral=False,
                now_ms=now_ms,
            )

    def test_resting_order_guard(self) -> None:
        now_ms = 1_800_000_000_000
        good = {
            "market_index": 0,
            "client_order_index": 123,
            "base_amount": 100,
            "price": 100_000,
            "ref_price": 200_000,
            "is_ask": 0,
            "order_type": 0,
            "time_in_force": 2,
            "reduce_only": 0,
            "order_expiry": now_ms + 300_000,
        }
        validate_sign_request("create_order_resting", good, ephemeral=False, now_ms=now_ms)

        # Reject non-PostOnly.
        bad_tif = dict(good, time_in_force=1)
        with self.assertRaises(GuardError):
            validate_sign_request("create_order_resting", bad_tif, ephemeral=False, now_ms=now_ms)

        # Reject > 10 min expiry.
        bad_exp = dict(good, order_expiry=now_ms + 600_001)
        with self.assertRaises(GuardError):
            validate_sign_request("create_order_resting", bad_exp, ephemeral=False, now_ms=now_ms)

        # Reject bid too close to market price (> 85% of ref_price).
        bad_px = dict(good, price=180_000)
        with self.assertRaises(GuardError):
            validate_sign_request("create_order_resting", bad_px, ephemeral=False, now_ms=now_ms)

        # Reject ask too close to market price (< 115% of ref_price).
        bad_ask = dict(good, is_ask=1, price=220_000)
        with self.assertRaises(GuardError):
            validate_sign_request("create_order_resting", bad_ask, ephemeral=False, now_ms=now_ms)

    def test_ioc_order_guard(self) -> None:
        now_ms = 1_800_000_000_000
        # 0.005 * 2000.00 = $10.00 (<= $25 cap).
        good = {
            "market_index": 0,
            "client_order_index": 456,
            "base_amount": 50,
            "price": 200_000,
            "is_ask": 0,
            "order_type": 0,
            "time_in_force": 0,
            "reduce_only": 0,
            "order_expiry": 0,
            "size_decimals": 4,
            "price_decimals": 2,
        }
        validate_sign_request("create_order_ioc", good, ephemeral=False, now_ms=now_ms)

        # Reject oversized notional ($40 > $25).
        too_big = dict(good, base_amount=200)
        with self.assertRaises(GuardError):
            validate_sign_request("create_order_ioc", too_big, ephemeral=False, now_ms=now_ms)

        # Reject non-zero order_expiry.
        bad_exp = dict(good, order_expiry=now_ms + 60_000)
        with self.assertRaises(GuardError):
            validate_sign_request("create_order_ioc", bad_exp, ephemeral=False, now_ms=now_ms)

    def test_update_margin_guard(self) -> None:
        now_ms = 1_800_000_000_000
        validate_sign_request(
            "update_margin",
            {"market_index": 0, "usdc_amount": 200_000, "direction": 1},
            ephemeral=False,
            now_ms=now_ms,
        )
        with self.assertRaises(GuardError):
            validate_sign_request(
                "update_margin",
                {"market_index": 0, "usdc_amount": 1_000_001, "direction": 1},
                ephemeral=False,
                now_ms=now_ms,
            )

    def test_grouped_orders_guard(self) -> None:
        now_ms = 1_800_000_000_000
        good = {
            "grouping_type": 1,
            "ref_price": 200_000,
            "orders": [
                {
                    "market_index": 0,
                    "client_order_index": 0,
                    "base_amount": 100,
                    "price": 100_000,
                    "is_ask": 0,
                    "order_type": 0,
                    "time_in_force": 2,
                    "reduce_only": 0,
                    "trigger_price": 0,
                    "order_expiry": now_ms + 300_000,
                },
                {
                    "market_index": 0,
                    "client_order_index": 0,
                    "base_amount": 0,
                    "price": 300_000,
                    "is_ask": 1,
                    "order_type": 5,
                    "time_in_force": 1,
                    "reduce_only": 1,
                    "trigger_price": 295_000,
                    "order_expiry": now_ms + 300_000,
                },
            ],
        }
        validate_sign_request("create_grouped_orders", good, ephemeral=False, now_ms=now_ms)
        bad = dict(good, grouping_type=2)
        with self.assertRaises(GuardError):
            validate_sign_request("create_grouped_orders", bad, ephemeral=False, now_ms=now_ms)

    def test_post_run_invariants_and_redaction(self) -> None:
        snapshot = {
            "balance_before": "250.000000",
            "metadata": {"name": "Desk", "description": "Test", "color": "#112233"},
            "tracked_markets": {"0": {"initial_margin_fraction": 500, "margin_mode": 0}},
        }
        clean_account = {
            "total_asset_value": "249.850000",
            "total_order_count": 0,
            "pending_order_count": 0,
            "positions": [
                {
                    "market_id": 0,
                    "position": "0.0000",
                    "initial_margin_fraction": "5.00",
                    "margin_mode": 0,
                }
            ],
            "bo_positions": [],
        }
        clean_meta = {"name": "Desk", "description": "Test", "color": "#112233"}
        clean_tokens = [{"token_id": 7, "name": "ci-live-ephemeral-1", "revoked": True}]

        before, after, violations = evaluate_post_run_state(
            snapshot, clean_account, clean_meta, clean_tokens
        )
        self.assertEqual(violations, [])
        summary = format_balance_summary(before, after)
        self.assertIn("balance_before=250.000000 USDC", summary)
        self.assertIn("balance_after=249.850000 USDC", summary)
        self.assertIn("spent=0.150000 USDC", summary)

        # > 1.0 USDC lost fails.
        lost_account = dict(clean_account, total_asset_value="248.990000")
        _, _, v_lost = evaluate_post_run_state(snapshot, lost_account, clean_meta, clean_tokens)
        self.assertTrue(any("exceeding" in v for v in v_lost))

        # Open position fails.
        pos_account = dict(
            clean_account,
            positions=[
                {
                    "market_id": 0,
                    "position": "0.0100",
                    "initial_margin_fraction": "5.00",
                    "margin_mode": 0,
                }
            ],
        )
        _, _, v_pos = evaluate_post_run_state(snapshot, pos_account, clean_meta, clean_tokens)
        self.assertTrue(any("open perpetual position" in v for v in v_pos))

        # Open order fails.
        ord_account = dict(clean_account, total_order_count=1)
        _, _, v_ord = evaluate_post_run_state(snapshot, ord_account, clean_meta, clean_tokens)
        self.assertTrue(any("orders remain open" in v for v in v_ord))

        # Changed metadata fails.
        bad_meta = dict(clean_meta, description="mutated")
        _, _, v_meta = evaluate_post_run_state(snapshot, clean_account, bad_meta, clean_tokens)
        self.assertTrue(any("metadata field 'description'" in v for v in v_meta))

        # Changed leverage / margin mode fails.
        lev_account = dict(
            clean_account,
            positions=[
                {
                    "market_id": 0,
                    "position": "0.0000",
                    "initial_margin_fraction": "10.00",
                    "margin_mode": 1,
                }
            ],
        )
        _, _, v_lev = evaluate_post_run_state(snapshot, lev_account, clean_meta, clean_tokens)
        self.assertTrue(any("margin settings not restored" in v for v in v_lev))

        # Unrevoked ephemeral token fails.
        bad_tokens = [{"token_id": 9, "name": "ci-live-ephemeral-2", "revoked": False}]
        _, _, v_tok = evaluate_post_run_state(snapshot, clean_account, clean_meta, bad_tokens)
        self.assertTrue(any("not revoked" in v for v in v_tok))

        # Low-balance threshold check.
        self.assertFalse(should_allow_pay(Decimal("99.99")))
        self.assertTrue(should_allow_pay(Decimal("100.00")))

        # Redaction check.
        redacted = sanitize_text(
            "acct=987654 addr=0x1234567890abcdef1234567890abcdef12345678 tok=secret_tok",
            ["987654", "secret_tok"],
        )
        self.assertNotIn("987654", redacted)
        self.assertNotIn("secret_tok", redacted)
        self.assertNotIn("0x1234567890", redacted)

    def test_ephemeral_secp256k1_and_legacy_ecdsa_check(self) -> None:
        priv_hex, comp, addr = _generate_ephemeral_secp256k1()
        self.assertEqual(len(priv_hex), 64)
        self.assertEqual(len(comp), 33)
        self.assertTrue(addr.startswith("0x") and len(addr) == 42)
        derived = _derive_ecdsa_address_from_sec1(comp.hex())
        self.assertIsNotNone(derived)
        assert derived is not None
        msg = f"ownPubKey: {derived} response: {comp.hex()}"
        self.assertTrue(_matches_legacy_sec1_ecdsa_check(msg))
        self.assertFalse(_matches_legacy_sec1_ecdsa_check("ownPubKey: 0000000000000000000000000000000000000000 response: " + comp.hex()))


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Lighter Testnet external signer & guard helper")
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="Run offline unit tests for signing guards, post-run checks, and redaction",
    )
    sub = parser.add_subparsers(dest="cmd")
    sub.add_parser("auth-token")
    sub.add_parser("ephemeral-auth-token")

    p_clean = sub.add_parser("cleanup")
    p_clean.add_argument("--state-file", default=None)

    p_before = sub.add_parser("snapshot-before")
    p_before.add_argument("--state-file", required=True)

    p_after = sub.add_parser("verify-after")
    p_after.add_argument("--state-file", required=True)

    p_sign = sub.add_parser("sign")
    p_sign.add_argument("--op", required=True)
    p_sign.add_argument("--nonce", type=int, required=True)
    p_sign.add_argument("--ephemeral", action="store_true")
    p_sign.add_argument("--params-json", default="{}")

    args = parser.parse_args(argv)
    if args.self_test:
        suite = unittest.defaultTestLoader.loadTestsFromTestCase(MintTestnetTxSelfTest)
        result = unittest.TextTestRunner(verbosity=2).run(suite)
        return 0 if result.wasSuccessful() else 1

    if args.cmd == "auth-token":
        return asyncio.run(cmd_auth_token())
    if args.cmd == "ephemeral-auth-token":
        return cmd_ephemeral_auth_token()
    if args.cmd == "cleanup":
        return asyncio.run(cmd_cleanup(args.state_file))
    if args.cmd == "snapshot-before":
        return cmd_snapshot_before(args.state_file)
    if args.cmd == "verify-after":
        return cmd_verify_after(args.state_file)
    if args.cmd == "sign":
        return asyncio.run(cmd_sign(args.op, args.nonce, args.ephemeral, args.params_json))

    parser.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main())
