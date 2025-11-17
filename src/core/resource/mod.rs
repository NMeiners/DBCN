use std::sync::Arc;

use chrono::Utc;
use tokio::sync::RwLock;

use crate::app::config::ResourceConfig;
use crate::core::interface::{PlatformResourceProvider, ResourceError};
use crate::core::models::{ResourceBudget, ResourceSnapshot};

pub mod cpu_tracker;
pub mod io_monitor;
pub mod memory_manager;
pub mod power_estimator;

/// Aggregates resource sampling calls and derives daemon budgets.
pub struct ResourceManager {
    provider: Arc<dyn PlatformResourceProvider>,
    snapshot: RwLock<ResourceSnapshot>,
}

impl ResourceManager {
    pub fn new(provider: Arc<dyn PlatformResourceProvider>) -> Self {
        Self {
            provider,
            snapshot: RwLock::new(ResourceSnapshot::default()),
        }
    }

    pub async fn sample(&self) -> Result<ResourceSnapshot, ResourceError> {
        let cpu = cpu_tracker::sample_cpu(self.provider.clone()).await?;
        let (mem_used, mem_total) = memory_manager::sample_memory(self.provider.clone()).await?;
        let io = io_monitor::sample_io(self.provider.clone()).await?;
        let temperature = power_estimator::sample_temperature(self.provider.clone()).await?;
        let battery = power_estimator::sample_battery(self.provider.clone()).await?;
        let user_active = self.provider.user_active().await?;
        let snapshot = ResourceSnapshot {
            cpu_usage_percent: cpu,
            memory_used_bytes: mem_used,
            memory_total_bytes: mem_total,
            io_activity_score: io,
            temperature_celsius: temperature,
            battery_level_percent: battery,
            user_active,
            timestamp_utc: Utc::now().timestamp(),
        };
        {
            let mut guard = self.snapshot.write().await;
            *guard = snapshot.clone();
        }
        Ok(snapshot)
    }

    pub async fn latest_snapshot(&self) -> ResourceSnapshot {
        self.snapshot.read().await.clone()
    }

    pub fn derive_budget(
        &self,
        snapshot: &ResourceSnapshot,
        config: &ResourceConfig,
    ) -> ResourceBudget {
        let mut throttled = snapshot.cpu_usage_percent > config.cpu_cap_percent
            || snapshot.io_activity_score > config.burst_threshold_percent
            || snapshot
                .temperature_celsius
                .map(|t| t >= config.thermal_limit_celsius)
                .unwrap_or(false);
        if config.pause_on_user_activity && snapshot.user_active {
            throttled = true;
        }
        let mut cpu_budget = (config.cpu_cap_percent - snapshot.cpu_usage_percent)
            .clamp(0.0, config.cpu_cap_percent);
        if throttled {
            cpu_budget *= 0.5;
        }
        let mem_cap_bytes = config.memory_cap_mb * 1024 * 1024;
        let io_cap_bytes = config.io_cap_mb_per_sec * 1024 * 1024;
        let io_available = if throttled {
            io_cap_bytes / 2
        } else {
            io_cap_bytes
        };
        ResourceBudget {
            max_cpu_for_daemon: cpu_budget,
            max_memory_for_daemon: mem_cap_bytes.min(snapshot.free_memory_bytes()),
            max_io_for_daemon: io_available,
            throttled,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::StaticResourceProvider;

    #[tokio::test]
    async fn sample_updates_snapshot() {
        let manager = ResourceManager::new(Arc::new(StaticResourceProvider));
        let snapshot = manager.sample().await.unwrap();
        assert!(snapshot.cpu_usage_percent >= 0.0);
        let latest = manager.latest_snapshot().await;
        assert_eq!(snapshot.timestamp_utc, latest.timestamp_utc);
    }

    #[test]
    fn derive_budget_honors_limits() {
        let manager = ResourceManager::new(Arc::new(StaticResourceProvider));
        let snapshot = ResourceSnapshot {
            cpu_usage_percent: 10.0,
            memory_used_bytes: 512,
            memory_total_bytes: 2048,
            io_activity_score: 5.0,
            temperature_celsius: Some(50.0),
            battery_level_percent: None,
            user_active: false,
            timestamp_utc: 0,
        };
        let config = ResourceConfig::default();
        let budget = manager.derive_budget(&snapshot, &config);
        assert!(budget.max_cpu_for_daemon <= config.cpu_cap_percent);
        assert!(budget.max_memory_for_daemon <= config.memory_cap_mb * 1024 * 1024);
    }
}
