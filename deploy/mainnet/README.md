# DigyNotary Mainnet Supernode profile

This profile is a release checklist for ChainID `77440`. It does not modify
the local Reth source tree.

## Required configuration

- ChainID: `77440`
- RPC: `http://127.0.0.1:8545`
- GenesisHash: verify against the signed Mainnet genesis before startup.
- P2P isolation: strict `GenesisHash` + ChainID matching.
- Block time: `400 ms` from Phase 2 block `10,001`.
- PoW cutoff: irreversible at block `10,000`.
- Burn/recycle vault:
  `0x000000000000000000000000000000000000dEaD`

Use `node-env.example` for RPC, mempool and P2P variables.

## Mainnet address rotation gate

Before compiling or signing Mainnet, use the three final Mainnet addresses:

- Slot 1 Liquidity/Bridges: `0x318E8290F28E1F23a549F8befC41cA1822D35fd3`
- Slot 2 Core/Vesting: `0x370333D1564391AA5A23bF181490951F0b410E98`
- Slot 3 Treasury/Grants: `0x9FbF3436906bA6254e53b920fb1dEE376E07ED67`

The three Testnet-only addresses must never appear in Mainnet configuration.
They remain exclusively in the Testnet genesis/profile.

Run:

```bash
scripts/check-mainnet-rotation.sh --strict
```

The strict gate must pass before the `77440` genesis is signed.
