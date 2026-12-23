# Verify a DigyNotary Mainnet release

The release package is `releases/mainnet-77440/digynotary-node-mainnet-77440.tar.gz`.

## 1. Verify package hashes

```bash
cd releases/mainnet-77440
sha256sum -c SHA256SUMS
tar -xzf digynotary-node-mainnet-77440.tar.gz
cd staging
sha256sum -c SHA256SUMS
```

## 2. Verify the genesis manifest signature

```bash
openssl pkeyutl -verify -pubin -rawin \
  -inkey release-public.pem \
  -in genesis-manifest.json \
  -sigfile genesis-manifest.sig
```

The command must print `Signature Verified Successfully`.

## 3. Verify Mainnet RPC identity

```bash
curl -s -H 'content-type: application/json' \
  --data '{"jsonrpc":"2.0","method":"eth_chainId","params":[],"id":1}' \
  http://127.0.0.1:8545
```

The result must be `"0x12e30"` (`77440`). Verify the genesis hash through
`eth_getBlockByNumber` and compare it to `genesis-manifest.json`.

## 4. Verify P2P isolation

Run the node with the signed Mainnet GenesisHash and reject peers whose
ChainID is `77441` or whose GenesisHash differs:

```bash
digynotary-node --network mainnet \
  --peer-chain-id 77440 \
  --peer-genesis-hash <signed-mainnet-genesis-hash>
```

Any `77441` peer or mismatched GenesisHash must be rejected.

## 5. Private-key custody

`release-private.pem` must remain outside the repository, outside the release
tarball, and under offline custody. Only `release-public.pem` belongs in the
package.
