//! Modular precompile registration and cryptographic integration interfaces.

use alloc::vec::Vec;
use alloy_primitives::Address;
use digynotary_chainspec::EIP7212_ACTIVATION_BLOCK;

/// Address of the EIP-7212 secp256r1 verification precompile.
pub const EIP7212_PRECOMPILE_ADDRESS: Address =
    alloy_primitives::address!("0x0000000000000000000000000000000000000100");

/// Registered precompile kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrecompileKind {
    /// EIP-7212 secp256r1/Passkey verification.
    Eip7212,
}

/// A precompile registration with a protocol activation block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrecompileRegistration {
    /// Precompile address.
    pub address: Address,
    /// First active block.
    pub activation_block: u64,
    /// Precompile kind.
    pub kind: PrecompileKind,
}

/// EIP-7212 configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eip7212PrecompileConfig {
    /// Precompile address.
    pub address: Address,
    /// First active block.
    pub activation_block: u64,
}

impl Default for Eip7212PrecompileConfig {
    fn default() -> Self {
        Self {
            address: EIP7212_PRECOMPILE_ADDRESS,
            activation_block: EIP7212_ACTIVATION_BLOCK,
        }
    }
}

/// Registry of protocol precompiles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrecompileRegistry {
    registrations: Vec<PrecompileRegistration>,
}

impl PrecompileRegistry {
    /// Creates an empty registry.
    pub const fn new() -> Self {
        Self {
            registrations: Vec::new(),
        }
    }

    /// Registers EIP-7212 using the protocol activation block.
    pub fn register_eip7212(&mut self, config: Eip7212PrecompileConfig) {
        self.registrations.push(PrecompileRegistration {
            address: config.address,
            activation_block: config.activation_block,
            kind: PrecompileKind::Eip7212,
        });
    }

    /// Returns whether EIP-7212 is active at a block.
    pub fn is_eip7212_active_at(&self, block_number: u64) -> bool {
        self.registrations.iter().any(|registration| {
            registration.kind == PrecompileKind::Eip7212
                && block_number >= registration.activation_block
        })
    }
}

impl Default for PrecompileRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Cryptographic integration point for ML-DSA/Dilithium verification.
///
/// Implementations must use a reviewed post-quantum cryptography library.
/// This trait intentionally has no insecure fallback implementation.
pub trait MlDsaVerifier {
    /// Verification-library error type.
    type Error;

    /// Verifies an ML-DSA/Dilithium signature for a message and public key.
    fn verify_ml_dsa(
        &self,
        public_key: &[u8],
        message: &[u8],
        signature: &[u8],
    ) -> Result<bool, Self::Error>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eip7212_is_active_from_block_zero() {
        let mut registry = PrecompileRegistry::new();
        registry.register_eip7212(Eip7212PrecompileConfig::default());
        assert!(registry.is_eip7212_active_at(0));
        assert!(registry.is_eip7212_active_at(1));
    }
}
