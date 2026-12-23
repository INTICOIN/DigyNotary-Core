//! Modified EIP-1559 base fee and 70/30 gas-payment split.

use alloy_primitives::Address;
use digynotary_chainspec::{BURN_RECYCLE_VAULT, GAS_FEE_BURN_BPS};
use digynotary_consensus::{MiningPoolError, MiningPoolState};

const BASIS_POINTS_DENOMINATOR: u128 = 10_000;

/// Configurable modified EIP-1559 policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eip1559Config {
    /// Minimum base fee accepted by the protocol.
    pub minimum_base_fee: u128,
}

impl Eip1559Config {
    /// Creates a modified EIP-1559 policy with a configurable minimum base fee.
    pub const fn new(minimum_base_fee: u128) -> Self {
        Self { minimum_base_fee }
    }
}

/// Exact gas-payment allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GasSplit {
    /// 70% allocation for validator/miner.
    pub validator: u128,
    /// 30% allocation sent to the burn recycle vault.
    pub burn_recycle: u128,
    /// Accounting destination for recycled burned DGN.
    pub burn_recipient: Address,
}

/// Splits a gas payment without losing base units.
///
/// The 70% portion is rounded down at the integer-unit level and the remaining
/// units are assigned to the burn/recycle portion, preserving `validator + burn_recycle`.
pub const fn split_gas_payment(gas_paid: u128) -> GasSplit {
    let validator_bps = BASIS_POINTS_DENOMINATOR - GAS_FEE_BURN_BPS as u128;
    let quotient = gas_paid / BASIS_POINTS_DENOMINATOR;
    let remainder = gas_paid % BASIS_POINTS_DENOMINATOR;
    let validator =
        quotient * validator_bps + (remainder * validator_bps) / BASIS_POINTS_DENOMINATOR;

    GasSplit {
        validator,
        burn_recycle: gas_paid - validator,
        burn_recipient: BURN_RECYCLE_VAULT,
    }
}

/// Applies the 30% gas-burn allocation to the Phase 2 mining-pool accounting.
pub fn apply_gas_burn_to_mining_pool(
    state: MiningPoolState,
    block_number: u64,
    gas_paid: u128,
) -> Result<MiningPoolState, MiningPoolError> {
    let split = split_gas_payment(gas_paid);
    state.apply_phase2_block(block_number, split.burn_recycle)
}

/// Calculates the next modified EIP-1559 base fee.
///
/// The calculation follows Ethereum's 1/8 adjustment rule, but applies the
/// configured minimum base fee after every adjustment.
pub fn next_base_fee(
    config: Eip1559Config,
    parent_base_fee: u128,
    parent_gas_used: u64,
    parent_gas_limit: u64,
) -> u128 {
    let target = u128::from(parent_gas_limit) / 2;
    if target == 0 {
        return config.minimum_base_fee;
    }

    let gas_used = u128::from(parent_gas_used);
    let target_times_eight = target.saturating_mul(8);
    let base_fee = if gas_used == target {
        parent_base_fee
    } else if gas_used < target {
        let delta = parent_base_fee
            .saturating_mul(target - gas_used)
            .saturating_div(target_times_eight)
            .max(1);
        parent_base_fee.saturating_sub(delta)
    } else {
        let delta = parent_base_fee
            .saturating_mul(gas_used - target)
            .saturating_div(target_times_eight)
            .max(1);
        parent_base_fee.saturating_add(delta)
    };

    base_fee.max(config.minimum_base_fee)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gas_split_is_exact_70_30_and_preserves_units() {
        let split = split_gas_payment(10_000);
        assert_eq!(split.validator, 7_000);
        assert_eq!(split.burn_recycle, 3_000);
        assert_eq!(split.burn_recipient, BURN_RECYCLE_VAULT);
        assert_eq!(split.validator + split.burn_recycle, 10_000);

        let split = split_gas_payment(10_001);
        assert_eq!(split.validator, 7_000);
        assert_eq!(split.burn_recycle, 3_001);
        assert_eq!(split.validator + split.burn_recycle, 10_001);

        let split = split_gas_payment(1);
        assert_eq!(split.validator, 0);
        assert_eq!(split.burn_recycle, 1);
        assert_eq!(split.validator + split.burn_recycle, 1);
    }

    #[test]
    fn configured_minimum_base_fee_is_applied() {
        let config = Eip1559Config::new(1);
        assert_eq!(next_base_fee(config, 1, 0, 30_000_000), 1);
        assert_eq!(next_base_fee(config, 1, 15_000_000, 30_000_000), 1);
    }

    #[test]
    fn gas_burn_feeds_consensus_recycling_accounting() {
        let state = MiningPoolState::phase2_initial();
        let next = apply_gas_burn_to_mining_pool(
            state,
            digynotary_chainspec::SUPERNODE_PHASE_START_BLOCK,
            10_000,
        )
        .unwrap();

        assert_eq!(
            next.remaining_mining_pool,
            state.remaining_mining_pool - digynotary_chainspec::SUPERNODE_INITIAL_REWARD_BASE_UNITS
                + 3_000
        );
    }
}
