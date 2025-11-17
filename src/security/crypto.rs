use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use ed25519_dalek::Signer;
use rand::rngs::OsRng;
use rand::RngCore;

use crate::app::config::SecurityConfig;
use crate::core::interface::{CryptoError, SecurityProvider};

use super::integrity::DefaultIntegrityChecker;
use super::key_mgmt::{KeyMaterial, KeyStore};

/// Supported hashing algorithms.
#[derive(Clone, Debug)]
pub enum HashAlgorithm {
    Sha256,
}

impl HashAlgorithm {
    pub fn from_config(config: &SecurityConfig) -> Result<Self, CryptoError> {
        match config.hash_algorithm.as_str() {
            "sha256" => Ok(HashAlgorithm::Sha256),
            other => Err(CryptoError::UnsupportedAlgorithm(other.to_string())),
        }
    }
}

/// Supported signature algorithms.
#[derive(Clone, Debug)]
pub enum SignatureAlgorithm {
    Ed25519,
}

impl SignatureAlgorithm {
    pub fn from_config(config: &SecurityConfig) -> Result<Self, CryptoError> {
        match config.signature_algorithm.as_str() {
            "ed25519" => Ok(SignatureAlgorithm::Ed25519),
            other => Err(CryptoError::UnsupportedAlgorithm(other.to_string())),
        }
    }
}

/// Supported symmetric encryption algorithms.
#[derive(Clone, Debug)]
pub enum EncryptionAlgorithm {
    Aes256Gcm,
}

impl EncryptionAlgorithm {
    pub fn from_config(config: &SecurityConfig) -> Result<Self, CryptoError> {
        match config.encryption_algorithm.as_str() {
            "aes-gcm" => Ok(EncryptionAlgorithm::Aes256Gcm),
            other => Err(CryptoError::UnsupportedAlgorithm(other.to_string())),
        }
    }
}

/// Bundle of the specific algorithms selected for this host.
#[derive(Clone, Debug)]
pub struct CryptoAlgorithms {
    pub hash: HashAlgorithm,
    pub signature: SignatureAlgorithm,
    pub encryption: EncryptionAlgorithm,
}

impl CryptoAlgorithms {
    pub fn from_config(config: &SecurityConfig) -> Result<Self, CryptoError> {
        Ok(Self {
            hash: HashAlgorithm::from_config(config)?,
            signature: SignatureAlgorithm::from_config(config)?,
            encryption: EncryptionAlgorithm::from_config(config)?,
        })
    }
}

/// Concrete security provider used by the host daemon.
pub struct HostSecurityProvider {
    key_material: KeyMaterial,
    algorithms: CryptoAlgorithms,
}

impl HostSecurityProvider {
    pub fn initialize(
        config: &SecurityConfig,
    ) -> Result<(Self, DefaultIntegrityChecker), CryptoError> {
        let keystore = KeyStore::from_config(config)?;
        let key_material = keystore.load_or_generate()?;
        let algorithms = CryptoAlgorithms::from_config(config)?;
        let integrity = DefaultIntegrityChecker::new(algorithms.hash.clone());
        Ok((
            Self {
                key_material,
                algorithms,
            },
            integrity,
        ))
    }

    fn cipher(&self) -> Result<Aes256Gcm, CryptoError> {
        match self.algorithms.encryption {
            EncryptionAlgorithm::Aes256Gcm => {
                use aes_gcm::aead::generic_array::GenericArray;
                let key = GenericArray::from_slice(&self.key_material.encryption_key);
                Ok(Aes256Gcm::new(key))
            }
        }
    }
}

impl SecurityProvider for HostSecurityProvider {
    fn sign(&self, data: &[u8]) -> Result<Vec<u8>, CryptoError> {
        match self.algorithms.signature {
            SignatureAlgorithm::Ed25519 => {
                Ok(self.key_material.signing.sign(data).to_bytes().to_vec())
            }
        }
    }

    fn verify(&self, data: &[u8], signature: &[u8]) -> Result<(), CryptoError> {
        use ed25519_dalek::{Signature, Verifier};
        let sig = Signature::from_bytes(signature).map_err(|_| CryptoError::InvalidSignature)?;
        self.key_material
            .signing
            .public
            .verify(data, &sig)
            .map_err(|_| CryptoError::InvalidSignature)
    }

    fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let cipher = self.cipher()?;
        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let mut ciphertext = cipher
            .encrypt(nonce, plaintext)
            .map_err(|_| CryptoError::EncryptFailure)?;
        let mut output = nonce_bytes.to_vec();
        output.append(&mut ciphertext);
        Ok(output)
    }

    fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>, CryptoError> {
        if ciphertext.len() < 12 {
            return Err(CryptoError::DecryptFailure);
        }
        let cipher = self.cipher()?;
        let (nonce_bytes, payload) = ciphertext.split_at(12);
        let nonce = Nonce::from_slice(nonce_bytes);
        cipher
            .decrypt(nonce, payload)
            .map_err(|_| CryptoError::DecryptFailure)
    }
}
