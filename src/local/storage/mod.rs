use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use tokio::fs;
use tokio::task;

use crate::core::interface::{IntegrityChecker, StorageBackend, StorageError};

/// Filesystem-backed storage implementation rooted inside dbcn_root.
pub struct FileStorageBackend {
    root: PathBuf,
    integrity: Option<Arc<dyn IntegrityChecker>>,
}

impl FileStorageBackend {
    pub fn new(root: PathBuf, integrity: Option<Arc<dyn IntegrityChecker>>) -> Self {
        Self { root, integrity }
    }

    fn resolve(&self, path: &Path) -> Result<PathBuf, StorageError> {
        let resolved = if path.is_absolute() {
            PathBuf::from(path)
        } else {
            self.root.join(path)
        };
        if resolved.starts_with(&self.root) {
            Ok(resolved)
        } else {
            Err(StorageError::InvalidPath(path.display().to_string()))
        }
    }
}

#[async_trait]
impl StorageBackend for FileStorageBackend {
    async fn read(&self, path: &Path) -> Result<Vec<u8>, StorageError> {
        let target = self.resolve(path)?;
        fs::read(target)
            .await
            .map_err(|err| StorageError::Io(err.to_string()))
    }

    async fn write(&self, path: &Path, data: &[u8]) -> Result<(), StorageError> {
        let target = self.resolve(path)?;
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|err| StorageError::Io(err.to_string()))?;
        }
        let data_vec = data.to_vec();
        let target_clone = target.clone();
        task::spawn_blocking(move || -> Result<(), StorageError> {
            use std::io::Write;
            let parent = target_clone
                .parent()
                .ok_or_else(|| StorageError::InvalidPath(target_clone.display().to_string()))?;
            std::fs::create_dir_all(parent).map_err(|err| StorageError::Io(err.to_string()))?;
            let mut temp = tempfile::NamedTempFile::new_in(parent)
                .map_err(|err| StorageError::Io(err.to_string()))?;
            temp.write_all(&data_vec)
                .map_err(|err| StorageError::Io(err.to_string()))?;
            temp.flush()
                .map_err(|err| StorageError::Io(err.to_string()))?;
            temp.persist(&target_clone)
                .map_err(|err| StorageError::Io(err.error.to_string()))?;
            Ok(())
        })
        .await
        .map_err(|err| StorageError::Io(err.to_string()))??;

        if let Some(integrity) = &self.integrity {
            let digest = integrity
                .hash(data)
                .map_err(|_| StorageError::IntegrityViolation)?;
            log::debug!(
                "write digest {:?} for {}",
                hex::encode(digest),
                target.display()
            );
        }
        Ok(())
    }

    async fn exists(&self, path: &Path) -> Result<bool, StorageError> {
        let target = self.resolve(path)?;
        Ok(fs::metadata(target).await.is_ok())
    }

    async fn delete(&self, path: &Path) -> Result<(), StorageError> {
        let target = self.resolve(path)?;
        if fs::remove_file(&target).await.is_err() {
            // Removing a non-existent file is safe; treat as success.
            return Ok(());
        }
        Ok(())
    }

    async fn create_dir_all(&self, path: &Path) -> Result<(), StorageError> {
        let target = self.resolve(path)?;
        fs::create_dir_all(target)
            .await
            .map_err(|err| StorageError::Io(err.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::InMemoryStorageBackend;

    #[tokio::test]
    async fn in_memory_storage_round_trip() {
        let backend = InMemoryStorageBackend::new();
        backend.write(Path::new("task"), b"data").await.unwrap();
        let data = backend.read(Path::new("task")).await.unwrap();
        assert_eq!(data, b"data");
    }
}
