#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TARGET_DIR=".cargo-target"

cd "$ROOT"

echo "[1/5] Native workspace compilation"
cargo check --workspace --target-dir "$TARGET_DIR"

echo "[2/5] Mainnet temporary-address review"
bash scripts/check-mainnet-rotation.sh

echo "[3/5] Strict Mainnet rotation gate"
if bash scripts/check-mainnet-rotation.sh --strict; then
    echo "ERROR: --strict unexpectedly passed while temporary addresses remain" >&2
    exit 1
fi
echo "Expected strict gate failure confirmed"

echo "[4/5] DigyNotary consensus and 30% recycling tests"
cargo test -p digynotary-consensus --target-dir "$TARGET_DIR" \
    phase_one_cutoff_is_irreversible
cargo test -p digynotary-consensus --target-dir "$TARGET_DIR" \
    phase_two_starts_at_block_10001
cargo test -p digynotary-consensus --target-dir "$TARGET_DIR" \
    accounting_never_exceeds_hard_cap
cargo test -p digynotary-evm --target-dir "$TARGET_DIR" \
    gas_burn_feeds_consensus_recycling_accounting

echo "[5/5] Foundry contracts"
cd "$ROOT/contracts"
forge test
