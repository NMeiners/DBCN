use std::sync::Arc;

use crate::app::config::{CheckpointConfig, SecurityConfig, StorageConfig};
use crate::core::interface::{Pager, PlatformResourceProvider, SecurityProvider, StorageBackend};

pub mod logging;
pub mod paging;
pub mod platform;
pub mod storage;

use paging::FilePager;
use platform::SystemResourceProvider;
use storage::FileStorageBackend;

/// Builds the default filesystem storage backend.
pub fn build_storage_backend(
    storage_config: &StorageConfig,
    integrity: Option<Arc<dyn crate::core::interface::IntegrityChecker>>,
) -> Arc<dyn StorageBackend> {
    Arc::new(FileStorageBackend::new(
        storage_config.root_path.clone(),
        integrity,
    ))
}

/// Builds the pager implementation using checkpoint policies.
pub fn build_pager(
    storage: Arc<dyn StorageBackend>,
    storage_config: &StorageConfig,
    checkpoint_config: &CheckpointConfig,
    security: Option<Arc<dyn SecurityProvider>>,
    security_config: &SecurityConfig,
) -> Arc<dyn Pager> {
    Arc::new(FilePager::new(
        storage,
        storage_config.checkpoint_path.clone(),
        checkpoint_config.enabled && security_config.encrypt_checkpoints,
        security,
    ))
}

/// Builds the platform resource provider for the current OS.
pub fn build_platform_resource_provider() -> Arc<dyn PlatformResourceProvider> {
    Arc::new(SystemResourceProvider::new())
}
