//! EVM policy, precompile configuration, and hybrid transaction types for DGN.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

mod gas;
#[cfg(feature = "ml-dsa")]
mod ml_dsa;
mod precompiles;
mod tx_type;

pub use digynotary_chainspec::{BURN_RECYCLE_VAULT, EIP7212_ACTIVATION_BLOCK, GAS_FEE_BURN_BPS};
pub use gas::{
    Eip1559Config, GasSplit, apply_gas_burn_to_mining_pool, next_base_fee, split_gas_payment,
};
#[cfg(feature = "ml-dsa")]
pub use ml_dsa::{MlDsaDilithium3Verifier, MlDsaVerificationError};
pub use precompiles::{
    Eip7212PrecompileConfig, MlDsaVerifier, PrecompileKind, PrecompileRegistration,
    PrecompileRegistry,
};
pub use tx_type::{HYBRID_TX_TYPE, HybridTxEnvelope, HybridTxError, PqAlgorithm};
