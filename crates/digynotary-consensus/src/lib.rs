//! Pure consensus rules and accounting for DigyNotary (DGN) v2.0.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

#[cfg(feature = "checkpoint-secp256k1")]
mod checkpoint_crypto;
mod checkpoints;
mod phases;
mod recycling;

#[cfg(feature = "checkpoint-secp256k1")]
pub use checkpoint_crypto::{
    CheckpointCryptoError, CheckpointSignatureVerifier, Secp256k1CheckpointVerifier,
};
pub use checkpoints::{
    Checkpoint, CheckpointError, CheckpointSignature, CheckpointValidator, FinalizedBlock,
};
pub use digynotary_chainspec::{
    BURN_RECYCLE_VAULT, DGN_DECIMALS, DGN_HARD_CAP_BASE_UNITS, PHASE2_BLOCK_TIME_MS,
    POW_PHASE_END_BLOCK, SUPERNODE_PHASE_START_BLOCK,
};
pub use phases::{
    ConsensusError, ConsensusPhase, phase_for_block, phase2_reward_for_block, pow_reward_for_block,
    reward_for_block,
};
pub use recycling::{MiningPoolError, MiningPoolState};
