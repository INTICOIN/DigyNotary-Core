//! EIP-2718 typed envelope for hybrid ECDSA + ML-DSA transactions.

use alloc::vec::Vec;
use alloy_primitives::{Address, Bytes};
use alloy_rlp::{Decodable, Encodable, Header, Rlp};

/// EIP-2718 transaction type identifier for hybrid DGN transactions.
pub const HYBRID_TX_TYPE: u8 = 0x04;

/// Post-quantum signature algorithm encoded in the hybrid transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PqAlgorithm {
    /// CRYSTALS-Dilithium / NIST ML-DSA.
    MlDsa,
}

impl PqAlgorithm {
    const fn encoded_id(self) -> u8 {
        match self {
            Self::MlDsa => 0x01,
        }
    }

    fn decode(encoded_id: u8) -> Result<Self, HybridTxError> {
        match encoded_id {
            0x01 => Ok(Self::MlDsa),
            other => Err(HybridTxError::UnsupportedPqAlgorithm(other)),
        }
    }
}

/// Hybrid ECDSA + ML-DSA transaction envelope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HybridTxEnvelope {
    /// Chain ID.
    pub chain_id: u64,
    /// Sender nonce.
    pub nonce: u64,
    /// Gas limit.
    pub gas_limit: u64,
    /// Maximum fee per gas.
    pub max_fee_per_gas: u128,
    /// Maximum priority fee per gas.
    pub max_priority_fee_per_gas: u128,
    /// Recipient.
    pub to: Address,
    /// Value transferred.
    pub value: u128,
    /// Transaction call data.
    pub data: Bytes,
    /// ECDSA signature bytes.
    pub ecdsa_signature: Bytes,
    /// Post-quantum signature algorithm.
    pub pq_algorithm: PqAlgorithm,
    /// ML-DSA/Dilithium signature bytes.
    pub pq_signature: Bytes,
}

/// Errors produced by hybrid transaction envelope decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HybridTxError {
    /// The EIP-2718 type byte is not 0x04.
    InvalidTxType,
    /// The RLP payload is malformed.
    InvalidRlp,
    /// A required RLP field is missing.
    MissingField,
    /// The RLP list contains extra fields.
    TrailingFields,
    /// The encoded post-quantum algorithm is unsupported.
    UnsupportedPqAlgorithm(u8),
}

impl HybridTxEnvelope {
    /// Encodes the transaction as an EIP-2718 typed envelope: `0x04 || RLP(list)`.
    pub fn encode(&self) -> Vec<u8> {
        let mut payload = Vec::new();
        self.chain_id.encode(&mut payload);
        self.nonce.encode(&mut payload);
        self.gas_limit.encode(&mut payload);
        self.max_fee_per_gas.encode(&mut payload);
        self.max_priority_fee_per_gas.encode(&mut payload);
        self.to.encode(&mut payload);
        self.value.encode(&mut payload);
        self.data.as_ref().encode(&mut payload);
        self.ecdsa_signature.as_ref().encode(&mut payload);
        self.pq_algorithm.encoded_id().encode(&mut payload);
        self.pq_signature.as_ref().encode(&mut payload);

        let mut envelope = Vec::with_capacity(payload.len() + 1);
        envelope.push(HYBRID_TX_TYPE);
        Header {
            list: true,
            payload_length: payload.len(),
        }
        .encode(&mut envelope);
        envelope.extend_from_slice(&payload);
        envelope
    }

    /// Decodes an EIP-2718 typed envelope with transaction type `0x04`.
    pub fn decode(envelope: &[u8]) -> Result<Self, HybridTxError> {
        let (&tx_type, payload) = envelope.split_first().ok_or(HybridTxError::InvalidTxType)?;
        if tx_type != HYBRID_TX_TYPE {
            return Err(HybridTxError::InvalidTxType);
        }

        let mut rlp = Rlp::new(payload).map_err(|_| HybridTxError::InvalidRlp)?;
        let chain_id = next(&mut rlp)?;
        let nonce = next(&mut rlp)?;
        let gas_limit = next(&mut rlp)?;
        let max_fee_per_gas = next(&mut rlp)?;
        let max_priority_fee_per_gas = next(&mut rlp)?;
        let to = next(&mut rlp)?;
        let value = next(&mut rlp)?;
        let data = next(&mut rlp)?;
        let ecdsa_signature = next(&mut rlp)?;
        let pq_algorithm_id = next(&mut rlp)?;
        let pq_signature = next(&mut rlp)?;

        if rlp
            .get_next::<u8>()
            .map_err(|_| HybridTxError::InvalidRlp)?
            .is_some()
        {
            return Err(HybridTxError::TrailingFields);
        }

        Ok(Self {
            chain_id,
            nonce,
            gas_limit,
            max_fee_per_gas,
            max_priority_fee_per_gas,
            to,
            value,
            data,
            ecdsa_signature,
            pq_algorithm: PqAlgorithm::decode(pq_algorithm_id)?,
            pq_signature,
        })
    }
}

fn next<T: Decodable>(rlp: &mut Rlp<'_>) -> Result<T, HybridTxError> {
    rlp.get_next()
        .map_err(|_| HybridTxError::InvalidRlp)?
        .ok_or(HybridTxError::MissingField)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloy_primitives::{address, bytes};

    fn envelope() -> HybridTxEnvelope {
        HybridTxEnvelope {
            chain_id: 77_440,
            nonce: 7,
            gas_limit: 60_000_000,
            max_fee_per_gas: 10,
            max_priority_fee_per_gas: 1,
            to: address!("0x1111111111111111111111111111111111111111"),
            value: 123,
            data: bytes!("0x010203"),
            ecdsa_signature: bytes!("0x0102030405060708090a"),
            pq_algorithm: PqAlgorithm::MlDsa,
            pq_signature: bytes!("0xabc0de"),
        }
    }

    #[test]
    fn hybrid_eip2718_envelope_round_trips() {
        let original = envelope();
        let encoded = original.encode();
        assert_eq!(encoded.first(), Some(&HYBRID_TX_TYPE));
        assert_eq!(HybridTxEnvelope::decode(&encoded), Ok(original));
    }

    #[test]
    fn hybrid_envelope_rejects_other_tx_types() {
        let mut encoded = envelope().encode();
        encoded[0] = 0x03;
        assert_eq!(
            HybridTxEnvelope::decode(&encoded),
            Err(HybridTxError::InvalidTxType)
        );
    }
}
