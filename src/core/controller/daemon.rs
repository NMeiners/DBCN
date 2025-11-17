use std::sync::Arc;
use std::time::Duration;

use serde_bytes::ByteBuf;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::task::JoinHandle;
use tokio::time::{interval, sleep};

use crate::app::config::{
    ContainerConfig, NetworkConfig, ResourceConfig, TaskQueueConfig, TelemetryConfig,
};
use crate::core::checkpoint::CheckpointManager;
use crate::core::container::ContainerManager;
use crate::core::controller::scheduler::Scheduler;
use crate::core::controller::shutdown::ShutdownToken;
use crate::core::controller::state::ControllerStateStore;
use crate::core::controller::telemetry::TelemetryLoop;
use crate::core::interface::{IntegrityChecker, NetworkBridge};
use crate::core::models::{
    DaemonState, ResourceSnapshot, TaskProgressEnvelope, TaskResultEnvelope, TaskState,
};
use crate::core::resource::ResourceManager;
use crate::core::task::executor::{TaskExecutionError, TaskExecutor};
use crate::core::task::TaskManager;

#[derive(Debug, thiserror::Error)]
pub enum DaemonError {
    #[error("join error: {0}")]
    Join(String),
}

/// Primary orchestrator that wires together managers and runtimes.
pub struct Daemon {
    resource_manager: Arc<ResourceManager>,
    task_manager: Arc<TaskManager>,
    scheduler: Scheduler,
    executor: Arc<TaskExecutor>,
    _container_manager: Arc<dyn ContainerManager>,
    network: Arc<dyn NetworkBridge>,
    integrity: Arc<dyn IntegrityChecker>,
    checkpoint_manager: Arc<CheckpointManager>,
    resource_config: ResourceConfig,
    network_config: NetworkConfig,
    task_queue_config: TaskQueueConfig,
    container_config: ContainerConfig,
    telemetry_config: TelemetryConfig,
    controller_state: ControllerStateStore,
    shutdown: ShutdownToken,
    handles: Vec<JoinHandle<()>>,
    concurrency: Arc<Semaphore>,
}

impl Daemon {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        resource_manager: Arc<ResourceManager>,
        task_manager: Arc<TaskManager>,
        executor: Arc<TaskExecutor>,
        container_manager: Arc<dyn ContainerManager>,
        network: Arc<dyn NetworkBridge>,
        integrity: Arc<dyn IntegrityChecker>,
        checkpoint_manager: Arc<CheckpointManager>,
        resource_config: ResourceConfig,
        network_config: NetworkConfig,
        task_queue_config: TaskQueueConfig,
        container_config: ContainerConfig,
        telemetry_config: TelemetryConfig,
    ) -> Self {
        let concurrency_limit = container_config.max_concurrent_containers;
        Self {
            resource_manager,
            task_manager,
            scheduler: Scheduler::new(),
            executor,
            _container_manager: container_manager,
            network,
            integrity,
            checkpoint_manager,
            resource_config,
            network_config,
            task_queue_config,
            container_config,
            telemetry_config,
            controller_state: ControllerStateStore::new(),
            shutdown: ShutdownToken::new(),
            handles: Vec::new(),
            concurrency: Arc::new(Semaphore::new(concurrency_limit)),
        }
    }

    pub fn controller_state(&self) -> ControllerStateStore {
        self.controller_state.clone()
    }

    pub fn shutdown_token(&self) -> ShutdownToken {
        self.shutdown.clone()
    }

    pub async fn run(&mut self) -> Result<(), DaemonError> {
        self.controller_state
            .set_daemon_state(DaemonState::Running)
            .await;
        self.spawn_loops();
        self.shutdown.notified().await;
        self.controller_state
            .set_daemon_state(DaemonState::Draining)
            .await;
        for handle in self.handles.drain(..) {
            handle
                .await
                .map_err(|err| DaemonError::Join(err.to_string()))?;
        }
        self.controller_state
            .set_daemon_state(DaemonState::Stopped)
            .await;
        Ok(())
    }

    pub fn request_shutdown(&self) {
        self.shutdown.request_shutdown();
    }

    fn spawn_loops(&mut self) {
        let shutdown = self.shutdown.clone();
        self.handles.push(tokio::spawn(self.resource_monitor_loop(
            shutdown.clone(),
            self.resource_config.clone(),
            self.controller_state.clone(),
        )));
        self.handles.push(tokio::spawn(
            self.scheduler_loop(shutdown.clone(), self.controller_state.clone()),
        ));
        self.handles
            .push(tokio::spawn(self.network_loop(shutdown.clone())));
        let telemetry = TelemetryLoop::new(
            self.telemetry_config.clone(),
            self.resource_manager.clone(),
            self.task_manager.clone(),
            self.controller_state.clone(),
        );
        self.handles
            .push(tokio::spawn(telemetry.run(shutdown.clone())));
    }

    fn resource_monitor_loop(
        &self,
        shutdown: ShutdownToken,
        resource_config: ResourceConfig,
        controller_state: ControllerStateStore,
    ) -> impl std::future::Future<Output = ()> {
        let manager = self.resource_manager.clone();
        async move {
            let mut ticker = interval(Duration::from_millis(resource_config.sample_interval_ms));
            let mut last_snapshot: Option<ResourceSnapshot> = None;
            let mut current_state = DaemonState::Running;
            loop {
                tokio::select! {
                    _ = ticker.tick() => {
                        match manager.sample().await {
                            Ok(snapshot) => {
                                controller_state
                                    .set_resource_snapshot(snapshot.clone())
                                    .await;
                                let next_state = Self::evaluate_daemon_state(
                                    &snapshot,
                                    last_snapshot.as_ref(),
                                    current_state,
                                    &resource_config,
                                );
                                if next_state != current_state {
                                    controller_state.set_daemon_state(next_state).await;
                                    current_state = next_state;
                                }
                                last_snapshot = Some(snapshot);
                            }
                            Err(err) => {
                                log::warn!("resource sampling failed: {err}");
                            }
                        }
                    }
                    _ = shutdown.notified() => break,
                }
            }
        }
    }

    fn scheduler_loop(
        &self,
        shutdown: ShutdownToken,
        controller_state: ControllerStateStore,
    ) -> impl std::future::Future<Output = ()> {
        let manager = self.resource_manager.clone();
        let task_manager = self.task_manager.clone();
        let scheduler = self.scheduler;
        let executor = self.executor.clone();
        let network = self.network.clone();
        let integrity = self.integrity.clone();
        let resource_config = self.resource_config.clone();
        let container_limit = self.container_config.max_concurrent_containers;
        let concurrency = self.concurrency.clone();
        let checkpoint = self.checkpoint_manager.clone();
        async move {
            loop {
                if shutdown.is_shutdown() {
                    break;
                }
                let snapshot = manager.latest_snapshot().await;
                let budget = manager.derive_budget(&snapshot, &resource_config);
                let daemon_state = controller_state.daemon_state().await;
                let ready = task_manager.dequeue_ready(container_limit).await;
                if ready.is_empty() {
                    sleep(Duration::from_millis(100)).await;
                    continue;
                }
                let outcome = scheduler.select_tasks(ready, &snapshot, &budget, daemon_state);
                if !outcome.skipped.is_empty() {
                    task_manager.requeue_ready(outcome.skipped).await;
                }
                for task in outcome.scheduled {
                    let permit = concurrency.clone().acquire_owned().await.unwrap();
                    let tmgr = task_manager.clone();
                    let exec = executor.clone();
                    let net = network.clone();
                    let integ = integrity.clone();
                    let manager_clone = manager.clone();
                    let checkpoint_clone = checkpoint.clone();
                    let controller = controller_state.clone();
                    tokio::spawn(async move {
                        if let Err(err) = run_task(
                            task,
                            tmgr,
                            exec,
                            net,
                            integ,
                            manager_clone,
                            checkpoint_clone,
                            controller,
                            permit,
                        )
                        .await
                        {
                            log::error!("task execution failed: {err}");
                        }
                    });
                }
                sleep(Duration::from_millis(100)).await;
            }
        }
    }

    fn network_loop(&self, shutdown: ShutdownToken) -> impl std::future::Future<Output = ()> {
        let network = self.network.clone();
        let config = self.network_config.clone();
        let queue_config = self.task_queue_config.clone();
        let task_manager = self.task_manager.clone();
        async move {
            let mut ticker = interval(Duration::from_secs(config.heartbeat_interval_sec));
            while !shutdown.is_shutdown() {
                tokio::select! {
                    _ = ticker.tick() => {
                        if let Err(err) = network.heartbeat().await {
                            log::warn!("heartbeat failed: {err}");
                        }
                        let (pending, _) = task_manager.counts().await;
                        if pending < queue_config.max_pending_tasks {
                            match network.fetch_tasks(config.fetch_batch_size).await {
                                Ok(envelopes) => {
                                    for env in envelopes {
                                        if let Err(err) = task_manager.admit(env).await {
                                            log::warn!("task admission failed: {err}");
                                        }
                                    }
                                }
                                Err(err) => log::warn!("fetch_tasks failed: {err}"),
                            }
                        }
                    }
                    _ = shutdown.notified() => break,
                }
            }
        }
    }
}

impl Daemon {
    fn evaluate_daemon_state(
        snapshot: &ResourceSnapshot,
        previous: Option<&ResourceSnapshot>,
        current: DaemonState,
        config: &ResourceConfig,
    ) -> DaemonState {
        let mut target = DaemonState::Running;
        let thermal = snapshot
            .temperature_celsius
            .map(|t| t >= config.thermal_limit_celsius)
            .unwrap_or(false);
        let cpu_over = snapshot.cpu_usage_percent >= config.cpu_cap_percent + 5.0;
        let io_burst = snapshot.io_activity_score >= config.burst_threshold_percent;
        if thermal || cpu_over || io_burst {
            target = DaemonState::Degraded;
        }
        let user_active = config.pause_on_user_activity && snapshot.user_active;
        let cpu_spike = previous.is_some_and(|prev| {
            (snapshot.cpu_usage_percent - prev.cpu_usage_percent).max(0.0)
                >= config.burst_threshold_percent
        });
        let mem_spike = previous.is_some_and(|prev| {
            snapshot
                .memory_used_bytes
                .saturating_sub(prev.memory_used_bytes)
                > (config.memory_cap_mb * 1024 * 1024 / 10)
        });
        if user_active || cpu_spike || mem_spike {
            target = DaemonState::Paused;
        }
        if matches!(current, DaemonState::Degraded) && matches!(target, DaemonState::Running) {
            let still_hot = snapshot
                .temperature_celsius
                .map(|t| t > config.thermal_limit_celsius - 5.0)
                .unwrap_or(false);
            if still_hot {
                return DaemonState::Degraded;
            }
        }
        if matches!(current, DaemonState::Paused)
            && matches!(target, DaemonState::Running)
            && (snapshot.cpu_usage_percent > config.burst_threshold_percent || snapshot.user_active)
        {
            return DaemonState::Paused;
        }
        target
    }
}

#[allow(clippy::too_many_arguments)]
async fn run_task(
    task: crate::core::models::task::Task,
    manager: Arc<TaskManager>,
    executor: Arc<TaskExecutor>,
    network: Arc<dyn NetworkBridge>,
    integrity: Arc<dyn IntegrityChecker>,
    resource_manager: Arc<ResourceManager>,
    checkpoint: Arc<CheckpointManager>,
    controller_state: ControllerStateStore,
    _permit: OwnedSemaphorePermit,
) -> Result<(), anyhow::Error> {
    let task_id = task.metadata.task_id.clone();
    manager.transition(&task_id, TaskState::Running).await.ok();
    send_progress(
        &manager,
        &network,
        &integrity,
        &resource_manager,
        &task,
        TaskState::Running,
        1,
    )
    .await;
    match executor.execute_task(&task).await {
        Ok(result) => {
            manager
                .transition(&task_id, TaskState::Succeeded)
                .await
                .ok();
            controller_state.record_task_success().await;
            let envelope = build_result_envelope(&task, result, &integrity)?;
            if let Err(err) = network.submit_result(envelope).await {
                log::error!("submit_result failed: {err}");
            }
            send_progress(
                &manager,
                &network,
                &integrity,
                &resource_manager,
                &task,
                TaskState::Succeeded,
                1,
            )
            .await;
            manager.remove(&task_id).await;
        }
        Err(err) => {
            manager.transition(&task_id, TaskState::Failed).await.ok();
            controller_state.record_task_failure().await;
            match &err {
                TaskExecutionError::Container(_) => {
                    controller_state.record_container_failure().await;
                }
                TaskExecutionError::Aborted => {
                    controller_state.record_task_abort().await;
                }
            }
            log::error!("task {task_id} failed: {err}");
            let _ = checkpoint
                .save(&task, format!("failure:{err}").as_bytes(), 0)
                .await;
        }
    }
    Ok(())
}

fn build_result_envelope(
    task: &crate::core::models::task::Task,
    mut result: crate::core::models::task::TaskResult,
    integrity: &Arc<dyn IntegrityChecker>,
) -> Result<TaskResultEnvelope, anyhow::Error> {
    let mut buffer = Vec::new();
    if let Some(payload) = &result.result_payload {
        buffer.extend_from_slice(payload);
    }
    if let Some(stdout) = &result.stdout {
        buffer.extend_from_slice(stdout);
    }
    if let Some(stderr) = &result.stderr {
        buffer.extend_from_slice(stderr);
    }
    result.final_hash = integrity.hash(&buffer)?;
    let final_hash_buf = ByteBuf::from(result.final_hash.clone());
    Ok(TaskResultEnvelope {
        task_id: task.metadata.task_id.clone(),
        result_payload: result.result_payload.map(ByteBuf::from),
        exit_code: result.exit_code,
        error_message: result.error_message,
        stdout: result.stdout.map(ByteBuf::from),
        stderr: result.stderr.map(ByteBuf::from),
        final_hash: final_hash_buf,
        signature: ByteBuf::from(Vec::new()),
    })
}

async fn send_progress(
    manager: &Arc<TaskManager>,
    network: &Arc<dyn NetworkBridge>,
    integrity: &Arc<dyn IntegrityChecker>,
    resource_manager: &Arc<ResourceManager>,
    task: &crate::core::models::task::Task,
    state: TaskState,
    work_inc: u64,
) {
    if let Ok(total) = manager
        .add_work_units(&task.metadata.task_id, work_inc)
        .await
    {
        let snapshot = resource_manager.latest_snapshot().await;
        let hash_input = format!("{}:{}", task.metadata.task_id, total);
        let incremental_hash = integrity.hash(hash_input.as_bytes()).unwrap_or_default();
        let env = TaskProgressEnvelope {
            task_id: task.metadata.task_id.clone(),
            state,
            work_units_completed: total,
            estimated_work_units_total: task.metadata.estimated_work_units,
            incremental_hash: ByteBuf::from(incremental_hash),
            checkpoint_digest: None,
            resource_snapshot: snapshot,
            timestamp_utc: chrono::Utc::now().timestamp(),
            signature: ByteBuf::from(Vec::new()),
        };
        if let Err(err) = network.send_progress(env).await {
            log::warn!("send_progress failed: {err}");
        }
    }
}
