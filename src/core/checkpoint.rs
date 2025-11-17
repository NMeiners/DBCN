use std::sync::Arc;

use crate::core::interface::{IntegrityChecker, Pager, PagerError};
use crate::core::models::task::{Task, TaskId};

#[derive(Debug, thiserror::Error)]
pub enum CheckpointError {
    #[error("pager error: {0}")]
    Pager(#[from] PagerError),
    #[error("integrity error: {0}")]
    Integrity(String),
}

/// Responsible for serializing and restoring checkpoint blobs for tasks.
pub struct CheckpointManager {
    pager: Arc<dyn Pager>,
    integrity: Arc<dyn IntegrityChecker>,
}

impl CheckpointManager {
    pub fn new(pager: Arc<dyn Pager>, integrity: Arc<dyn IntegrityChecker>) -> Self {
        Self { pager, integrity }
    }

    pub async fn save(
        &self,
        task: &Task,
        data: &[u8],
        sequence: u64,
    ) -> Result<String, CheckpointError> {
        let _digest = self
            .integrity
            .hash(data)
            .map_err(|err| CheckpointError::Integrity(err.to_string()))?;
        let key = format!("task_{}_chk_{}", task.metadata.task_id, sequence);
        self.pager.page_out(&key, data).await?;
        Ok(key)
    }

    pub async fn restore(&self, _task_id: &TaskId, key: &str) -> Result<Vec<u8>, CheckpointError> {
        let blob = self.pager.page_in(key).await?;
        Ok(blob)
    }

    pub async fn evict(&self, key: &str) -> Result<(), CheckpointError> {
        self.pager.evict(key).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::models::task::{ResourceRequest, Task, TaskMetadata, TaskPriority};
    use crate::test_support::{MemoryPager, MockIntegrityChecker};

    fn task(id: &str) -> Task {
        Task::new(
            TaskMetadata {
                task_id: id.to_string(),
                kind: "unit".into(),
                priority: TaskPriority::Normal,
                required_template: "tmp".into(),
                labels: vec![],
                estimated_work_units: 1,
                max_run_time_sec: None,
            },
            ResourceRequest {
                cpu_cores: 1.0,
                memory_bytes: 1024,
                io_bytes_per_sec: None,
                wants_gpu: false,
            },
        )
    }

    #[tokio::test]
    async fn save_and_restore_roundtrip() {
        let pager = Arc::new(MemoryPager::new());
        let integrity = Arc::new(MockIntegrityChecker);
        let manager = CheckpointManager::new(pager, integrity);
        let task = task("chk");
        let key = manager.save(&task, b"payload", 1).await.unwrap();
        let restored = manager.restore(&"chk".into(), &key).await.unwrap();
        assert_eq!(restored, b"payload");
    }
}
