//! Chain specifications and protocol constants for DigyNotary (DGN) v2.0.

#![cfg_attr(not(feature = "std"), no_std)]

mod constants;
mod spec;

pub use constants::*;
pub use spec::{DigyNotaryHardfork, mainnet_chain_spec, testnet_chain_spec};
