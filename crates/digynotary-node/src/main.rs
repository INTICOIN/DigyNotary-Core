//! DigyNotary node configuration and cryptographic integration points.

use alloy_primitives::{Address, B256};
use digynotary_chainspec::{
    MAINNET_CHAIN_ID, PHASE2_BLOCK_TIME_MS, POW_PHASE_END_BLOCK, SUPERNODE_PHASE_START_BLOCK,
    TESTNET_CHAIN_ID, mainnet_chain_spec, testnet_chain_spec,
};
use digynotary_consensus::{
    Checkpoint, CheckpointError, CheckpointSignature, CheckpointSignatureVerifier,
    CheckpointValidator, FinalizedBlock,
};
use digynotary_evm::{HybridTxEnvelope, MlDsaVerifier};
use digynotary_mempool::{P2pGuard, P2pGuardError};
use reth_chainspec::ChainSpec;

pub use digynotary_consensus::Secp256k1CheckpointVerifier;
pub use digynotary_evm::MlDsaDilithium3Verifier;

/// Network selected for node startup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkSelection {
    /// DigyNotary Mainnet.
    Mainnet,
    /// DigyNotary Testnet.
    Testnet,
}

impl NetworkSelection {
    /// Parses a network name.
    pub fn parse(value: &str) -> Result<Self, NodeError> {
        match value {
            "mainnet" => Ok(Self::Mainnet),
            "testnet" => Ok(Self::Testnet),
            _ => Err(NodeError::InvalidNetwork(value.to_owned())),
        }
    }

    /// Returns the network's ChainID.
    pub const fn chain_id(self) -> u64 {
        match self {
            Self::Mainnet => MAINNET_CHAIN_ID,
            Self::Testnet => TESTNET_CHAIN_ID,
        }
    }
}

impl core::fmt::Display for NetworkSelection {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Mainnet => formatter.write_str("mainnet"),
            Self::Testnet => formatter.write_str("testnet"),
        }
    }
}

/// Node network configuration built from Reth chain-spec types.
#[derive(Debug, Clone)]
pub struct NodeConfig {
    /// Selected network.
    pub network: NetworkSelection,
    /// Selected ChainID.
    pub chain_id: u64,
    /// Selected genesis hash.
    pub genesis_hash: B256,
    /// Reth chain specification.
    pub chain_spec: ChainSpec,
}

impl NodeConfig {
    /// Builds the selected Mainnet or Testnet configuration.
    pub fn for_network(network: NetworkSelection) -> Self {
        let chain_spec = match network {
            NetworkSelection::Mainnet => mainnet_chain_spec(),
            NetworkSelection::Testnet => testnet_chain_spec(),
        };
        let chain_id = chain_spec.chain.id();
        let genesis_hash = chain_spec.genesis_hash();

        Self {
            network,
            chain_id,
            genesis_hash,
            chain_spec,
        }
    }

    /// Strictly validates a peer identity against the selected network.
    pub fn validate_peer(
        &self,
        peer_chain_id: u64,
        peer_genesis_hash: B256,
    ) -> Result<(), NodeError> {
        if peer_chain_id != self.chain_id || peer_genesis_hash != self.genesis_hash {
            return Err(NodeError::PeerIdentityMismatch);
        }

        P2pGuard::digynotary()
            .validate(peer_chain_id, peer_genesis_hash)
            .map_err(NodeError::P2pGuard)
    }
}

/// Node startup and integration errors.
#[derive(Debug, PartialEq, Eq)]
pub enum NodeError {
    /// The network name is unknown.
    InvalidNetwork(String),
    /// A peer identity does not match the selected network.
    PeerIdentityMismatch,
    /// A peer identity failed the strict P2P guard.
    P2pGuard(P2pGuardError),
    /// A peer ChainID or GenesisHash argument is missing.
    MissingPeerIdentity,
    /// A GenesisHash argument is malformed.
    InvalidGenesisHash,
    /// A CLI argument is unknown.
    UnknownArgument(String),
    /// A CLI argument has no value.
    MissingArgumentValue(String),
}

/// One checkpoint attestation supplied by an external cryptographic backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointAttestation {
    /// Active Supernode signer.
    pub signer: Address,
    /// Weight of the signer.
    pub weight: u128,
    /// Signature bytes produced by the external checkpoint backend.
    pub signature: Vec<u8>,
}

/// Errors from checkpoint cryptographic integration.
#[derive(Debug, PartialEq, Eq)]
pub enum CheckpointIntegrationError<E> {
    /// The external signature backend failed.
    Signature(E),
    /// A signature was rejected by the backend.
    InvalidSignature,
    /// The checkpoint did not meet consensus validation.
    Consensus(CheckpointError),
}

/// Verifies attestations, then applies the consensus 2/3 checkpoint quorum.
pub fn verify_checkpoint_2_3<V>(
    verifier: &V,
    active_supernode_weight: u128,
    block_number: u64,
    state_root: B256,
    attestations: &[CheckpointAttestation],
) -> Result<FinalizedBlock, CheckpointIntegrationError<V::Error>>
where
    V: CheckpointSignatureVerifier,
{
    let mut signatures = Vec::with_capacity(attestations.len());
    for attestation in attestations {
        let valid = verifier
            .verify_checkpoint_signature(
                block_number,
                state_root,
                attestation.signer,
                &attestation.signature,
            )
            .map_err(CheckpointIntegrationError::Signature)?;
        if !valid {
            return Err(CheckpointIntegrationError::InvalidSignature);
        }
        signatures.push(CheckpointSignature {
            signer: attestation.signer,
            weight: attestation.weight,
        });
    }

    let checkpoint = Checkpoint {
        block_number,
        state_root,
        signatures,
    };
    CheckpointValidator::new(active_supernode_weight)
        .validate_checkpoint(&checkpoint)
        .map_err(CheckpointIntegrationError::Consensus)
}

/// Explicit integration point for hybrid `TxType 0x04` verification.
///
/// The external implementation must verify the ECDSA signature and use the
/// supplied reviewed ML-DSA/Dilithium verifier. No fake cryptographic fallback exists.
pub trait TxType04Verifier {
    /// Backend-specific verification error.
    type Error;

    /// Verifies a hybrid transaction with an external ML-DSA/Dilithium verifier.
    fn verify_hybrid_tx(
        &self,
        transaction: &HybridTxEnvelope,
        ml_dsa_verifier: &dyn MlDsaVerifier<Error = Self::Error>,
    ) -> Result<bool, Self::Error>;
}

fn parse_genesis_hash(value: &str) -> Result<B256, NodeError> {
    value.parse().map_err(|_| NodeError::InvalidGenesisHash)
}

fn main() -> Result<(), NodeError> {
    let mut args = std::env::args().skip(1);
    let mut network = NetworkSelection::Mainnet;
    let mut peer_chain_id = None;
    let mut peer_genesis_hash = None;

    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--network" => {
                let value = args
                    .next()
                    .ok_or_else(|| NodeError::MissingArgumentValue("--network".to_owned()))?;
                network = NetworkSelection::parse(&value)?;
            }
            "--peer-chain-id" => {
                let value = args
                    .next()
                    .ok_or_else(|| NodeError::MissingArgumentValue("--peer-chain-id".to_owned()))?;
                peer_chain_id = Some(value.parse().map_err(|_| NodeError::MissingPeerIdentity)?);
            }
            "--peer-genesis-hash" => {
                let value = args.next().ok_or_else(|| {
                    NodeError::MissingArgumentValue("--peer-genesis-hash".to_owned())
                })?;
                peer_genesis_hash = Some(parse_genesis_hash(&value)?);
            }
            "--help" => {
                println!(
                    "digynotary-node --network mainnet|testnet \
                     [--peer-chain-id <id> --peer-genesis-hash <0x...>]"
                );
                return Ok(());
            }
            other => return Err(NodeError::UnknownArgument(other.to_owned())),
        }
    }

    let config = NodeConfig::for_network(network);
    println!(
        "DigyNotary node: network={} chain_id={} genesis_hash={}",
        config.network, config.chain_id, config.genesis_hash
    );
    println!(
        "Consensus: PoW is irreversible through block {}; Phase 2 starts at block {}; block time {} ms",
        POW_PHASE_END_BLOCK, SUPERNODE_PHASE_START_BLOCK, PHASE2_BLOCK_TIME_MS
    );

    match (peer_chain_id, peer_genesis_hash) {
        (Some(chain_id), Some(genesis_hash)) => {
            config.validate_peer(chain_id, genesis_hash)?;
            println!("Peer identity validated");
        }
        (None, None) => {}
        _ => return Err(NodeError::MissingPeerIdentity),
    }

    Ok(())
}
