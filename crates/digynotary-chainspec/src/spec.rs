//! DigyNotary Mainnet and Testnet chain specifications.

use crate::constants::{
    DGN_CORE_DEVELOPMENT_BASE_UNITS, DGN_ECOSYSTEM_TREASURY_BASE_UNITS,
    DGN_LIQUIDITY_POOL_BASE_UNITS, EIP7212_ACTIVATION_BLOCK, GENESIS_EXTRA_DATA, GENESIS_GAS_LIMIT,
    MAINNET_CHAIN_ID, SUPERNODE_PHASE_START_BLOCK, TESTNET_CHAIN_ID,
};
use alloy_genesis::{ChainConfig, Genesis, GenesisAccount};
use alloy_primitives::{Bytes, U256};
use reth_chainspec::{Chain, ChainSpec, ChainSpecBuilder};
use reth_ethereum_forks::{ChainHardforks, DEV_HARDFORKS, ForkCondition, hardfork};

hardfork!(DigyNotaryHardfork {
    Eip7212,
    Supernodes,
});

fn initial_genesis(chain_id: u64) -> Genesis {
    let timestamp = if chain_id == TESTNET_CHAIN_ID { 1 } else { 0 };
    let mut genesis = Genesis {
        config: ChainConfig {
            chain_id,
            ..Default::default()
        },
        extra_data: Bytes::from_static(GENESIS_EXTRA_DATA),
        gas_limit: GENESIS_GAS_LIMIT,
        timestamp,
        ..Default::default()
    };

    let (dex_liquidity, core_development, ecosystem_treasury) = if chain_id == MAINNET_CHAIN_ID {
        (
            crate::constants::MAINNET_DEX_LIQUIDITY_ADDRESS,
            crate::constants::MAINNET_CORE_DEVELOPMENT_ADDRESS,
            crate::constants::MAINNET_ECOSYSTEM_TREASURY_ADDRESS,
        )
    } else if chain_id == TESTNET_CHAIN_ID {
        (
            crate::constants::TESTNET_DEX_LIQUIDITY_ADDRESS,
            crate::constants::TESTNET_CORE_DEVELOPMENT_ADDRESS,
            crate::constants::TESTNET_ECOSYSTEM_TREASURY_ADDRESS,
        )
    } else {
        panic!("unsupported DigyNotary chain ID");
    };

    genesis.alloc.insert(
        dex_liquidity,
        GenesisAccount {
            balance: U256::from(DGN_LIQUIDITY_POOL_BASE_UNITS),
            ..Default::default()
        },
    );
    genesis.alloc.insert(
        core_development,
        GenesisAccount {
            balance: U256::from(DGN_CORE_DEVELOPMENT_BASE_UNITS),
            ..Default::default()
        },
    );
    genesis.alloc.insert(
        ecosystem_treasury,
        GenesisAccount {
            balance: U256::from(DGN_ECOSYSTEM_TREASURY_BASE_UNITS),
            ..Default::default()
        },
    );

    genesis
}

fn digynotary_hardforks() -> ChainHardforks {
    let mut forks = (*DEV_HARDFORKS).clone();
    forks.insert(
        DigyNotaryHardfork::Eip7212,
        ForkCondition::Block(EIP7212_ACTIVATION_BLOCK),
    );
    forks.insert(
        DigyNotaryHardfork::Supernodes,
        ForkCondition::Block(SUPERNODE_PHASE_START_BLOCK),
    );
    forks
}

fn chain_spec(chain_id: u64) -> ChainSpec {
    ChainSpecBuilder::default()
        .chain(Chain::from(chain_id))
        .genesis(initial_genesis(chain_id))
        .with_forks(digynotary_hardforks())
        .build()
}

/// Builds the DigyNotary Mainnet chain specification.
pub fn mainnet_chain_spec() -> ChainSpec {
    chain_spec(MAINNET_CHAIN_ID)
}

/// Builds the DigyNotary Testnet chain specification.
pub fn testnet_chain_spec() -> ChainSpec {
    chain_spec(TESTNET_CHAIN_ID)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::{
        BURN_RECYCLE_VAULT, DGN_BASE_UNITS_PER_TOKEN, DGN_DECIMALS, DGN_HARD_CAP_BASE_UNITS,
        DGN_PHASE1_SUPPLY_BASE_UNITS, DGN_SUPERNODE_POOL_BASE_UNITS, EIP7212_ACTIVATION_BLOCK,
        GAS_FEE_BURN_BPS, MAINNET_CORE_DEVELOPMENT_ADDRESS, MAINNET_DEX_LIQUIDITY_ADDRESS,
        MAINNET_ECOSYSTEM_TREASURY_ADDRESS, PHASE2_BLOCK_TIME_MS, POW_PHASE_END_BLOCK,
        POW_REWARD_PER_BLOCK_BASE_UNITS, SUPERNODE_INITIAL_REWARD_BASE_UNITS,
        SUPERNODE_MIN_STAKE_BASE_UNITS, SUPERNODE_REWARD_REDUCTION_DENOMINATOR,
        SUPERNODE_REWARD_REDUCTION_NUMERATOR, TESTNET_CORE_DEVELOPMENT_ADDRESS,
        TESTNET_DEX_LIQUIDITY_ADDRESS, TESTNET_ECOSYSTEM_TREASURY_ADDRESS,
    };
    use reth_ethereum_forks::{EthereumHardfork, Hardforks};

    #[test]
    fn mainnet_and_testnet_have_distinct_chain_ids() {
        let mainnet = mainnet_chain_spec();
        let testnet = testnet_chain_spec();
        assert_eq!(mainnet.chain.id(), MAINNET_CHAIN_ID);
        assert_eq!(testnet.chain.id(), TESTNET_CHAIN_ID);
        assert_eq!(mainnet.genesis.config.chain_id, MAINNET_CHAIN_ID);
        assert_eq!(testnet.genesis.config.chain_id, TESTNET_CHAIN_ID);
        assert_ne!(mainnet.genesis_hash(), testnet.genesis_hash());
    }

    #[test]
    fn mainnet_and_testnet_genesis_addresses_are_isolated() {
        let mainnet = mainnet_chain_spec();
        let testnet = testnet_chain_spec();
        assert_eq!(
            GENESIS_EXTRA_DATA,
            "La verdad vive en cada nodo, si lo apagas eres un corrupto".as_bytes()
        );
        assert_eq!(mainnet.genesis.extra_data.as_ref(), GENESIS_EXTRA_DATA);
        assert_eq!(testnet.genesis.extra_data.as_ref(), GENESIS_EXTRA_DATA);
        assert_eq!(mainnet.genesis.gas_limit, GENESIS_GAS_LIMIT);
        assert_eq!(testnet.genesis.gas_limit, GENESIS_GAS_LIMIT);
        assert!(mainnet.is_fork_active_at_block(EthereumHardfork::London, 0));
        assert!(mainnet.is_fork_active_at_timestamp(EthereumHardfork::Shanghai, 0));
        assert!(mainnet.is_fork_active_at_timestamp(EthereumHardfork::Cancun, 0));
        assert_eq!(
            MAINNET_DEX_LIQUIDITY_ADDRESS,
            alloy_primitives::address!("0x318E8290F28E1F23a549F8befC41cA1822D35fd3")
        );
        assert_eq!(
            MAINNET_CORE_DEVELOPMENT_ADDRESS,
            alloy_primitives::address!("0x370333D1564391AA5A23bF181490951F0b410E98")
        );
        assert_eq!(
            MAINNET_ECOSYSTEM_TREASURY_ADDRESS,
            alloy_primitives::address!("0x9FbF3436906bA6254e53b920fb1dEE376E07ED67")
        );

        assert_eq!(
            mainnet
                .genesis
                .alloc
                .get(&MAINNET_DEX_LIQUIDITY_ADDRESS)
                .unwrap()
                .balance,
            U256::from(DGN_LIQUIDITY_POOL_BASE_UNITS)
        );
        assert_eq!(
            mainnet
                .genesis
                .alloc
                .get(&MAINNET_CORE_DEVELOPMENT_ADDRESS)
                .unwrap()
                .balance,
            U256::from(DGN_CORE_DEVELOPMENT_BASE_UNITS)
        );
        assert_eq!(
            mainnet
                .genesis
                .alloc
                .get(&MAINNET_ECOSYSTEM_TREASURY_ADDRESS)
                .unwrap()
                .balance,
            U256::from(DGN_ECOSYSTEM_TREASURY_BASE_UNITS)
        );

        assert_eq!(
            testnet
                .genesis
                .alloc
                .get(&TESTNET_DEX_LIQUIDITY_ADDRESS)
                .unwrap()
                .balance,
            U256::from(DGN_LIQUIDITY_POOL_BASE_UNITS)
        );
        assert_eq!(
            testnet
                .genesis
                .alloc
                .get(&TESTNET_CORE_DEVELOPMENT_ADDRESS)
                .unwrap()
                .balance,
            U256::from(DGN_CORE_DEVELOPMENT_BASE_UNITS)
        );
        assert_eq!(
            testnet
                .genesis
                .alloc
                .get(&TESTNET_ECOSYSTEM_TREASURY_ADDRESS)
                .unwrap()
                .balance,
            U256::from(DGN_ECOSYSTEM_TREASURY_BASE_UNITS)
        );

        assert!(
            !mainnet
                .genesis
                .alloc
                .contains_key(&TESTNET_DEX_LIQUIDITY_ADDRESS)
        );
        assert!(
            !mainnet
                .genesis
                .alloc
                .contains_key(&TESTNET_CORE_DEVELOPMENT_ADDRESS)
        );
        assert!(
            !mainnet
                .genesis
                .alloc
                .contains_key(&TESTNET_ECOSYSTEM_TREASURY_ADDRESS)
        );
        assert!(
            !testnet
                .genesis
                .alloc
                .contains_key(&MAINNET_DEX_LIQUIDITY_ADDRESS)
        );
        assert!(
            !testnet
                .genesis
                .alloc
                .contains_key(&MAINNET_CORE_DEVELOPMENT_ADDRESS)
        );
        assert!(
            !testnet
                .genesis
                .alloc
                .contains_key(&MAINNET_ECOSYSTEM_TREASURY_ADDRESS)
        );
    }

    #[test]
    fn protocol_constants_match_dgn_v2() {
        assert_eq!(DGN_DECIMALS, 8);
        assert_eq!(DGN_BASE_UNITS_PER_TOKEN, 100_000_000);
        assert_eq!(
            DGN_HARD_CAP_BASE_UNITS,
            100_000_000_000 * DGN_BASE_UNITS_PER_TOKEN
        );
        assert_eq!(
            POW_REWARD_PER_BLOCK_BASE_UNITS,
            10_000 * DGN_BASE_UNITS_PER_TOKEN
        );
        assert_eq!(
            SUPERNODE_INITIAL_REWARD_BASE_UNITS,
            100 * DGN_BASE_UNITS_PER_TOKEN
        );
        assert_eq!(
            SUPERNODE_MIN_STAKE_BASE_UNITS,
            10_000_000 * DGN_BASE_UNITS_PER_TOKEN
        );
        assert_eq!(POW_PHASE_END_BLOCK, 10_000);
        assert_eq!(SUPERNODE_PHASE_START_BLOCK, 10_001);
        assert_eq!(PHASE2_BLOCK_TIME_MS, 400);
        assert_eq!(SUPERNODE_REWARD_REDUCTION_NUMERATOR, 88);
        assert_eq!(SUPERNODE_REWARD_REDUCTION_DENOMINATOR, 100);
        assert_eq!(GAS_FEE_BURN_BPS, 3_000);
        assert_eq!(EIP7212_ACTIVATION_BLOCK, 0);
        assert_eq!(
            DGN_PHASE1_SUPPLY_BASE_UNITS
                + DGN_SUPERNODE_POOL_BASE_UNITS
                + DGN_LIQUIDITY_POOL_BASE_UNITS
                + DGN_CORE_DEVELOPMENT_BASE_UNITS
                + DGN_ECOSYSTEM_TREASURY_BASE_UNITS,
            DGN_HARD_CAP_BASE_UNITS
        );
    }

    #[test]
    fn hardforks_activate_at_protocol_blocks() {
        let spec = mainnet_chain_spec();
        assert!(spec.is_fork_active_at_block(DigyNotaryHardfork::Eip7212, 0));
        assert!(
            spec.is_fork_active_at_block(
                DigyNotaryHardfork::Supernodes,
                SUPERNODE_PHASE_START_BLOCK
            )
        );
        assert!(!spec.is_fork_active_at_block(DigyNotaryHardfork::Supernodes, POW_PHASE_END_BLOCK));
    }

    #[test]
    fn burn_vault_has_official_address() {
        assert_eq!(
            BURN_RECYCLE_VAULT,
            alloy_primitives::address!("0x000000000000000000000000000000000000dEaD")
        );
    }
}
