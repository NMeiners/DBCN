use sha2::{Digest, Sha256};

use crate::core::interface::{CryptoError, IntegrityChecker};

use super::crypto::HashAlgorithm;

/// Default integrity checker that wraps the configured hash algorithm.
pub struct DefaultIntegrityChecker {
    pub(crate) algorithm: HashAlgorithm,
}

impl DefaultIntegrityChecker {
    pub fn new(algorithm: HashAlgorithm) -> Self {
        Self { algorithm }
    }
}

impl IntegrityChecker for DefaultIntegrityChecker {
    fn hash(&self, data: &[u8]) -> Result<Vec<u8>, CryptoError> {
        match self.algorithm {
            HashAlgorithm::Sha256 => {
                let mut hasher = Sha256::new();
                hasher.update(data);
                Ok(hasher.finalize().to_vec())
            }
        }
    }

    fn verify_hash(&self, data: &[u8], expected: &[u8]) -> Result<(), CryptoError> {
        let computed = self.hash(data)?;
        if computed == expected {
            Ok(())
        } else {
            Err(CryptoError::HashMismatch)
        }
    }
}
