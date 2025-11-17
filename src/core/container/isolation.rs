use async_trait::async_trait;

use crate::core::models::task::ContainerSpec;

use super::container::ContainerHandle;

#[derive(Debug, thiserror::Error)]
pub enum IsolationError {
    #[error("apply failed: {0}")]
    Apply(String),
    #[error("remove failed: {0}")]
    Remove(String),
}

#[async_trait]
pub trait ContainerIsolation: Send + Sync {
    async fn apply(
        &self,
        handle: &ContainerHandle,
        spec: &ContainerSpec,
    ) -> Result<(), IsolationError>;
    async fn remove(&self, handle: &ContainerHandle) -> Result<(), IsolationError>;
}

#[derive(Default)]
pub struct NoopIsolation;

#[async_trait]
impl ContainerIsolation for NoopIsolation {
    async fn apply(
        &self,
        _handle: &ContainerHandle,
        _spec: &ContainerSpec,
    ) -> Result<(), IsolationError> {
        Ok(())
    }

    async fn remove(&self, _handle: &ContainerHandle) -> Result<(), IsolationError> {
        Ok(())
    }
}
