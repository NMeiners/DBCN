use std::path::Path;

use async_trait::async_trait;

use crate::core::models::task::{TaskEnvelope, TaskProgressEnvelope, TaskResultEnvelope};

/// Errors emitted by storage providers.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("I/O failure: {0}")]
    Io(String),
    #[error("integrity verification failed")]
    IntegrityViolation,
    #[error("path not found: {0}")]
    NotFound(String),
    #[error("permission denied for path: {0}")]
    PermissionDenied(String),
    #[error("invalid path outside root: {0}")]
    InvalidPath(String),
    #[error("backend unavailable: {0}")]
    Unavailable(String),
}

/// Errors related to paging operations.
#[derive(Debug, thiserror::Error)]
pub enum PagerError {
    #[error("storage error: {0}")]
    Storage(#[from] StorageError),
    #[error("key not found: {0}")]
    MissingKey(String),
    #[error("paging data corrupted for key: {0}")]
    Corrupted(String),
}

/// Resource sampling failures.
#[derive(Debug, thiserror::Error)]
pub enum ResourceError {
    #[error("metric unavailable: {0}")]
    Unsupported(&'static str),
    #[error("provider failure: {0}")]
    ProviderFailure(String),
}

/// Network layer errors.
#[derive(Debug, thiserror::Error)]
pub enum NetworkError {
    #[error("transport failure: {0}")]
    Transport(String),
    #[error("protocol violation: {0}")]
    Protocol(String),
    #[error("request timed out")]
    Timeout,
    #[error("shutdown requested")]
    Shutdown,
}

/// Cryptographic operation failures.
#[derive(Debug, thiserror::Error, Clone)]
pub enum CryptoError {
    #[error("unsupported algorithm: {0}")]
    UnsupportedAlgorithm(String),
    #[error("signature verification failed")]
    InvalidSignature,
    #[error("encryption failure")]
    EncryptFailure,
    #[error("decryption failure")]
    DecryptFailure,
    #[error("hash mismatch")]
    HashMismatch,
    #[error("key unavailable: {0}")]
    KeyUnavailable(String),
}

#[async_trait]
pub trait StorageBackend: Send + Sync {
    async fn read(&self, path: &Path) -> Result<Vec<u8>, StorageError>;
    async fn write(&self, path: &Path, data: &[u8]) -> Result<(), StorageError>;
    async fn exists(&self, path: &Path) -> Result<bool, StorageError>;
    async fn delete(&self, path: &Path) -> Result<(), StorageError>;
    async fn create_dir_all(&self, path: &Path) -> Result<(), StorageError>;
}

#[async_trait]
pub trait Pager: Send + Sync {
    async fn page_out(&self, key: &str, data: &[u8]) -> Result<(), PagerError>;
    async fn page_in(&self, key: &str) -> Result<Vec<u8>, PagerError>;
    async fn evict(&self, key: &str) -> Result<(), PagerError>;
}

#[async_trait]
pub trait PlatformResourceProvider: Send + Sync {
    async fn cpu_usage_percent(&self) -> Result<f32, ResourceError>;
    async fn memory_used_bytes(&self) -> Result<u64, ResourceError>;
    async fn memory_total_bytes(&self) -> Result<u64, ResourceError>;
    async fn io_activity_score(&self) -> Result<f32, ResourceError>;
    async fn temperature_celsius(&self) -> Result<Option<f32>, ResourceError>;
    async fn battery_level_percent(&self) -> Result<Option<u8>, ResourceError>;
    async fn user_active(&self) -> Result<bool, ResourceError>;
}

#[async_trait]
pub trait NetworkBridge: Send + Sync {
    async fn fetch_tasks(&self, max: usize) -> Result<Vec<TaskEnvelope>, NetworkError>;
    async fn submit_result(&self, result: TaskResultEnvelope) -> Result<(), NetworkError>;
    async fn send_progress(&self, progress: TaskProgressEnvelope) -> Result<(), NetworkError>;
    async fn heartbeat(&self) -> Result<(), NetworkError>;
}

pub trait SecurityProvider: Send + Sync {
    fn sign(&self, data: &[u8]) -> Result<Vec<u8>, CryptoError>;
    fn verify(&self, data: &[u8], signature: &[u8]) -> Result<(), CryptoError>;
    fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, CryptoError>;
    fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>, CryptoError>;
}

pub trait IntegrityChecker: Send + Sync {
    fn hash(&self, data: &[u8]) -> Result<Vec<u8>, CryptoError>;
    fn verify_hash(&self, data: &[u8], expected: &[u8]) -> Result<(), CryptoError>;
}
