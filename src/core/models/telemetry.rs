use serde::{Deserialize, Serialize};

use super::{controller::DaemonState, resource::ResourceSnapshot};

/// Telemetry snapshot aggregated by the controller loop.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ControllerTelemetry {
    pub timestamp_utc: i64,
    pub daemon_state: DaemonState,
    pub resource_snapshot: ResourceSnapshot,
    pub tasks_pending: usize,
    pub tasks_running: usize,
    pub tasks_succeeded: u64,
    pub tasks_failed: u64,
    pub active_containers: usize,
    pub recent_container_failures: u64,
}
