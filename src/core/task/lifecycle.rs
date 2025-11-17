use std::collections::HashMap;

use crate::core::models::task::{Task, TaskId, TaskState};

#[derive(Debug, thiserror::Error)]
pub enum LifecycleError {
    #[error("task {0} not found")]
    NotFound(TaskId),
    #[error("invalid transition from {from:?} to {to:?}")]
    InvalidTransition { from: TaskState, to: TaskState },
    #[error("task {0} is inside a critical section")]
    InCriticalSection(TaskId),
}

pub struct TaskLifecycle {
    tasks: HashMap<TaskId, Task>,
}

impl TaskLifecycle {
    pub fn new() -> Self {
        Self {
            tasks: HashMap::new(),
        }
    }

    pub fn insert(&mut self, task: Task) {
        self.tasks.insert(task.metadata.task_id.clone(), task);
    }

    pub fn get(&self, task_id: &str) -> Option<&Task> {
        self.tasks.get(task_id)
    }

    pub fn tasks(&self) -> impl Iterator<Item = &Task> {
        self.tasks.values()
    }

    pub fn transition(
        &mut self,
        task_id: &str,
        new_state: TaskState,
    ) -> Result<(), LifecycleError> {
        let record = self
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| LifecycleError::NotFound(task_id.to_string()))?;
        if !Self::is_valid_transition(record.state, new_state) {
            return Err(LifecycleError::InvalidTransition {
                from: record.state,
                to: new_state,
            });
        }
        record.state = new_state;
        Ok(())
    }

    pub fn enter_critical_section(&mut self, task_id: &str) -> Result<(), LifecycleError> {
        let record = self
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| LifecycleError::NotFound(task_id.to_string()))?;
        record.in_critical_section = true;
        Ok(())
    }

    pub fn exit_critical_section(&mut self, task_id: &str) -> Result<(), LifecycleError> {
        let record = self
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| LifecycleError::NotFound(task_id.to_string()))?;
        record.in_critical_section = false;
        Ok(())
    }

    pub fn add_work(&mut self, task_id: &str, delta: u64) -> Result<u64, LifecycleError> {
        let record = self
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| LifecycleError::NotFound(task_id.to_string()))?;
        record.add_work_units(delta);
        Ok(record.work_units_completed)
    }

    pub fn remove(&mut self, task_id: &str) {
        self.tasks.remove(task_id);
    }

    fn is_valid_transition(current: TaskState, new_state: TaskState) -> bool {
        use TaskState::*;
        matches!(
            (current, new_state),
            (Pending, Ready)
                | (Ready, Running)
                | (Running, Checkpointed)
                | (Running, Succeeded)
                | (Running, Failed)
                | (Checkpointed, Ready)
                | (_, Aborted)
        )
    }
}

impl Default for TaskLifecycle {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::models::task::{ResourceRequest, TaskMetadata, TaskPriority};

    fn sample_task(id: &str) -> Task {
        Task::new(
            TaskMetadata {
                task_id: id.to_string(),
                kind: "unit".into(),
                priority: TaskPriority::Normal,
                required_template: "tmp".into(),
                labels: vec![],
                estimated_work_units: 10,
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
    async fn transitions_follow_allowed_paths() {
        let mut lifecycle = TaskLifecycle::new();
        lifecycle.insert(sample_task("a"));
        assert!(lifecycle.transition("a", TaskState::Ready).is_ok());
        assert!(lifecycle.transition("a", TaskState::Running).is_ok());
        assert!(lifecycle.transition("a", TaskState::Succeeded).is_ok());
    }

    #[tokio::test]
    async fn invalid_transition_rejected() {
        let mut lifecycle = TaskLifecycle::new();
        lifecycle.insert(sample_task("b"));
        let err = lifecycle
            .transition("b", TaskState::Succeeded)
            .expect_err("should fail");
        matches!(err, LifecycleError::InvalidTransition { .. });
    }
}
