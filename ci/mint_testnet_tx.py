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
import secrets
import sys
import urllib.request

import lighter

TESTNET_URL = "https://api.testnet.lighter.xyz"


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
