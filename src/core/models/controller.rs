use serde::{Deserialize, Serialize};

use super::resource::ResourceSnapshot;

/// High-level daemon lifecycle markers.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum DaemonState {
    Starting,
    Running,
    Degraded,
    Paused,
    Draining,
    Stopped,
}

/// Aggregated counters and recent status of the controller.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ControllerState {
    pub daemon_state: DaemonState,
    pub tasks_pending: usize,
    pub tasks_running: usize,
    pub tasks_succeeded: u64,
    pub tasks_failed: u64,
    pub tasks_aborted: u64,
    pub active_containers: usize,
    pub recent_container_failures: u64,
    pub last_error: Option<String>,
    pub last_update_timestamp_utc: i64,
    pub last_resource_snapshot: Option<ResourceSnapshot>,
}

impl ControllerState {
    /// Initializes controller state in Starting mode.
    pub fn new(timestamp_utc: i64) -> Self {
        Self {
            daemon_state: DaemonState::Starting,
            tasks_pending: 0,
            tasks_running: 0,
            tasks_succeeded: 0,
            tasks_failed: 0,
            tasks_aborted: 0,
            active_containers: 0,
            recent_container_failures: 0,
            last_error: None,
            last_update_timestamp_utc: timestamp_utc,
            last_resource_snapshot: None,
        }
    }
}
