//! Pure accounting for the burn recycling mining pool.

use digynotary_chainspec::{DGN_HARD_CAP_BASE_UNITS, DGN_SUPERNODE_POOL_BASE_UNITS};

use crate::phases::phase2_reward_for_block;

/// Errors raised by mining-pool accounting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiningPoolError {
    /// The requested accounting state exceeds the DGN Hard Cap.
    HardCapExceeded,
    /// The Phase 2 reward exceeds the remaining mining pool.
    RewardPoolUnderflow,
    /// The block is not part of Phase 2.
    InvalidPhase2Block,
}

/// State used to account for Phase 2 emissions and recycled burned tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MiningPoolState {
    /// Tokens still available to the Phase 2 mining pool.
    pub remaining_mining_pool: u128,
    /// Net tokens accounted as issued, excluding recycled pool additions.
    pub net_accounted_supply: u128,
}

impl MiningPoolState {
    /// Creates a state after validating each field against the Hard Cap.
    pub const fn new(
        remaining_mining_pool: u128,
        net_accounted_supply: u128,
    ) -> Result<Self, MiningPoolError> {
        if remaining_mining_pool > DGN_HARD_CAP_BASE_UNITS
            || net_accounted_supply > DGN_HARD_CAP_BASE_UNITS
        {
            return Err(MiningPoolError::HardCapExceeded);
        }

        Ok(Self {
            remaining_mining_pool,
            net_accounted_supply,
        })
    }

    /// Initial Phase 2 state: 59.9B DGN in the mining pool and 40.1B
    /// DGN already accounted through Phase 1 and initial allocations.
    pub const fn phase2_initial() -> Self {
        Self {
            remaining_mining_pool: DGN_SUPERNODE_POOL_BASE_UNITS,
            net_accounted_supply: DGN_HARD_CAP_BASE_UNITS - DGN_SUPERNODE_POOL_BASE_UNITS,
        }
    }

    /// Applies one Phase 2 reward and recycled burned tokens.
    ///
    /// The exact accounting transition is:
    /// `remaining_pool_next = remaining_pool_prev - block_reward + recycled_burned_tokens`.
    pub fn apply_phase2_block(
        self,
        block_number: u64,
        recycled_burned_tokens: u128,
    ) -> Result<Self, MiningPoolError> {
        let block_reward = phase2_reward_for_block(block_number)
            .map_err(|_| MiningPoolError::InvalidPhase2Block)?;

        let remaining_after_reward = self
            .remaining_mining_pool
            .checked_sub(block_reward)
            .ok_or(MiningPoolError::RewardPoolUnderflow)?;

        let remaining_pool_next = remaining_after_reward
            .checked_add(recycled_burned_tokens)
            .ok_or(MiningPoolError::HardCapExceeded)?;

        if remaining_pool_next > DGN_HARD_CAP_BASE_UNITS {
            return Err(MiningPoolError::HardCapExceeded);
        }

        let net_accounted_supply_next = self
            .net_accounted_supply
            .checked_add(block_reward)
            .ok_or(MiningPoolError::HardCapExceeded)?;

        if net_accounted_supply_next > DGN_HARD_CAP_BASE_UNITS {
            return Err(MiningPoolError::HardCapExceeded);
        }

        Ok(Self {
            remaining_mining_pool: remaining_pool_next,
            net_accounted_supply: net_accounted_supply_next,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use digynotary_chainspec::{DGN_BASE_UNITS_PER_TOKEN, SUPERNODE_PHASE_START_BLOCK};

    #[test]
    fn recycled_burns_follow_exact_pool_formula() {
        let state = MiningPoolState::phase2_initial();
        let recycled = 110_000_000 * DGN_BASE_UNITS_PER_TOKEN;
        let next = state
            .apply_phase2_block(SUPERNODE_PHASE_START_BLOCK, recycled)
            .unwrap();

        assert_eq!(
            next.remaining_mining_pool,
            state.remaining_mining_pool - 100 * DGN_BASE_UNITS_PER_TOKEN + recycled
        );
        assert_eq!(
            next.net_accounted_supply,
            state.net_accounted_supply + 100 * DGN_BASE_UNITS_PER_TOKEN
        );
    }

    #[test]
    fn accounting_never_exceeds_hard_cap() {
        let state = MiningPoolState::new(DGN_HARD_CAP_BASE_UNITS, DGN_HARD_CAP_BASE_UNITS).unwrap();
        assert_eq!(
            state.apply_phase2_block(SUPERNODE_PHASE_START_BLOCK, 0),
            Err(MiningPoolError::HardCapExceeded)
        );

        let state = MiningPoolState::new(DGN_HARD_CAP_BASE_UNITS, 0).unwrap();
        assert_eq!(
            state.apply_phase2_block(
                SUPERNODE_PHASE_START_BLOCK,
                100 * DGN_BASE_UNITS_PER_TOKEN + 1,
            ),
            Err(MiningPoolError::HardCapExceeded)
        );
    }
}
