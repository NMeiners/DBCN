use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use tokio::sync::Mutex;
use tokio::time::sleep;

use crate::app::config::ContainerConfig;
use crate::core::interface::{CryptoError, IntegrityChecker, StorageBackend, StorageError};
use crate::core::models::task::{ContainerExitStatus, ContainerSpec};

use super::image;
use super::isolation::{ContainerIsolation, IsolationError, NoopIsolation};
use super::sandbox::{SandboxEnforcer, SandboxError};

/// Errors emitted when operating containers.
#[derive(Debug, thiserror::Error)]
pub enum ContainerError {
    #[error("storage error: {0}")]
    Storage(#[from] StorageError),
    #[error("isolation error: {0}")]
    Isolation(#[from] IsolationError),
    #[error("sandbox error: {0}")]
    Sandbox(#[from] SandboxError),
    #[error("crypto error: {0}")]
    Crypto(#[from] CryptoError),
    #[error("invalid container state: {0}")]
    InvalidState(String),
}

#[derive(Clone, Debug)]
pub struct ContainerHandle {
    pub id: String,
    pub spec: ContainerSpec,
}

#[derive(Default)]
pub struct ContainerRuntime {
    state: Mutex<HashMap<String, ContainerState>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ContainerState {
    Created,
    Running,
    Stopped,
    Destroyed,
}

/// Trait exposed to the rest of core for container orchestration.
#[async_trait]
pub trait ContainerManager: Send + Sync {
    async fn create(&self, spec: &ContainerSpec) -> Result<ContainerHandle, ContainerError>;
    async fn start(&self, handle: &ContainerHandle) -> Result<(), ContainerError>;
    async fn wait(&self, handle: &ContainerHandle) -> Result<ContainerExitStatus, ContainerError>;
    async fn stop(&self, handle: &ContainerHandle) -> Result<(), ContainerError>;
    async fn destroy(&self, handle: ContainerHandle) -> Result<(), ContainerError>;
}

/// Minimal container manager backed by host processes (simulated).
pub struct SimpleContainerManager {
    _config: ContainerConfig,
    storage: Arc<dyn StorageBackend>,
    integrity: Arc<dyn IntegrityChecker>,
    isolation: Arc<dyn ContainerIsolation>,
    sandbox: SandboxEnforcer,
    runtime: ContainerRuntime,
}

impl SimpleContainerManager {
    pub fn new(
        config: ContainerConfig,
        storage: Arc<dyn StorageBackend>,
        integrity: Arc<dyn IntegrityChecker>,
    ) -> Self {
        Self {
            _config: config,
            storage,
            integrity,
            isolation: Arc::new(NoopIsolation),
            sandbox: SandboxEnforcer::new(),
            runtime: ContainerRuntime::default(),
        }
    }

    async fn set_state(
        &self,
        handle: &ContainerHandle,
        state: ContainerState,
    ) -> Result<(), ContainerError> {
        let mut guard = self.runtime.state.lock().await;
        guard.insert(handle.id.clone(), state);
        Ok(())
    }
}

#[async_trait]
impl ContainerManager for SimpleContainerManager {
    async fn create(&self, spec: &ContainerSpec) -> Result<ContainerHandle, ContainerError> {
        image::verify_template(&self.storage, &self.integrity, &spec.image_ref).await?;
        let handle = ContainerHandle {
            id: format!("ctn_{}", spec.task_id),
            spec: spec.clone(),
        };
        self.set_state(&handle, ContainerState::Created).await?;
        Ok(handle)
    }

    async fn start(&self, handle: &ContainerHandle) -> Result<(), ContainerError> {
        self.sandbox.enforce(&handle.spec).await?;
        self.isolation.apply(handle, &handle.spec).await?;
        self.set_state(handle, ContainerState::Running).await
    }

    async fn wait(&self, handle: &ContainerHandle) -> Result<ContainerExitStatus, ContainerError> {
        sleep(Duration::from_millis(10)).await;
        self.set_state(handle, ContainerState::Stopped).await?;
        Ok(ContainerExitStatus {
            exit_code: Some(0),
            signaled: false,
            message: None,
        })
    }

    async fn stop(&self, handle: &ContainerHandle) -> Result<(), ContainerError> {
        self.set_state(handle, ContainerState::Stopped).await
    }

    async fn destroy(&self, handle: ContainerHandle) -> Result<(), ContainerError> {
        self.isolation.remove(&handle).await?;
        self.set_state(&handle, ContainerState::Destroyed).await?;
        Ok(())
    }
}
