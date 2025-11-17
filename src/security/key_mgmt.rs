use std::fs;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use ed25519_dalek::{Keypair, PublicKey, SecretKey};
use rand::rngs::OsRng;
use rand::RngCore;

use crate::app::config::SecurityConfig;
use crate::core::interface::CryptoError;

/// In-memory key material handed to crypto providers.
pub struct KeyMaterial {
    pub signing: Keypair,
    pub encryption_key: [u8; 32],
}

/// Persistent keystore responsible for host keys.
pub struct KeyStore {
    base: PathBuf,
}

impl KeyStore {
    pub fn from_config(config: &SecurityConfig) -> Result<Self, CryptoError> {
        Ok(Self {
            base: config.key_store_path.clone(),
        })
    }

    pub fn load_or_generate(&self) -> Result<KeyMaterial, CryptoError> {
        fs::create_dir_all(&self.base)
            .map_err(|err| CryptoError::KeyUnavailable(err.to_string()))?;
        let priv_path = self.base.join("host_private.key");
        let pub_path = self.base.join("host_public.key");
        let symmetric_path = self.base.join("symmetric.key");

        if priv_path.exists() && symmetric_path.exists() {
            let priv_bytes = STANDARD
                .decode(
                    fs::read(&priv_path).map_err(|e| CryptoError::KeyUnavailable(e.to_string()))?,
                )
                .map_err(|err| CryptoError::KeyUnavailable(err.to_string()))?;
            let secret = SecretKey::from_bytes(&priv_bytes)
                .map_err(|err| CryptoError::KeyUnavailable(err.to_string()))?;
            let public = if pub_path.exists() {
                let bytes = STANDARD
                    .decode(
                        fs::read(&pub_path)
                            .map_err(|e| CryptoError::KeyUnavailable(e.to_string()))?,
                    )
                    .map_err(|err| CryptoError::KeyUnavailable(err.to_string()))?;
                PublicKey::from_bytes(&bytes)
                    .map_err(|err| CryptoError::KeyUnavailable(err.to_string()))?
            } else {
                PublicKey::from(&secret)
            };
            let signing = Keypair { secret, public };
            let sym_bytes = STANDARD
                .decode(
                    fs::read(&symmetric_path)
                        .map_err(|e| CryptoError::KeyUnavailable(e.to_string()))?,
                )
                .map_err(|err| CryptoError::KeyUnavailable(err.to_string()))?;
            let mut key = [0u8; 32];
            key.copy_from_slice(&sym_bytes[..32]);
            Ok(KeyMaterial {
                signing,
                encryption_key: key,
            })
        } else {
            self.generate_new(&priv_path, &pub_path, &symmetric_path)
        }
    }

    fn generate_new(
        &self,
        priv_path: &Path,
        pub_path: &Path,
        symmetric_path: &Path,
    ) -> Result<KeyMaterial, CryptoError> {
        let mut csprng = OsRng;
        let mut secret_seed = [0u8; 32];
        csprng.fill_bytes(&mut secret_seed);
        let secret = SecretKey::from_bytes(&secret_seed)
            .map_err(|err| CryptoError::KeyUnavailable(err.to_string()))?;
        let public = PublicKey::from(&secret);
        let signing = Keypair { secret, public };
        let private_bytes = signing.secret.to_bytes();
        let public_bytes = signing.public.to_bytes();
        fs::write(priv_path, STANDARD.encode(private_bytes))
            .map_err(|err| CryptoError::KeyUnavailable(err.to_string()))?;
        fs::write(pub_path, STANDARD.encode(public_bytes))
            .map_err(|err| CryptoError::KeyUnavailable(err.to_string()))?;
        let mut enc_key = [0u8; 32];
        csprng.fill_bytes(&mut enc_key);
        fs::write(symmetric_path, STANDARD.encode(enc_key))
            .map_err(|err| CryptoError::KeyUnavailable(err.to_string()))?;
        Ok(KeyMaterial {
            signing,
            encryption_key: enc_key,
        })
    }
}
