use std::sync::Arc;

use async_trait::async_trait;

use crate::core::models::task::{ContainerExitStatus, ContainerSpec};

/// Hooks invoked around container lifecycle events.
#[async_trait]
pub trait ContainerHooks: Send + Sync {
    async fn before_start(&self, spec: &ContainerSpec);
    async fn after_exit(&self, spec: &ContainerSpec, status: &ContainerExitStatus);
}

pub struct NoopHooks;

#[async_trait]
impl ContainerHooks for NoopHooks {
    async fn before_start(&self, _spec: &ContainerSpec) {}

    async fn after_exit(&self, _spec: &ContainerSpec, _status: &ContainerExitStatus) {}
}

pub type SharedHooks = Arc<dyn ContainerHooks>;
