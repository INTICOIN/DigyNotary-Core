# DigyNotary Testnet local

This deployment uses the local `../reth` source tree without modifying it.

## Network parameters

- ChainID: `77441`
- Genesis extraData:
  `0x4c6120766572646164207669766520656e2063616461206e6f646f2c207369206c6f20617061676173206572657320756e20636f72727570746f`
- Burn/recycle vault:
  `0x000000000000000000000000000000000000dEaD`

The genesis file is `genesis.json`. The compose service mounts
`DigyNotary-Core` read-only and the local Reth source read-only. The container
workdir is `/app`, and Cargo writes build artifacts to the relative target
`./.cargo-target` on the dedicated `dgn-testnet-target` volume.

## Start

From this directory:

```bash
docker compose up
```

The RPC endpoint is available at `http://127.0.0.1:8545`.

Check the ChainID:

```bash
curl -s -H 'content-type: application/json' \
  --data '{"jsonrpc":"2.0","method":"eth_chainId","params":[],"id":1}' \
  http://127.0.0.1:8545
```

The expected result is `"0x12e81"` (`77441`).

Stop and remove the local data:

```bash
docker compose down -v
```

## Native local Testnet

Without Docker, run the node directly from `DigyNotary-Core`:

```bash
./deploy/testnet/run-local-testnet.sh
```

The script uses `DigyNotary-Core/.cargo-target` as its writable Cargo target
directory and verifies the Testnet ChainID and official genesis `extraData`
before initializing and starting Reth in local dev mode. The datadir defaults
to `$HOME/dgn-testnet-data` on ext4 to avoid MDBX corruption on NTFS.

Set `DGN_DATADIR` to override the writable datadir:

```bash
DGN_DATADIR=/home/wallas/dgn-testnet-data ./deploy/testnet/run-local-testnet.sh
```

## Smoke checks

Run the fast native verification suite from `DigyNotary-Core`:

```bash
./deploy/testnet/smoke-testnet-checks.sh
```

It checks the workspace build, Mainnet address rotation gate, consensus tests,
the 30% gas recycling integration, and the Foundry contracts.

## Genesis origin

- Hex:
  `0x4c6120766572646164207669766520656e2063616461206e6f646f2c207369206c6f20617061676173206572657320756e20636f72727570746f`
- UTF-8:
  `La verdad vive en cada nodo, si lo apagas eres un corrupto`

This is the official genesis `extraData` used by the Testnet chain spec.

## Cryptographic integration points before Mainnet audit

- Checkpoint `2/3` signatures: `CheckpointSignatureVerifier` and
  `verify_checkpoint_2_3(...)` in `crates/digynotary-node/src/main.rs`.
  The external reviewed backend verifies the exact block/root/signature;
  consensus then applies the 2/3 active-weight quorum.
- Hybrid `TxType 0x04`: `TxType04Verifier` in the node crate delegates
  ML-DSA/Dilithium verification through `MlDsaVerifier` from
  `digynotary-evm`. No fake cryptographic implementation is included.
