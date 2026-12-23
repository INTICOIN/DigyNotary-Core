#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

mode="${1:---reviewed}"
if [[ "$mode" != "--reviewed" && "$mode" != "--strict" ]]; then
    echo "ERROR: choose --reviewed or --strict." >&2
    echo "Usage: $0 --reviewed | --strict" >&2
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

if [[ "$mode" == "--reviewed" ]]; then
    for address in "${addresses[@]}"; do
        if ! grep -R -F -q "$address" \
            "$ROOT/crates/digynotary-chainspec" \
            "$ROOT/contracts/src"; then
            echo "ERROR: Testnet address not found in Testnet profile: $address" >&2
            exit 1
        fi
    done
else
    for address in "${addresses[@]}"; do
        if grep -R -F -q "$address" \
            "$ROOT/deploy/mainnet" \
            "$ROOT/crates/digynotary-chainspec/src/spec.rs"; then
            echo "ERROR: Testnet address found in Mainnet configuration: $address" >&2
            exit 1
        fi
    done

    for address in "${mainnet_addresses[@]}"; do
        if ! grep -R -F -q "$address" \
            "$ROOT/crates/digynotary-chainspec/src/constants.rs" \
            "$ROOT/deploy/mainnet" \
            "$ROOT/clients/dgn-sdk-config/networks.json"; then
            echo "ERROR: Mainnet address missing: $address" >&2
            exit 1
        fi
    done

    if command -v node >/dev/null 2>&1; then
        node - "$ROOT/clients/dgn-sdk-config/networks.json" "${addresses[@]}" <<'NODE'
const fs = require("fs");
const [file, ...testnetAddresses] = process.argv.slice(2);
const config = JSON.parse(fs.readFileSync(file, "utf8"));
const mainnet = config.networks.mainnet.genesisAddresses;
for (const address of testnetAddresses) {
    if (Object.values(mainnet).includes(address)) {
        console.error(`ERROR: Testnet address found in Mainnet SDK config: ${address}`);
        process.exit(1);
    }
}
NODE
    fi
fi

if [[ "$mode" == "--strict" ]]; then
    echo "Strict Mainnet rotation gate passed: no temporary addresses remain."
else
    echo "Mainnet address rotation review confirmed for 3 temporary addresses."
fi
