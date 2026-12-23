# DigyNotary extension wallet scaffold

The MV3 manifest is a minimal base:

- Mainnet selector: ChainID `77440`.
- Testnet selector: ChainID `77441`.
- RPC endpoint: `http://127.0.0.1:8545`.
- EIP-7212 Passkeys and `TxType 0x04` are integration points, not
  cryptographic implementations.

Production UI/background scripts must validate both ChainID and GenesisHash
before signing or broadcasting transactions.
