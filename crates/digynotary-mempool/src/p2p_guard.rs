//! Strict P2P identity isolation for DigyNotary networks.

use alloy_primitives::B256;
use digynotary_chainspec::{
    MAINNET_CHAIN_ID, TESTNET_CHAIN_ID, mainnet_chain_spec, testnet_chain_spec,
};

/// One network's chain ID and genesis hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetworkIdentity {
    /// Network chain ID.
    pub chain_id: u64,
    /// Network genesis hash.
    pub genesis_hash: B256,
}

/// P2P identity validation errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P2pGuardError {
    /// The chain ID is not a DigyNotary network.
    UnknownChainId,
    /// The genesis hash does not match the chain ID.
    GenesisHashMismatch,
}

/// Strictly validates a chain ID/genesis-hash pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P2pGuard {
    mainnet: NetworkIdentity,
    testnet: NetworkIdentity,
}

impl P2pGuard {
    /// Creates a guard with explicit network identities.
    pub const fn new(mainnet: NetworkIdentity, testnet: NetworkIdentity) -> Self {
        Self { mainnet, testnet }
    }

    /// Creates the guard using the DigyNotary Mainnet and Testnet chain specs.
    pub fn digynotary() -> Self {
        let mainnet = mainnet_chain_spec();
        let testnet = testnet_chain_spec();
        Self::new(
            NetworkIdentity {
                chain_id: MAINNET_CHAIN_ID,
                genesis_hash: mainnet.genesis_hash(),
            },
            NetworkIdentity {
                chain_id: TESTNET_CHAIN_ID,
                genesis_hash: testnet.genesis_hash(),
            },
        )
    }

    /// Validates that a peer's chain ID and genesis hash identify the same network.
    pub fn validate(&self, chain_id: u64, genesis_hash: B256) -> Result<(), P2pGuardError> {
        let expected = match chain_id {
            MAINNET_CHAIN_ID => self.mainnet,
            TESTNET_CHAIN_ID => self.testnet,
            _ => return Err(P2pGuardError::UnknownChainId),
        };

        if expected.chain_id == chain_id && expected.genesis_hash == genesis_hash {
            Ok(())
        } else {
            Err(P2pGuardError::GenesisHashMismatch)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digynotary_mainnet_and_testnet_are_isolated() {
        let guard = P2pGuard::digynotary();
        let mainnet = mainnet_chain_spec();
        let testnet = testnet_chain_spec();

        assert_eq!(
            guard.validate(MAINNET_CHAIN_ID, mainnet.genesis_hash()),
            Ok(())
        );
        assert_eq!(
            guard.validate(TESTNET_CHAIN_ID, testnet.genesis_hash()),
            Ok(())
        );
        assert_eq!(
            guard.validate(MAINNET_CHAIN_ID, testnet.genesis_hash()),
            Err(P2pGuardError::GenesisHashMismatch)
        );
        assert_eq!(
            guard.validate(1, mainnet.genesis_hash()),
            Err(P2pGuardError::UnknownChainId)
        );
    }
}
