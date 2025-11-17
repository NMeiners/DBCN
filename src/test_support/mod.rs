use async_trait::async_trait;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tokio::sync::Mutex;

use crate::core::interface::{
    CryptoError, IntegrityChecker, NetworkBridge, NetworkError, Pager, PagerError,
    PlatformResourceProvider, ResourceError, SecurityProvider, StorageBackend, StorageError,
};
use crate::core::models::task::{TaskEnvelope, TaskProgressEnvelope, TaskResultEnvelope};

/// Simple in-memory storage backend for tests.
pub struct InMemoryStorageBackend {
    files: Mutex<HashMap<PathBuf, Vec<u8>>>,
}

impl InMemoryStorageBackend {
    pub fn new() -> Self {
        Self {
            files: Mutex::new(HashMap::new()),
        }
    }
}

impl Default for InMemoryStorageBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl StorageBackend for InMemoryStorageBackend {
    async fn read(&self, path: &Path) -> Result<Vec<u8>, StorageError> {
        let files = self.files.lock().await;
        files
            .get(path)
            .cloned()
            .ok_or_else(|| StorageError::NotFound(path.display().to_string()))
    }

    async fn write(&self, path: &Path, data: &[u8]) -> Result<(), StorageError> {
        let mut files = self.files.lock().await;
        files.insert(path.to_path_buf(), data.to_vec());
        Ok(())
    }

    async fn exists(&self, path: &Path) -> Result<bool, StorageError> {
        Ok(self.files.lock().await.contains_key(path))
    }

    async fn delete(&self, path: &Path) -> Result<(), StorageError> {
        self.files.lock().await.remove(path);
        Ok(())
    }

    async fn create_dir_all(&self, _path: &Path) -> Result<(), StorageError> {
        Ok(())
    }
}

pub struct MemoryPager {
    entries: Mutex<HashMap<String, Vec<u8>>>,
}

impl MemoryPager {
    pub fn new() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
        }
    }
}

impl Default for MemoryPager {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Pager for MemoryPager {
    async fn page_out(&self, key: &str, data: &[u8]) -> Result<(), PagerError> {
        self.entries.lock().await.insert(key.into(), data.to_vec());
        Ok(())
    }

    async fn page_in(&self, key: &str) -> Result<Vec<u8>, PagerError> {
        self.entries
            .lock()
            .await
            .get(key)
            .cloned()
            .ok_or_else(|| PagerError::MissingKey(key.into()))
    }

    async fn evict(&self, key: &str) -> Result<(), PagerError> {
        self.entries.lock().await.remove(key);
        Ok(())
    }
}

pub struct StaticResourceProvider;

#[async_trait]
impl PlatformResourceProvider for StaticResourceProvider {
    async fn cpu_usage_percent(&self) -> Result<f32, ResourceError> {
        Ok(10.0)
    }

    async fn memory_used_bytes(&self) -> Result<u64, ResourceError> {
        Ok(1024)
    }

    async fn memory_total_bytes(&self) -> Result<u64, ResourceError> {
        Ok(2048)
    }

    async fn io_activity_score(&self) -> Result<f32, ResourceError> {
        Ok(5.0)
    }

    async fn temperature_celsius(&self) -> Result<Option<f32>, ResourceError> {
        Ok(Some(50.0))
    }

    async fn battery_level_percent(&self) -> Result<Option<u8>, ResourceError> {
        Ok(Some(80))
    }

    async fn user_active(&self) -> Result<bool, ResourceError> {
        Ok(false)
    }
}

pub struct MockSecurityProvider;

impl SecurityProvider for MockSecurityProvider {
    fn sign(&self, data: &[u8]) -> Result<Vec<u8>, CryptoError> {
        Ok(data.iter().rev().cloned().collect())
    }

    fn verify(&self, data: &[u8], signature: &[u8]) -> Result<(), CryptoError> {
        if data.iter().rev().cloned().collect::<Vec<_>>() == signature {
            Ok(())
        } else {
            Err(CryptoError::InvalidSignature)
        }
    }

    fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> {
        Ok(plaintext.to_vec())
    }

    fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>, CryptoError> {
        Ok(ciphertext.to_vec())
    }
}

pub struct MockIntegrityChecker;

impl IntegrityChecker for MockIntegrityChecker {
    fn hash(&self, data: &[u8]) -> Result<Vec<u8>, CryptoError> {
        Ok(data.to_vec())
    }

    fn verify_hash(&self, data: &[u8], expected: &[u8]) -> Result<(), CryptoError> {
        if data == expected {
            Ok(())
        } else {
            Err(CryptoError::HashMismatch)
        }
    }
}

pub struct MockNetworkBridge;

#[async_trait]
impl NetworkBridge for MockNetworkBridge {
    async fn fetch_tasks(&self, _max: usize) -> Result<Vec<TaskEnvelope>, NetworkError> {
        Ok(Vec::new())
    }

    async fn submit_result(&self, _result: TaskResultEnvelope) -> Result<(), NetworkError> {
        Ok(())
    }

    async fn send_progress(&self, _progress: TaskProgressEnvelope) -> Result<(), NetworkError> {
        Ok(())
    }

    async fn heartbeat(&self) -> Result<(), NetworkError> {
        Ok(())
    }
}
