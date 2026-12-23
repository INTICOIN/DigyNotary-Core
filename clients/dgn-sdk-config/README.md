# DigyNotary SDK configuration

This directory contains the shared, versioned network configuration consumed
by browser extensions, Tauri clients, and mobile clients.

`networks.json` defines:

- Mainnet ChainID `77440`.
- Testnet ChainID `77441`.
- Native DGN with 8 decimals.
- Hybrid transaction type `0x04`.
- EIP-7212 Passkey support from block 0.
- The canonical `BURN_RECYCLE_VAULT`.

Clients should load this file as immutable configuration and should not
derive protocol constants independently.
