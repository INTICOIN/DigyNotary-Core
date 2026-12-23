//! Real ML-DSA/Dilithium3 verification adapter.

use crate::precompiles::MlDsaVerifier;
use pqcrypto_dilithium::dilithium3::{DetachedSignature, PublicKey, verify_detached_signature};
use pqcrypto_traits::sign::{DetachedSignature as _, PublicKey as _, VerificationError};

/// Errors from the real Dilithium3 verifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MlDsaVerificationError {
    /// The public key has an invalid length or encoding.
    InvalidPublicKey,
    /// The detached signature has an invalid length or encoding.
    InvalidSignatureEncoding,
    /// The signature failed cryptographic verification.
    InvalidSignature,
    /// The verifier returned an unknown verification error.
    UnknownVerificationError,
}

/// Real ML-DSA/Dilithium3 verifier using `pqcrypto-dilithium`.
#[derive(Debug, Clone, Copy, Default)]
pub struct MlDsaDilithium3Verifier;

impl MlDsaVerifier for MlDsaDilithium3Verifier {
    type Error = MlDsaVerificationError;

    fn verify_ml_dsa(
        &self,
        public_key: &[u8],
        message: &[u8],
        signature: &[u8],
    ) -> Result<bool, Self::Error> {
        let public_key = PublicKey::from_bytes(public_key)
            .map_err(|_| MlDsaVerificationError::InvalidPublicKey)?;
        let signature = DetachedSignature::from_bytes(signature)
            .map_err(|_| MlDsaVerificationError::InvalidSignatureEncoding)?;

        match verify_detached_signature(&signature, message, &public_key) {
            Ok(()) => Ok(true),
            Err(VerificationError::InvalidSignature) => Ok(false),
            Err(_) => Err(MlDsaVerificationError::UnknownVerificationError),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pqcrypto_dilithium::dilithium3::{detached_sign, keypair};

    #[test]
    fn dilithium3_adapter_accepts_and_rejects_signatures() {
        let (public_key, secret_key) = keypair();
        let message = b"digynotary tx type 0x04";
        let signature = detached_sign(message, &secret_key);
        let verifier = MlDsaDilithium3Verifier;

        assert_eq!(
            verifier.verify_ml_dsa(public_key.as_bytes(), message, signature.as_bytes(),),
            Ok(true)
        );
        assert_eq!(
            verifier.verify_ml_dsa(
                public_key.as_bytes(),
                b"tampered message",
                signature.as_bytes(),
            ),
            Ok(false)
        );
    }
}
