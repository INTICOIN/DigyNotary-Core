#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

mode="${1:---dry-run}"
if [[ "$mode" != "--dry-run" && "$mode" != "--strict" ]]; then
    echo "Usage: $0 [--dry-run|--strict]" >&2
    exit 2
fi

addresses=(
    "0x4C3076166eAe46752A0a473609d06078a7caDDCD"
    "0x90407D58b35e13A2FC4c1ba78f9016C48355BbD9"
    "0x256F526333d4D95d8247a91E6Cd902D91711e4A7"
)
mainnet_addresses=(
    "0x318E8290F28E1F23a549F8befC41cA1822D35fd3"
    "0x370333D1564391AA5A23bF181490951F0b410E98"
    "0x9FbF3436906bA6254e53b920fb1dEE376E07ED67"
)

if [[ "$mode" == "--strict" ]]; then
    bash "$ROOT/scripts/check-mainnet-rotation.sh" --strict
    echo "Mainnet cutover strict gate passed"
    exit 0
fi

echo "Mainnet 77440 cutover dry-run (genesis files are not modified)"
echo
echo "Temporary genesis addresses and current file locations:"

for address in "${addresses[@]}"; do
    echo "- $address"
    grep -R -n -F "$address" \
        "$ROOT/crates/digynotary-chainspec" \
        "$ROOT/contracts/src" \
        || true
done

echo
echo "Final Mainnet addresses:"
for address in "${mainnet_addresses[@]}"; do
    echo "- $address"
done

echo
echo "Required checks before 77440:"
echo "- Run: scripts/check-mainnet-rotation.sh --strict"
echo "- Run: cargo check --workspace --target-dir .cargo-target"
echo "- Run: cargo test -p digynotary-consensus --target-dir .cargo-target"
echo "- Run: forge test"
echo "- Replace all three temporary genesis addresses with the final Mainnet slots."
echo "- Review the resulting genesis hash and sign genesis-manifest.json."
echo "- Do not mutate genesis files during this dry-run."
