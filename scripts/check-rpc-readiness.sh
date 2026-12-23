#!/usr/bin/env bash
set -euo pipefail

RPC_URL="${RPC_URL:-http://127.0.0.1:8545}"
CHAIN_ID="${CHAIN_ID:-77441}"
GENESIS_HASH="${GENESIS_HASH:-}"
BRIDGE_ADDRESS="${BRIDGE_ADDRESS:-}"

if [[ -z "$GENESIS_HASH" ]]; then
    echo "ERROR: GENESIS_HASH is required" >&2
    exit 1
fi
if [[ -z "$BRIDGE_ADDRESS" ]]; then
    echo "ERROR: BRIDGE_ADDRESS is required" >&2
    exit 1
fi

rpc_call() {
    local method="$1"
    local params="$2"
    curl -sSf -H 'content-type: application/json' \
        --data "{\"jsonrpc\":\"2.0\",\"method\":\"$method\",\"params\":$params,\"id\":1}" \
        "$RPC_URL"
}

chain_id_hex="$(printf '0x%x' "$CHAIN_ID")"
chain_id_result="$(rpc_call eth_chainId '[]')"
if ! grep -qi "\"result\":\"${chain_id_hex}\"" <<<"$chain_id_result"; then
    echo "ERROR: eth_chainId mismatch (expected $chain_id_hex)" >&2
    exit 1
fi

block_number_result="$(rpc_call eth_blockNumber '[]')"
if ! grep -Eqi '"result":"0x[0-9a-f]+"' <<<"$block_number_result"; then
    echo "ERROR: eth_blockNumber unavailable" >&2
    exit 1
fi

genesis_result="$(rpc_call eth_getBlockByNumber '["0x0",false]')"
if ! grep -qi "\"hash\":\"${GENESIS_HASH}\"" <<<"$genesis_result"; then
    echo "ERROR: genesis hash mismatch" >&2
    exit 1
fi

code_result="$(rpc_call eth_getCode "[\"$BRIDGE_ADDRESS\",\"latest\"]")"
if ! grep -Eqi '"result":"0x[0-9a-f]+"' <<<"$code_result"; then
    echo "ERROR: DGNL3BridgeReceiver code unavailable" >&2
    exit 1
fi

sequencer_call="$(rpc_call eth_call \
    "[{\"to\":\"$BRIDGE_ADDRESS\",\"data\":\"0x5c1bba38\"},\"latest\"]")"
if ! grep -Eqi '"result":"0x[0-9a-f]+"' <<<"$sequencer_call"; then
    echo "ERROR: DGNL3BridgeReceiver sequencer endpoint unavailable" >&2
    exit 1
fi

echo "RPC readiness confirmed for ChainID $CHAIN_ID"
