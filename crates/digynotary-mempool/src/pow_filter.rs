//! Lightweight transaction proof-of-work anti-spam filter.

use alloc::vec::Vec;
use alloy_primitives::{B256, keccak256};

/// Proof-of-work filter configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PowFilterConfig {
    /// Required number of leading zero bits.
    pub difficulty_bits: u16,
}

/// Proof-of-work validation errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowFilterError {
    /// Difficulty is outside the supported 0..=256 range.
    InvalidDifficulty,
    /// The transaction proof does not meet the required difficulty.
    InsufficientPow,
}

/// Lightweight hash-based transaction proof-of-work filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PowFilter {
    config: PowFilterConfig,
}

impl PowFilter {
    /// Creates a filter with a validated difficulty.
    pub fn new(difficulty_bits: u16) -> Result<Self, PowFilterError> {
        if difficulty_bits > 256 {
            return Err(PowFilterError::InvalidDifficulty);
        }
        Ok(Self {
            config: PowFilterConfig { difficulty_bits },
        })
    }

    /// Calculates the transaction PoW hash.
    pub fn hash(payload: &[u8], nonce: u64) -> B256 {
        let mut input = Vec::with_capacity(payload.len() + 8);
        input.extend_from_slice(payload);
        input.extend_from_slice(&nonce.to_be_bytes());
        keccak256(&input)
    }

    /// Validates that the transaction nonce produces sufficient leading zero bits.
    pub fn verify(&self, payload: &[u8], nonce: u64) -> Result<(), PowFilterError> {
        let hash = Self::hash(payload, nonce);
        let leading_zero_bits = leading_zero_bits(&hash);
        if u16::from(leading_zero_bits) >= self.config.difficulty_bits {
            Ok(())
        } else {
            Err(PowFilterError::InsufficientPow)
        }
    }
}

fn leading_zero_bits(hash: &B256) -> u8 {
    let mut bits = 0_u8;
    for byte in hash.as_slice() {
        if *byte == 0 {
            bits += 8;
        } else {
            bits += byte.leading_zeros() as u8;
            break;
        }
    }
    bits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_transaction_pow_at_required_difficulty() {
        let filter = PowFilter::new(8).unwrap();
        let payload = b"digynotary anti-spam";
        let nonce = (0_u64..10_000)
            .find(|nonce| filter.verify(payload, *nonce).is_ok())
            .expect("a valid nonce should be found");

        assert_eq!(filter.verify(payload, nonce), Ok(()));
    }

    #[test]
    fn rejects_insufficient_pow() {
        let filter = PowFilter::new(256).unwrap();
        assert_eq!(
            filter.verify(b"transaction", 0),
            Err(PowFilterError::InsufficientPow)
        );
    }
}
