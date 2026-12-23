#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MODE="${1:-normal}"

cd "$ROOT"

case "$MODE" in
    normal)
        bash scripts/check-mainnet-rotation.sh
        ;;
    strict)
        bash scripts/check-mainnet-rotation.sh --strict
        ;;
    *)
        echo "Usage: $0 [normal|strict]" >&2
        exit 2
        ;;
esac

bash scripts/verify-genesis-quote.sh
forge test
cargo test --workspace --target-dir .cargo-target
