//! Two-thirds Supernode checkpoint validation and finalized-block reorg protection.

use alloc::vec::Vec;
use alloy_primitives::{Address, B256};

/// Interval between checkpoint blocks.
pub const CHECKPOINT_INTERVAL_BLOCKS: u64 = 100;

/// Errors raised by checkpoint validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckpointError {
    /// The checkpoint is not on the required 100-block interval.
    InvalidCheckpointInterval,
    /// The active Supernode weight is zero.
    InvalidActiveWeight,
    /// A signature has no weight.
    ZeroSignatureWeight,
    /// A signer appears more than once.
    DuplicateSignature,
    /// Signature weight exceeds active Supernode weight.
    SignatureWeightExceedsActive,
    /// Signature weight arithmetic overflowed.
    SignatureWeightOverflow,
    /// The checkpoint did not reach the 2/3 quorum.
    InsufficientQuorum,
    /// A reorg targets the finalized block or an earlier block.
    ReorgOnFinalizedBlock,
}

/// Weight attached to one active Supernode signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckpointSignature {
    /// Active Supernode signer.
    pub signer: Address,
    /// Weight of this signer.
    pub weight: u128,
}

/// A checkpoint submitted for a 100-block interval.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkpoint {
    /// Block being checkpointed.
    pub block_number: u64,
    /// State root committed by the checkpoint.
    pub state_root: B256,
    /// Active Supernode signatures and weights.
    pub signatures: Vec<CheckpointSignature>,
}

/// A block whose checkpoint quorum was reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FinalizedBlock {
    /// Finalized block number.
    pub block_number: u64,
    /// Finalized state root.
    pub state_root: B256,
}

/// Stateful validator for checkpoints and finalized reorg protection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointValidator {
    /// Total weight of active Supernodes.
    pub active_supernode_weight: u128,
    /// Last block finalized by quorum.
    pub last_finalized_block: Option<FinalizedBlock>,
}

impl CheckpointValidator {
    /// Creates a validator for the current active Supernode weight.
    pub const fn new(active_supernode_weight: u128) -> Self {
        Self {
            active_supernode_weight,
            last_finalized_block: None,
        }
    }

    /// Validates a checkpoint and advances finality when quorum is reached.
    pub fn validate_checkpoint(
        &mut self,
        checkpoint: &Checkpoint,
    ) -> Result<FinalizedBlock, CheckpointError> {
        if checkpoint.block_number == 0 || checkpoint.block_number % CHECKPOINT_INTERVAL_BLOCKS != 0
        {
            return Err(CheckpointError::InvalidCheckpointInterval);
        }
        if self.active_supernode_weight == 0 {
            return Err(CheckpointError::InvalidActiveWeight);
        }

        let mut signed_weight = 0_u128;
        for (index, signature) in checkpoint.signatures.iter().enumerate() {
            if signature.weight == 0 {
                return Err(CheckpointError::ZeroSignatureWeight);
            }
            if checkpoint.signatures[..index]
                .iter()
                .any(|previous| previous.signer == signature.signer)
            {
                return Err(CheckpointError::DuplicateSignature);
            }

            signed_weight = signed_weight
                .checked_add(signature.weight)
                .ok_or(CheckpointError::SignatureWeightOverflow)?;
            if signed_weight > self.active_supernode_weight {
                return Err(CheckpointError::SignatureWeightExceedsActive);
            }
        }

        let quotient = self.active_supernode_weight / 3;
        let remainder = self.active_supernode_weight % 3;
        let required_weight = quotient
            .checked_mul(2)
            .and_then(|weight| {
                weight.checked_add(match remainder {
                    0 => 0,
                    1 => 1,
                    2 => 2,
                    _ => unreachable!(),
                })
            })
            .ok_or(CheckpointError::SignatureWeightOverflow)?;

        if signed_weight < required_weight {
            return Err(CheckpointError::InsufficientQuorum);
        }

        let finalized = FinalizedBlock {
            block_number: checkpoint.block_number,
            state_root: checkpoint.state_root,
        };
        self.last_finalized_block = Some(finalized);
        Ok(finalized)
    }

    /// Rejects a reorg that targets the last finalized block or any earlier block.
    pub const fn validate_reorg(&self, reorg_block: u64) -> Result<(), CheckpointError> {
        if let Some(finalized) = self.last_finalized_block {
            if reorg_block <= finalized.block_number {
                return Err(CheckpointError::ReorgOnFinalizedBlock);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloy_primitives::address;

    fn signature(signer: Address, weight: u128) -> CheckpointSignature {
        CheckpointSignature { signer, weight }
    }

    #[test]
    fn checkpoint_requires_two_thirds_weight() {
        let mut validator = CheckpointValidator::new(3);
        let checkpoint = Checkpoint {
            block_number: 100,
            state_root: B256::repeat_byte(1),
            signatures: vec![
                signature(address!("0x0000000000000000000000000000000000000001"), 1),
                signature(address!("0x0000000000000000000000000000000000000002"), 1),
            ],
        };

        assert_eq!(
            validator.validate_checkpoint(&checkpoint),
            Ok(FinalizedBlock {
                block_number: 100,
                state_root: B256::repeat_byte(1),
            })
        );

        let mut validator = CheckpointValidator::new(3);
        let checkpoint = Checkpoint {
            signatures: vec![signature(
                address!("0x0000000000000000000000000000000000000001"),
                1,
            )],
            ..checkpoint
        };
        assert_eq!(
            validator.validate_checkpoint(&checkpoint),
            Err(CheckpointError::InsufficientQuorum)
        );
    }

    #[test]
    fn checkpoint_interval_and_reorg_protection_are_enforced() {
        let mut validator = CheckpointValidator::new(3);
        let checkpoint = Checkpoint {
            block_number: 101,
            state_root: B256::repeat_byte(2),
            signatures: vec![
                signature(address!("0x0000000000000000000000000000000000000001"), 1),
                signature(address!("0x0000000000000000000000000000000000000002"), 1),
            ],
        };
        assert_eq!(
            validator.validate_checkpoint(&checkpoint),
            Err(CheckpointError::InvalidCheckpointInterval)
        );

        let checkpoint = Checkpoint {
            block_number: 100,
            ..checkpoint
        };
        validator.validate_checkpoint(&checkpoint).unwrap();
        assert_eq!(
            validator.validate_reorg(100),
            Err(CheckpointError::ReorgOnFinalizedBlock)
        );
        assert_eq!(validator.validate_reorg(101), Ok(()));
    }
}
