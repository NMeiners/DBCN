use tokio::sync::Mutex;

use crate::core::models::task::{Task, TaskEnvelope, TaskId, TaskState};

pub mod executor;
pub mod lifecycle;
pub mod metadata;
pub mod queue;
pub mod serialization;

pub use queue::ReadyTask;

use lifecycle::{LifecycleError, TaskLifecycle};
use metadata::{TaskAdmission, TaskAdmissionError};
use queue::TaskQueue;

/// Coordinates task admission, lifecycle, and queueing.
pub struct TaskManager {
    queue: Mutex<TaskQueue>,
    lifecycle: Mutex<TaskLifecycle>,
    admission: TaskAdmission,
}

impl TaskManager {
    pub fn new(admission: TaskAdmission) -> Self {
        Self {
            queue: Mutex::new(TaskQueue::new()),
            lifecycle: Mutex::new(TaskLifecycle::new()),
            admission,
        }
    }

    pub async fn admit(&self, envelope: TaskEnvelope) -> Result<TaskId, TaskAdmissionError> {
        let record = self.admission.admit(envelope)?;
        let task_id = record.metadata.task_id.clone();
        {
            let mut lifecycle = self.lifecycle.lock().await;
            lifecycle.insert(record.clone());
            lifecycle.transition(&task_id, TaskState::Ready).ok();
        }
        self.queue.lock().await.enqueue(record);
        Ok(task_id)
    }

    pub async fn dequeue_ready(&self, max: usize) -> Vec<ReadyTask> {
        self.queue.lock().await.dequeue_ready(max)
    }

    pub async fn transition(
        &self,
        task_id: &str,
        new_state: TaskState,
    ) -> Result<(), LifecycleError> {
        self.lifecycle.lock().await.transition(task_id, new_state)
    }

    pub async fn enter_critical(&self, task_id: &str) -> Result<(), LifecycleError> {
        self.lifecycle.lock().await.enter_critical_section(task_id)
    }

    pub async fn exit_critical(&self, task_id: &str) -> Result<(), LifecycleError> {
        self.lifecycle.lock().await.exit_critical_section(task_id)
    }

    pub async fn remove(&self, task_id: &str) {
        self.lifecycle.lock().await.remove(task_id);
    }

    pub async fn requeue_ready(&self, tasks: Vec<ReadyTask>) {
        if tasks.is_empty() {
            return;
        }
        let mut queue = self.queue.lock().await;
        for task in tasks {
            queue.requeue_ready(task);
        }
    }

    pub async fn add_work_units(&self, task_id: &str, delta: u64) -> Result<u64, LifecycleError> {
        self.lifecycle.lock().await.add_work(task_id, delta)
    }

    pub async fn get(&self, task_id: &str) -> Option<Task> {
        self.lifecycle.lock().await.get(task_id).cloned()
    }

    pub async fn counts(&self) -> (usize, usize) {
        let lifecycle = self.lifecycle.lock().await;
        let pending = lifecycle
            .tasks()
            .filter(|task| matches!(task.state, TaskState::Pending | TaskState::Ready))
            .count();
        let running = lifecycle
            .tasks()
            .filter(|task| matches!(task.state, TaskState::Running))
            .count();
        (pending, running)
    }
}
