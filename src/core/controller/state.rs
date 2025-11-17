use std::sync::Arc;

use tokio::sync::RwLock;

use crate::core::models::{ControllerState, DaemonState, ResourceSnapshot};

/// Thread-safe wrapper over ControllerState allowing loops to share metrics.
pub struct ControllerStateStore {
    inner: Arc<RwLock<ControllerState>>,
}

impl ControllerStateStore {
    pub fn new() -> Self {
        let initial = ControllerState::new(chrono::Utc::now().timestamp());
        Self {
            inner: Arc::new(RwLock::new(initial)),
        }
    }

    pub async fn set_daemon_state(&self, state: DaemonState) {
        let mut guard = self.inner.write().await;
        guard.daemon_state = state;
        guard.last_update_timestamp_utc = chrono::Utc::now().timestamp();
    }

    pub async fn daemon_state(&self) -> DaemonState {
        self.inner.read().await.daemon_state
    }

    pub async fn set_resource_snapshot(&self, snapshot: ResourceSnapshot) {
        let mut guard = self.inner.write().await;
        guard.last_resource_snapshot = Some(snapshot);
    }

    pub async fn update_counts(&self, pending: usize, running: usize) {
        let mut guard = self.inner.write().await;
        guard.tasks_pending = pending;
        guard.tasks_running = running;
        guard.active_containers = running;
        guard.last_update_timestamp_utc = chrono::Utc::now().timestamp();
    }

    pub async fn set_active_containers(&self, count: usize) {
        let mut guard = self.inner.write().await;
        guard.active_containers = count;
    }

    pub async fn record_task_success(&self) {
        let mut guard = self.inner.write().await;
        guard.tasks_succeeded = guard.tasks_succeeded.saturating_add(1);
    }

    pub async fn record_task_failure(&self) {
        let mut guard = self.inner.write().await;
        guard.tasks_failed = guard.tasks_failed.saturating_add(1);
    }

    pub async fn record_task_abort(&self) {
        let mut guard = self.inner.write().await;
        guard.tasks_aborted = guard.tasks_aborted.saturating_add(1);
    }

    pub async fn record_container_failure(&self) {
        let mut guard = self.inner.write().await;
        guard.recent_container_failures = guard.recent_container_failures.saturating_add(1);
    }

    pub async fn record_error(&self, message: String) {
        let mut guard = self.inner.write().await;
        guard.last_error = Some(message);
        guard.last_update_timestamp_utc = chrono::Utc::now().timestamp();
    }

    pub async fn snapshot(&self) -> ControllerState {
        self.inner.read().await.clone()
    }
}

impl Default for ControllerStateStore {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for ControllerStateStore {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}
