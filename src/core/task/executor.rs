use std::collections::HashMap;
use std::sync::Arc;

use crate::app::config::ContainerConfig;
use crate::core::container::{ContainerError, ContainerManager};
use crate::core::models::task::{ContainerSpec, Task, TaskResult, VolumeMount};

#[derive(Debug, thiserror::Error)]
pub enum TaskExecutionError {
    #[error("container error: {0}")]
    Container(#[from] ContainerError),
    #[error("task aborted")]
    Aborted,
}

/// Responsible for creating containers and collecting outputs.
pub struct TaskExecutor {
    container_manager: Arc<dyn ContainerManager>,
    container_config: ContainerConfig,
}

impl TaskExecutor {
    pub fn new(
        container_manager: Arc<dyn ContainerManager>,
        container_config: ContainerConfig,
    ) -> Self {
        Self {
            container_manager,
            container_config,
        }
    }

    pub async fn execute_task(&self, task: &Task) -> Result<TaskResult, TaskExecutionError> {
        let spec = self.build_spec(task);
        let handle = self.container_manager.create(&spec).await?;
        self.container_manager.start(&handle).await?;
        let status = self.container_manager.wait(&handle).await?;
        self.container_manager.stop(&handle).await.ok();
        self.container_manager.destroy(handle).await.ok();
        Ok(TaskResult {
            result_payload: None,
            exit_code: status.exit_code,
            error_message: status.message,
            stdout: None,
            stderr: None,
            final_hash: Vec::new(),
        })
    }

    fn build_spec(&self, task: &Task) -> ContainerSpec {
        ContainerSpec {
            task_id: task.metadata.task_id.clone(),
            image_ref: task.metadata.required_template.clone(),
            cpu_limit_cores: task
                .resource_request
                .cpu_cores
                .min(self.container_config.default_cpu_limit_cores),
            memory_limit_bytes: task
                .resource_request
                .memory_bytes
                .min(self.container_config.default_memory_limit_mb * 1024 * 1024),
            io_limit_bytes_per_sec: task.resource_request.io_bytes_per_sec,
            env: HashMap::new(),
            working_dir: format!("tasks/runtime/{}", task.metadata.task_id),
            mounts: vec![VolumeMount {
                host_path: format!("tasks/payloads/{}", task.metadata.task_id),
                container_path: "/payload".into(),
                read_only: true,
            }],
            enable_networking: self.container_config.enable_networking_by_default,
            enable_gpu: task.resource_request.wants_gpu
                || self.container_config.enable_gpu_by_default,
            sandbox_enforce: self.container_config.sandbox_enforce,
        }
    }
}
