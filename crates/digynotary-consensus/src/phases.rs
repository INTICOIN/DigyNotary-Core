//! Phase selection and block reward rules.

use digynotary_chainspec::{
    POW_PHASE_END_BLOCK, POW_REWARD_PER_BLOCK_BASE_UNITS, SUPERNODE_INITIAL_REWARD_BASE_UNITS,
    SUPERNODE_PHASE_START_BLOCK, SUPERNODE_REWARD_REDUCTION_DENOMINATOR,
    SUPERNODE_REWARD_REDUCTION_NUMERATOR,
};

/// Number of Phase 2 blocks in one annual reward period.
pub const SUPERNODE_ANNUAL_BLOCKS: u64 = 78_840_000;

/// Consensus phase for a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsensusPhase {
    /// GPU PoW phase.
    Phase1Pow,
    /// Supernode phase.
    Phase2Supernodes,
}

/// Errors produced by phase and reward validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsensusError {
    /// Block zero is not a valid production block.
    InvalidBlockNumber,
    /// A PoW block was requested after the irreversible Phase 1 cutoff.
    PowPhaseClosed,
    /// A Phase 2 reward was requested before block 10,001.
    InvalidPhase2Block,
}

/// Returns the consensus phase for a production block.
pub const fn phase_for_block(block_number: u64) -> Result<ConsensusPhase, ConsensusError> {
    if block_number == 0 {
        Err(ConsensusError::InvalidBlockNumber)
    } else if block_number <= POW_PHASE_END_BLOCK {
        Ok(ConsensusPhase::Phase1Pow)
    } else {
        Ok(ConsensusPhase::Phase2Supernodes)
    }
}

/// Returns the exact Phase 1 PoW reward, rejecting any PoW production after block 10,000.
pub const fn pow_reward_for_block(block_number: u64) -> Result<u128, ConsensusError> {
    if block_number == 0 {
        Err(ConsensusError::InvalidBlockNumber)
    } else if block_number > POW_PHASE_END_BLOCK {
        Err(ConsensusError::PowPhaseClosed)
    } else {
        Ok(POW_REWARD_PER_BLOCK_BASE_UNITS)
    }
}

/// Returns the Phase 2 reward for a block, applying one 0.88 reduction per annual period.
pub fn phase2_reward_for_block(block_number: u64) -> Result<u128, ConsensusError> {
    if block_number < SUPERNODE_PHASE_START_BLOCK {
        return Err(ConsensusError::InvalidPhase2Block);
    }

    let periods = (block_number - SUPERNODE_PHASE_START_BLOCK) / SUPERNODE_ANNUAL_BLOCKS;
    let mut reward = SUPERNODE_INITIAL_REWARD_BASE_UNITS;

    for _ in 0..periods {
        reward = reward.saturating_mul(u128::from(SUPERNODE_REWARD_REDUCTION_NUMERATOR))
            / u128::from(SUPERNODE_REWARD_REDUCTION_DENOMINATOR);
        if reward == 0 {
            break;
        }
    }

    Ok(reward)
}

/// Returns the reward for the active consensus phase.
pub fn reward_for_block(block_number: u64) -> Result<u128, ConsensusError> {
    match phase_for_block(block_number)? {
        ConsensusPhase::Phase1Pow => pow_reward_for_block(block_number),
        ConsensusPhase::Phase2Supernodes => phase2_reward_for_block(block_number),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use digynotary_chainspec::{
        DGN_BASE_UNITS_PER_TOKEN, POW_REWARD_PER_BLOCK_BASE_UNITS,
        SUPERNODE_INITIAL_REWARD_BASE_UNITS,
    };

    #[test]
    fn phase_one_cutoff_is_irreversible() {
        assert_eq!(
            pow_reward_for_block(POW_PHASE_END_BLOCK),
            Ok(POW_REWARD_PER_BLOCK_BASE_UNITS)
        );
        assert_eq!(
            pow_reward_for_block(POW_PHASE_END_BLOCK + 1),
            Err(ConsensusError::PowPhaseClosed)
        );
        assert_eq!(
            reward_for_block(POW_PHASE_END_BLOCK),
            Ok(10_000 * DGN_BASE_UNITS_PER_TOKEN)
        );
    }

    #[test]
    fn phase_two_starts_at_block_10001() {
        assert_eq!(
            phase_for_block(POW_PHASE_END_BLOCK),
            Ok(ConsensusPhase::Phase1Pow)
        );
        assert_eq!(
            phase_for_block(SUPERNODE_PHASE_START_BLOCK),
            Ok(ConsensusPhase::Phase2Supernodes)
        );
        assert_eq!(
            reward_for_block(SUPERNODE_PHASE_START_BLOCK),
            Ok(SUPERNODE_INITIAL_REWARD_BASE_UNITS)
        );
    }

    #[test]
    fn annual_reward_decay_uses_0_88() {
        let first_period_end = SUPERNODE_PHASE_START_BLOCK + SUPERNODE_ANNUAL_BLOCKS - 1;
        let second_period_start = first_period_end + 1;

        assert_eq!(
            phase2_reward_for_block(first_period_end),
            Ok(SUPERNODE_INITIAL_REWARD_BASE_UNITS)
        );
        assert_eq!(
            phase2_reward_for_block(second_period_start),
            Ok(88 * DGN_BASE_UNITS_PER_TOKEN)
        );
    }
}
