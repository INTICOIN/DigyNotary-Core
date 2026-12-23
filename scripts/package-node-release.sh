#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET_DIR="$ROOT/.cargo-target"
RELEASE_ROOT="$ROOT/releases/mainnet-77440"
STAGING="$RELEASE_ROOT/staging"
ARCHIVE="$RELEASE_ROOT/digynotary-node-mainnet-77440.tar.gz"
MANIFEST="$ROOT/deploy/mainnet/genesis-manifest.json"
SIGNATURE="$ROOT/deploy/mainnet/genesis-manifest.sig"
DEPLOYMENT="$ROOT/deployments/77440.json"
PUBKEY="${RELEASE_PUBKEY_PATH:-$HOME/dgn-release-keys/release-public.pem}"

cd "$ROOT"

if [[ ! -f "$MANIFEST" ]]; then
    echo "ERROR: Mainnet genesis manifest missing" >&2
    exit 1
fi
if [[ ! -f "$SIGNATURE" ]]; then
    echo "ERROR: Mainnet genesis manifest signature missing" >&2
    exit 1
fi
if [[ ! -f "$PUBKEY" ]]; then
    echo "ERROR: release public key missing: $PUBKEY" >&2
    exit 1
fi
if [[ ! -f "$DEPLOYMENT" ]]; then
    echo "ERROR: Mainnet deployment manifest missing" >&2
    exit 1
fi

SPEC_SHA256="$(sha256sum "$ROOT/deploy/mainnet/genesis-spec.json" | awk '{print $1}')"

node - "$MANIFEST" "$SPEC_SHA256" <<'NODE'
const fs = require("fs");
const manifest = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const specSha256 = process.argv[3];
const expectedHex =
    "0x4c6120766572646164207669766520656e2063616461206e6f646f2c207369206c6f20617061676173206572657320756e20636f72727570746f";
const expectedUtf8 = "La verdad vive en cada nodo, si lo apagas eres un corrupto";
if (
    manifest.chainId !== 77440 ||
    !manifest.genesisHash ||
    !manifest.sha256 ||
    manifest.extraData !== expectedHex ||
    manifest.extraDataUtf8 !== expectedUtf8 ||
    manifest.sha256 !== specSha256
) {
    console.error("ERROR: Mainnet manifest integrity fields are invalid");
    process.exit(1);
}
NODE

openssl pkeyutl -verify -pubin -rawin \
    -inkey "$PUBKEY" \
    -in "$MANIFEST" \
    -sigfile "$SIGNATURE"

mkdir -p "$RELEASE_ROOT"
rm -rf "$STAGING"
mkdir -p "$STAGING"

cargo build \
    --release \
    --target-dir "$TARGET_DIR" \
    --manifest-path "$ROOT/Cargo.toml" \
    --package digynotary-node

MAINNET_GENESIS_HASH="$(
    "$TARGET_DIR/release/digynotary-node" --network mainnet |
        sed -n 's/.*genesis_hash=\([^ ]*\).*/\1/p'
)"
node - "$MANIFEST" "$MAINNET_GENESIS_HASH" <<'NODE'
const fs = require("fs");
const manifest = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
if (manifest.genesisHash !== process.argv[3]) {
    console.error("ERROR: manifest GenesisHash does not match the compiled chainspec");
    process.exit(1);
}
NODE

cp "$TARGET_DIR/release/digynotary-node" "$STAGING/digynotary-node"
cp "$MANIFEST" "$STAGING/genesis-manifest.json"
cp "$SIGNATURE" "$STAGING/genesis-manifest.sig"
cp "$PUBKEY" "$STAGING/release-public.pem"
cp "$DEPLOYMENT" "$STAGING/deployments-77440.json"
cp "$ROOT/deploy/mainnet/node-env.example" "$STAGING/mainnet-node-env.example"
cp "$ROOT/deploy/blockscout/.env.example" "$STAGING/blockscout.env.example"

node - "$ROOT/clients/dgn-sdk-config/networks.json" "$STAGING/networks.json" <<'NODE'
const fs = require("fs");
const source = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
fs.writeFileSync(
    process.argv[3],
    JSON.stringify({ networks: { mainnet: source.networks.mainnet } }, null, 2) + "\n",
);
NODE

if find "$STAGING" -type f -name '*private*.pem' -print -quit | grep -q .; then
    echo "ERROR: private PEM detected in release staging" >&2
    exit 1
fi
if find "$STAGING" -type d -iname '*key*' -print -quit | grep -q .; then
    echo "ERROR: key directory detected in release staging" >&2
    exit 1
fi

(
    cd "$STAGING"
    find . -type f ! -name SHA256SUMS -print0 |
        sort -z |
        xargs -0 sha256sum > SHA256SUMS
)

tar -czf "$ARCHIVE" -C "$STAGING" .
sha256sum "$ARCHIVE" > "$RELEASE_ROOT/SHA256SUMS"

echo "Release package: $ARCHIVE"
echo "Archive SHA256SUMS: $RELEASE_ROOT/SHA256SUMS"
