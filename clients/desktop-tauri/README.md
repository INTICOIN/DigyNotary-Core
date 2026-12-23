# DigyNotary desktop Tauri skeleton

This package is intentionally minimal. It consumes `dgn-sdk-config` and
connects to a DigyNotary RPC endpoint.

Before production use:

- Implement EIP-7212 Passkey signing through a reviewed browser/WebAuthn
  integration.
- Implement classical ECDSA plus ML-DSA/Dilithium verification for
  `TxType 0x04` through `digynotary-evm` and a reviewed PQ library.
- Verify ChainID and genesis hash before exposing RPC calls.
