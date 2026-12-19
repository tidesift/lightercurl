#!/usr/bin/env python3
"""External signer helper for `.github/workflows/testnet-live.yml`.

Uses Lighter's official `lighter-sdk` ONLY to mint a short-lived read auth token and two
zero-side-effect signed `L2CancelAllOrders` transactions (`time_in_force=0`, `time=0`) for a
dedicated Testnet account. All wire encoding, transport I/O, and `strict-serde` response decoding
are exercised by `lightercurl`'s Rust test suite (`lightercurl/tests/live_wire.rs`).
"""

import asyncio
import inspect
import json
import os
import re
import secrets
import sys
import urllib.request

import lighter

TESTNET_URL = "https://api.testnet.lighter.xyz"
SECP256K1_P = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEFFFFFC2F
ECDSA_ADDRESS_DOMAIN = b"LIGHTER_L2_ECDSA_V1"
CHECK_MISMATCH_RE = re.compile(
    r"ownPubKey:\s*(?:0x)?([0-9a-fA-F]{40})\s+response:\s*(?:0x)?([0-9a-fA-F]{66})\b"
)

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
            c = [state[x][0] ^ state[x][1] ^ state[x][2] ^ state[x][3] ^ state[x][4] for x in range(5)]
            d = [
                c[(x - 1) % 5] ^ (((c[(x + 1) % 5] << 1) | (c[(x + 1) % 5] >> 63)) & _U64_MASK)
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
                    state[x][y] = b[x][y] ^ ((~b[(x + 1) % 5][y] & _U64_MASK) & b[(x + 2) % 5][y])
            state[0][0] ^= rc
    out = bytearray()
    for i in range(4):
        out += state[i % 5][i // 5].to_bytes(8, "little")
    return bytes(out)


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


def fetch_next_nonce(account_index: int, api_key_index: int) -> int:
    url = (
        f"{TESTNET_URL}/api/v1/nextNonce"
        f"?account_index={account_index}&api_key_index={api_key_index}"
    )
    req = urllib.request.Request(url, headers={"Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=15) as resp:
        payload = json.loads(resp.read().decode("utf-8"))
    if payload.get("code") != 200 or "nonce" not in payload:
        raise RuntimeError(f"unexpected nextNonce response: {payload}")
    return int(payload["nonce"])


def write_github_env(env_path: str, name: str, value: str, *, mask: bool = False) -> None:
    if mask and value:
        print(f"::add-mask::{value}", flush=True)
    delimiter = f"LIGHTERCURL_EOF_{secrets.token_hex(12)}"
    with open(env_path, "a", encoding="utf-8") as fh:
        fh.write(f"{name}<<{delimiter}\n{value}\n{delimiter}\n")


async def main() -> int:
    private_key = os.environ["LIGHTERCURL_TESTNET_API_PRIVATE_KEY"].strip()
    if private_key.startswith(("0x", "0X")):
        private_key = private_key[2:]
    account_index = int(os.environ["LIGHTERCURL_TESTNET_ACCOUNT_INDEX"])
    api_key_index = int(os.environ.get("LIGHTERCURL_TESTNET_API_KEY_INDEX", "4"))
    github_env = os.environ["GITHUB_ENV"]

    signer = lighter.SignerClient(
        url=TESTNET_URL,
        account_index=account_index,
        api_private_keys={api_key_index: private_key},
    )
    try:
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
                raise RuntimeError(f"SignerClient check_client failed: {check_err}")

        auth_token, auth_err = signer.create_auth_token_with_expiry(
            deadline=600,
            api_key_index=api_key_index,
        )
        if auth_err or not auth_token:
            raise RuntimeError(f"failed to create auth token: {auth_err}")

        nonce = fetch_next_nonce(account_index, api_key_index)

        ws_tx_type, ws_tx_info, _ws_hash, ws_err = signer.sign_cancel_all_orders(
            time_in_force=lighter.SignerClient.CANCEL_ALL_TIF_IMMEDIATE,
            timestamp_ms=0,
            nonce=nonce,
            api_key_index=api_key_index,
        )
        if ws_err or not ws_tx_info:
            raise RuntimeError(f"failed to sign WS cancel_all tx: {ws_err}")

        rest_tx_type, rest_tx_info, _rest_hash, rest_err = signer.sign_cancel_all_orders(
            time_in_force=lighter.SignerClient.CANCEL_ALL_TIF_IMMEDIATE,
            timestamp_ms=0,
            nonce=nonce + 1,
            api_key_index=api_key_index,
        )
        if rest_err or not rest_tx_info:
            raise RuntimeError(f"failed to sign REST cancel_all tx: {rest_err}")
    finally:
        close_res = signer.close()
        if inspect.isawaitable(close_res):
            await close_res

    write_github_env(github_env, "LIGHTERCURL_TESTNET_AUTH_TOKEN", str(auth_token), mask=True)
    write_github_env(github_env, "LIGHTERCURL_TESTNET_WS_TX_TYPE", str(ws_tx_type))
    write_github_env(github_env, "LIGHTERCURL_TESTNET_WS_TX_INFO", str(ws_tx_info), mask=True)
    write_github_env(github_env, "LIGHTERCURL_TESTNET_REST_TX_TYPE", str(rest_tx_type))
    write_github_env(github_env, "LIGHTERCURL_TESTNET_REST_TX_INFO", str(rest_tx_info), mask=True)
    print(f"Minted Testnet auth token and signed cancel-all transactions at nonces {nonce}, {nonce + 1}.")
    return 0


if __name__ == "__main__":
    sys.exit(asyncio.run(main()))
