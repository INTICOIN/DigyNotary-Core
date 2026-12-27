//! Immutable protocol constants for DigyNotary (DGN) v2.0.

use alloy_primitives::{Address, address};

/// Number of base units in one DGN.
pub const DGN_DECIMALS: u8 = 8;

/// Number of base units in one DGN (`10^8`).
pub const DGN_BASE_UNITS_PER_TOKEN: u128 = 100_000_000;

/// Absolute DGN supply limit: 100,000,000,000 DGN.
pub const DGN_HARD_CAP_BASE_UNITS: u128 = 100_000_000_000 * DGN_BASE_UNITS_PER_TOKEN;

/// Phase 1 PoW reward per block: 10,000 DGN.
pub const POW_REWARD_PER_BLOCK_BASE_UNITS: u128 = 10_000 * DGN_BASE_UNITS_PER_TOKEN;

/// Initial Phase 2 Supernode reward per block: 100 DGN.
pub const SUPERNODE_INITIAL_REWARD_BASE_UNITS: u128 = 100 * DGN_BASE_UNITS_PER_TOKEN;

/// Minimum Supernode stake: 10,000,000 DGN.
pub const SUPERNODE_MIN_STAKE_BASE_UNITS: u128 = 10_000_000 * DGN_BASE_UNITS_PER_TOKEN;

/// Last block that can use Phase 1 PoW consensus.
pub const POW_PHASE_END_BLOCK: u64 = 10_000;

/// First block that uses Phase 2 Supernode consensus.
pub const SUPERNODE_PHASE_START_BLOCK: u64 = 10_001;

/// Phase 2 target block time in milliseconds.
pub const PHASE2_BLOCK_TIME_MS: u64 = 400;

/// Genesis block gas limit: 60,000,000 gas.
pub const GENESIS_GAS_LIMIT: u64 = 60_000_000;

/// Annual Supernode reward reduction numerator (88 / 100 = 12% annual reduction).
pub const SUPERNODE_REWARD_REDUCTION_NUMERATOR: u64 = 88;

/// Annual Supernode reward reduction denominator.
pub const SUPERNODE_REWARD_REDUCTION_DENOMINATOR: u64 = 100;

/// Percentage of gas fees burned, expressed in basis points (30%).
pub const GAS_FEE_BURN_BPS: u16 = 3_000;

/// Block at which EIP-7212 secp256r1 support becomes active.
pub const EIP7212_ACTIVATION_BLOCK: u64 = 0;

/// Accounting vault that receives burned DGN for recycling into the mining pool.
pub const BURN_RECYCLE_VAULT: Address = address!("0x000000000000000000000000000000000000dEaD");

/// Genesis extra data bytes for the official DigyNotary genesis inscription.
///
/// Hex origin:
/// `0x4c6120766572646164207669766520656e2063616461206e6f646f2c207369206c6f20617061676173206572657320756e20636f72727570746f`
///
/// UTF-8 origin:
/// `La verdad vive en cada nodo, si lo apagas eres un corrupto`
pub const GENESIS_EXTRA_DATA: &[u8] = &[
    0x4c, 0x61, 0x20, 0x76, 0x65, 0x72, 0x64, 0x61, 0x64, 0x20, 0x76, 0x69, 0x76, 0x65, 0x20, 0x65,
    0x6e, 0x20, 0x63, 0x61, 0x64, 0x61, 0x20, 0x6e, 0x6f, 0x64, 0x6f, 0x2c, 0x20, 0x73, 0x69, 0x20,
    0x6c, 0x6f, 0x20, 0x61, 0x70, 0x61, 0x67, 0x61, 0x73, 0x20, 0x65, 0x72, 0x65, 0x73, 0x20, 0x75,
    0x6e, 0x20, 0x63, 0x6f, 0x72, 0x72, 0x75, 0x70, 0x74, 0x6f,
];

/// Testnet DEX liquidity and bridge allocation: 15,000,000,000 DGN.
pub const TESTNET_DEX_LIQUIDITY_ADDRESS: Address =
    address!("0x4C3076166eAe46752A0a473609d06078a7caDDCD");

/// Testnet core development and vesting allocation: 15,000,000,000 DGN.
pub const TESTNET_CORE_DEVELOPMENT_ADDRESS: Address =
    address!("0x90407D58b35e13A2FC4c1ba78f9016C48355BbD9");

/// Testnet ecosystem treasury and grants allocation: 10,000,000,000 DGN.
pub const TESTNET_ECOSYSTEM_TREASURY_ADDRESS: Address =
    address!("0x256F526333d4D95d8247a91E6Cd902D91711e4A7");

/// Mainnet DEX liquidity and bridge allocation: 15,000,000,000 DGN.
pub const MAINNET_DEX_LIQUIDITY_ADDRESS: Address =
    address!("0x318E8290F28E1F23a549F8befC41cA1822D35fd3");

/// Mainnet core development and vesting allocation: 15,000,000,000 DGN.
pub const MAINNET_CORE_DEVELOPMENT_ADDRESS: Address =
    address!("0x370333D1564391AA5A23bF181490951F0b410E98");

/// Mainnet ecosystem treasury and grants allocation: 10,000,000,000 DGN.
pub const MAINNET_ECOSYSTEM_TREASURY_ADDRESS: Address =
    address!("0x9FbF3436906bA6254e53b920fb1dEE376E07ED67");

/// Phase 1 PoW allocation: 100,000,000 DGN.
pub const DGN_PHASE1_SUPPLY_BASE_UNITS: u128 = 100_000_000 * DGN_BASE_UNITS_PER_TOKEN;

/// Phase 2 Supernode mining pool: 59,900,000,000 DGN.
pub const DGN_SUPERNODE_POOL_BASE_UNITS: u128 = 59_900_000_000 * DGN_BASE_UNITS_PER_TOKEN;

/// DEX liquidity and bridge allocation: 15,000,000,000 DGN.
pub const DGN_LIQUIDITY_POOL_BASE_UNITS: u128 = 15_000_000_000 * DGN_BASE_UNITS_PER_TOKEN;

/// Core development and vesting allocation: 15,000,000,000 DGN.
pub const DGN_CORE_DEVELOPMENT_BASE_UNITS: u128 = 15_000_000_000 * DGN_BASE_UNITS_PER_TOKEN;

/// Ecosystem treasury and grants allocation: 10,000,000,000 DGN.
pub const DGN_ECOSYSTEM_TREASURY_BASE_UNITS: u128 = 10_000_000_000 * DGN_BASE_UNITS_PER_TOKEN;

/// Mainnet Chain ID.
pub const MAINNET_CHAIN_ID: u64 = 77_440;

/// Testnet Chain ID.
pub const TESTNET_CHAIN_ID: u64 = 77_441;

// Supply accounting:
// 100M Phase 1 + 59.9B Supernodes + 15B liquidity + 15B development
// + 10B treasury = 100B DGN.
//
// Burn recycling is an accounting operation: burned DGN is added to the
// remaining mining pool, while the total circulating/emitted accounting
// remains bounded by DGN_HARD_CAP_BASE_UNITS.
