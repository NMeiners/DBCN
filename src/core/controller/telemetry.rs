use std::sync::Arc;
use std::time::Duration;

use tokio::time::interval;

use crate::app::config::TelemetryConfig;
use crate::core::controller::shutdown::ShutdownToken;
use crate::core::controller::state::ControllerStateStore;
use crate::core::models::telemetry::ControllerTelemetry;
use crate::core::resource::ResourceManager;
use crate::core::task::TaskManager;

/// Periodically aggregates controller telemetry and logs it.
pub struct TelemetryLoop {
    config: TelemetryConfig,
    resource_manager: Arc<ResourceManager>,
    task_manager: Arc<TaskManager>,
    controller_state: ControllerStateStore,
}

impl TelemetryLoop {
    pub fn new(
        config: TelemetryConfig,
        resource_manager: Arc<ResourceManager>,
        task_manager: Arc<TaskManager>,
        controller_state: ControllerStateStore,
    ) -> Self {
        Self {
            config,
            resource_manager,
            task_manager,
            controller_state,
        }
    }

    pub async fn run(self, shutdown: ShutdownToken) {
        if !self.config.enabled {
            return;
        }
        let mut ticker = interval(Duration::from_secs(self.config.interval_sec));
        loop {
            tokio::select! {
                _ = ticker.tick() => {
                    if let Err(err) = self.emit_snapshot().await {
                        log::warn!("telemetry snapshot failed: {err}");
                    }
                }
                _ = shutdown.notified() => {
                    break;
                }
            }
        }
    }

    async fn emit_snapshot(&self) -> anyhow::Result<ControllerTelemetry> {
        let snapshot = self.resource_manager.latest_snapshot().await;
        let (pending, running) = self.task_manager.counts().await;
        self.controller_state.update_counts(pending, running).await;
        self.controller_state.set_active_containers(running).await;
        let state_snapshot = self.controller_state.snapshot().await;
        let telemetry = ControllerTelemetry {
            timestamp_utc: snapshot.timestamp_utc,
            daemon_state: state_snapshot.daemon_state,
            resource_snapshot: snapshot,
            tasks_pending: state_snapshot.tasks_pending,
            tasks_running: state_snapshot.tasks_running,
            tasks_succeeded: state_snapshot.tasks_succeeded,
            tasks_failed: state_snapshot.tasks_failed,
            active_containers: state_snapshot.active_containers,
            recent_container_failures: state_snapshot.recent_container_failures,
        };
        if self.config.log_resource_snapshots {
            log::info!(
                "telemetry: state={:?} pending={} running={} cpu={:.1}",
                telemetry.daemon_state,
                telemetry.tasks_pending,
                telemetry.tasks_running,
                telemetry.resource_snapshot.cpu_usage_percent
            );
        }
        Ok(telemetry)
    }
}
