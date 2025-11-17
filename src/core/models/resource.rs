use serde::{Deserialize, Serialize};

/// Snapshot of host resource utilization captured at a point in time.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ResourceSnapshot {
    pub cpu_usage_percent: f32,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub io_activity_score: f32,
    pub temperature_celsius: Option<f32>,
    pub battery_level_percent: Option<u8>,
    pub user_active: bool,
    pub timestamp_utc: i64,
}

impl ResourceSnapshot {
    /// Returns how much free memory is still available for scheduling decisions.
    pub fn free_memory_bytes(&self) -> u64 {
        self.memory_total_bytes
            .saturating_sub(self.memory_used_bytes)
    }
}

/// Derived budget for daemon resource consumption given a snapshot and policy.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ResourceBudget {
    pub max_cpu_for_daemon: f32,
    pub max_memory_for_daemon: u64,
    pub max_io_for_daemon: u64,
    pub throttled: bool,
}
