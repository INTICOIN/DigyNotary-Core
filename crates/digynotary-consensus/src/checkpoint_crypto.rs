//! Real secp256k1 checkpoint signature verification adapter.

use alloc::{collections::BTreeMap, vec::Vec};
use alloy_primitives::{Address, B256, keccak256};
use k256::ecdsa::{Signature, VerifyingKey, signature::Verifier};

/// A checkpoint signer verifier implemented by an external cryptographic backend.
pub trait CheckpointSignatureVerifier {
    /// Backend-specific verification error.
    type Error;

    /// Verifies a signature for the exact block and state root.
    fn verify_checkpoint_signature(
        &self,
        block_number: u64,
        state_root: B256,
        signer: Address,
        signature: &[u8],
    ) -> Result<bool, Self::Error>;
}

/// Errors from the real secp256k1 checkpoint adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckpointCryptoError {
    /// The signer is not registered.
    UnknownSigner,
    /// The public key is malformed.
    InvalidPublicKey,
    /// The signature is malformed.
    InvalidSignature,
}

/// Real secp256k1 verifier for checkpoint attestations.
#[derive(Debug, Clone, Default)]
pub struct Secp256k1CheckpointVerifier {
    signers: BTreeMap<Address, VerifyingKey>,
}

impl Secp256k1CheckpointVerifier {
    /// Creates an empty verifier.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a signer by its Ethereum address and secp256k1 public key.
    pub fn register_public_key(
        &mut self,
        signer: Address,
        public_key: &[u8],
    ) -> Result<(), CheckpointCryptoError> {
        let key = VerifyingKey::from_sec1_bytes(public_key)
            .map_err(|_| CheckpointCryptoError::InvalidPublicKey)?;
        let derived = ethereum_address(&key);
        if derived != signer {
            return Err(CheckpointCryptoError::InvalidPublicKey);
        }
        self.signers.insert(signer, key);
        Ok(())
    }

    fn message(block_number: u64, state_root: B256) -> Vec<u8> {
        let mut message = Vec::with_capacity(40);
        message.extend_from_slice(&block_number.to_be_bytes());
        message.extend_from_slice(state_root.as_slice());
        message
    }
}

impl CheckpointSignatureVerifier for Secp256k1CheckpointVerifier {
    type Error = CheckpointCryptoError;

    fn verify_checkpoint_signature(
        &self,
        block_number: u64,
        state_root: B256,
        signer: Address,
        signature: &[u8],
    ) -> Result<bool, Self::Error> {
        let key = self
            .signers
            .get(&signer)
            .ok_or(CheckpointCryptoError::UnknownSigner)?;
        let signature = Signature::from_slice(signature)
            .map_err(|_| CheckpointCryptoError::InvalidSignature)?;
        let message = Self::message(block_number, state_root);
        Ok(key.verify(&message, &signature).is_ok())
    }
}

fn ethereum_address(key: &VerifyingKey) -> Address {
    let encoded = key.to_encoded_point(false);
    let hash = keccak256(&encoded.as_bytes()[1..]);
    Address::from_slice(&hash[12..])
}

#[cfg(test)]
mod tests {
    use super::*;
    use k256::ecdsa::{SigningKey, signature::Signer};

    #[test]
    fn real_secp256k1_checkpoint_signature_accepts_and_rejects() {
        let signing_key = SigningKey::from_slice(&[7_u8; 32]).unwrap();
        let verifying_key = signing_key.verifying_key();
        let signer = ethereum_address(verifying_key);
        let mut verifier = Secp256k1CheckpointVerifier::new();
        verifier
            .register_public_key(signer, &verifying_key.to_sec1_bytes())
            .unwrap();

        let block_number = 100;
        let state_root = B256::repeat_byte(1);
        let message = Secp256k1CheckpointVerifier::message(block_number, state_root);
        let signature: Signature = signing_key.sign(&message);

        assert_eq!(
            verifier.verify_checkpoint_signature(
                block_number,
                state_root,
                signer,
                &signature.to_bytes(),
            ),
            Ok(true)
        );
        assert_eq!(
            verifier.verify_checkpoint_signature(
                block_number,
                B256::repeat_byte(2),
                signer,
                &signature.to_bytes(),
            ),
            Ok(false)
        );
    }
}
