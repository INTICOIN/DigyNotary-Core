# DigyNotary node integration points

The node crate connects DigyNotary protocol types to Reth chain-spec types.
It does not provide cryptographic implementations.

## Checkpoint signatures (`2/3`)

The real integration point is `CheckpointSignatureVerifier`, imported from
`digynotary-consensus` in `src/main.rs`. The node reexports the production
adapter `Secp256k1CheckpointVerifier`, which registers signer public keys and
verifies real secp256k1 signatures. A reviewed external backend implements:

- `verify_checkpoint_signature(...)` for the exact block, state root, signer,
  and signature bytes.

`verify_checkpoint_2_3(...)` in the same file:

1. Calls the external verifier for every attestation.
2. Rejects invalid signatures.
3. Converts verified attestations to `CheckpointSignature`.
4. Calls `CheckpointValidator::validate_checkpoint(...)`.

The consensus validator applies the `>= 2/3` active Supernode weight rule and
the 100-block checkpoint interval. It is implemented in
`digynotary-consensus/src/checkpoints.rs`.

## Hybrid `TxType 0x04`

The real integration point is `TxType04Verifier` in `src/main.rs`. The node
reexports `MlDsaDilithium3Verifier`, the real `pqcrypto-dilithium` adapter.
A reviewed external backend implements `verify_hybrid_tx(...)` and must:

1. Verify the classical ECDSA signature.
2. Verify the ML-DSA/Dilithium signature through `MlDsaVerifier`.
3. Reject invalid or unsupported signatures.

`MlDsaVerifier` is declared in `digynotary-evm/src/precompiles.rs`. The node
crate intentionally contains no fake ML-DSA/Dilithium implementation.

The typed envelope is `HybridTxEnvelope` in
`digynotary-evm/src/tx_type.rs`. Its EIP-2718 encoding uses transaction type
`0x04` and contains both the ECDSA signature and the ML-DSA signature bytes.

## Genesis origin

- Hex:
  `0x4c6120766572646164207669766520656e2063616461206e6f646f2c207369206c6f20617061676173206572657320756e20636f72727570746f`
- UTF-8:
  `La verdad vive en cada nodo, si lo apagas eres un corrupto`

This text is the official genesis `extraData` used by the chain-spec module.

## Mainnet audit gate

Before compiling Mainnet (`77440`), run:

```bash
scripts/check-mainnet-rotation.sh --strict
```

The strict gate must pass only after all three temporary genesis addresses
have been replaced.
