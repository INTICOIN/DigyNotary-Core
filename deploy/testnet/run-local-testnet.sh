#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RETH_ROOT="$(cd "$ROOT/../reth" && pwd)"
TARGET_DIR="$ROOT/.cargo-target"
DATADIR="${DGN_DATADIR:-$HOME/dgn-testnet-data}"
GENESIS="$ROOT/deploy/testnet/genesis.json"

if [[ ! -f "$GENESIS" ]]; then
    echo "ERROR: Testnet genesis file not found: $GENESIS" >&2
    exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "ERROR: cargo is required" >&2
    exit 1
fi

if ! grep -Fq '"chainId": 77441' "$GENESIS"; then
    echo "ERROR: Testnet genesis must use ChainID 77441" >&2
    exit 1
fi

official_extra_data='0x4c6120766572646164207669766520656e2063616461206e6f646f2c207369206c6f20617061676173206572657320756e20636f72727570746f'
if ! grep -Fq "\"extraData\": \"$official_extra_data\"" "$GENESIS"; then
    echo "ERROR: Testnet genesis has unexpected extraData" >&2
    exit 1
fi

mkdir -p "$TARGET_DIR"

echo "Starting DigyNotary Testnet (ChainID 77441)"
echo "Cargo target: $TARGET_DIR"
echo "Datadir: $DATADIR"

cd "$ROOT"

cargo run \
    --target-dir "$TARGET_DIR" \
    --manifest-path "$ROOT/Cargo.toml" \
    --package digynotary-node \
    -- \
    --network testnet

CARGO_TARGET_DIR="$TARGET_DIR" cargo run \
    --manifest-path "$RETH_ROOT/bin/reth/Cargo.toml" \
    --no-default-features \
    --features portable \
    -- \
    init \
    --chain "$GENESIS" \
    --datadir "$DATADIR"

CARGO_TARGET_DIR="$TARGET_DIR" cargo run \
    --manifest-path "$RETH_ROOT/bin/reth/Cargo.toml" \
    --no-default-features \
    --features portable \
    -- \
    node \
    --dev \
    --chain "$GENESIS" \
    --datadir "$DATADIR" \
    --http \
    --http.addr 127.0.0.1 \
    --http.port 8545 \
    --http.api eth,net,web3,txpool \
    --dev.block-time 400ms
