use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;

use crate::core::interface::{Pager, PagerError, SecurityProvider, StorageBackend, StorageError};

/// Filesystem pager that stores checkpoint blobs under the configured hierarchy.
pub struct FilePager {
    storage: Arc<dyn StorageBackend>,
    base: PathBuf,
    encrypt: bool,
    security: Option<Arc<dyn SecurityProvider>>,
}

impl FilePager {
    pub fn new(
        storage: Arc<dyn StorageBackend>,
        base: PathBuf,
        encrypt: bool,
        security: Option<Arc<dyn SecurityProvider>>,
    ) -> Self {
        Self {
            storage,
            base,
            encrypt,
            security,
        }
    }

    fn key_path(&self, key: &str) -> PathBuf {
        let sanitized = key.replace("..", "_");
        self.base.join(format!("{}.chk", sanitized))
    }
}

#[async_trait]
impl Pager for FilePager {
    async fn page_out(&self, key: &str, data: &[u8]) -> Result<(), PagerError> {
        let path = self.key_path(key);
        let payload = if self.encrypt {
            if let Some(sec) = &self.security {
                sec.encrypt(data).map_err(|err| {
                    PagerError::Storage(StorageError::Unavailable(err.to_string()))
                })?
            } else {
                data.to_vec()
            }
        } else {
            data.to_vec()
        };
        self.storage
            .write(&path, &payload)
            .await
            .map_err(PagerError::from)
    }

    async fn page_in(&self, key: &str) -> Result<Vec<u8>, PagerError> {
        let path = self.key_path(key);
        let bytes = self.storage.read(&path).await.map_err(PagerError::from)?;
        if self.encrypt {
            if let Some(sec) = &self.security {
                sec.decrypt(&bytes)
                    .map_err(|err| PagerError::Storage(StorageError::Unavailable(err.to_string())))
            } else {
                Err(PagerError::Storage(StorageError::Unavailable(
                    "encryption enabled but security provider missing".into(),
                )))
            }
        } else {
            Ok(bytes)
        }
    }

    async fn evict(&self, key: &str) -> Result<(), PagerError> {
        let path = self.key_path(key);
        self.storage.delete(&path).await.map_err(PagerError::from)
    }
}
