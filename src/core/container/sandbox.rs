use crate::core::models::task::ContainerSpec;

/// Errors thrown when sandbox policies cannot be enforced.
#[derive(Debug, thiserror::Error)]
pub enum SandboxError {
    #[error("sandbox violation: {0}")]
    Violation(String),
}

/// Sandbox policy enforcement facade.
pub struct SandboxEnforcer;

impl SandboxEnforcer {
    pub fn new() -> Self {
        Self
    }

    pub async fn enforce(&self, spec: &ContainerSpec) -> Result<(), SandboxError> {
        if !spec.sandbox_enforce {
            log::warn!(
                "container {} requested without sandbox enforcement",
                spec.task_id
            );
            return Ok(());
        }
        if !spec.enable_networking {
            log::debug!("container {} running without network access", spec.task_id);
        }
        Ok(())
    }
}

impl Default for SandboxEnforcer {
    fn default() -> Self {
        Self::new()
    }
}
