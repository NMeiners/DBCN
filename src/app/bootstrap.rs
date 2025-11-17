use std::path::Path;
use std::sync::Arc;

use anyhow::Context;

use crate::app::config::HostConfig;
use crate::core::checkpoint::CheckpointManager;
use crate::core::container::{ContainerManager, SimpleContainerManager};
use crate::core::controller::daemon::Daemon;
use crate::core::resource::ResourceManager;
use crate::core::task::executor::TaskExecutor;
use crate::core::task::{metadata::TaskAdmission, TaskManager};
use crate::foreign::build_network_bridge;
use crate::local::{self, build_platform_resource_provider};
use crate::security::build_security_providers;

use super::handle::AppHandle;

pub async fn bootstrap(config_path: &Path) -> anyhow::Result<AppHandle> {
    let config = HostConfig::load(config_path)
        .map_err(|err| anyhow::anyhow!("config load failed: {err}"))?;
    config
        .storage
        .prepare_layout()
        .map_err(|err| anyhow::anyhow!("storage prep failed: {err}"))?;
    let (security_provider, integrity_checker) =
        build_security_providers(&config.security).context("security init failed")?;
    let storage_backend =
        local::build_storage_backend(&config.storage, Some(integrity_checker.clone()));
    let pager = local::build_pager(
        storage_backend.clone(),
        &config.storage,
        &config.checkpoint,
        Some(security_provider.clone()),
        &config.security,
    );
    let platform_provider = build_platform_resource_provider();
    let resource_manager = Arc::new(ResourceManager::new(platform_provider));
    let admission = TaskAdmission::new(
        security_provider.clone(),
        integrity_checker.clone(),
        config.resource.clone(),
    );
    let task_manager = Arc::new(TaskManager::new(admission));
    let container_manager: Arc<dyn ContainerManager> = Arc::new(SimpleContainerManager::new(
        config.container.clone(),
        storage_backend.clone(),
        integrity_checker.clone(),
    ));
    let executor = Arc::new(TaskExecutor::new(
        container_manager.clone(),
        config.container.clone(),
    ));
    let checkpoint_manager = Arc::new(CheckpointManager::new(pager, integrity_checker.clone()));
    let network = build_network_bridge(&config.network, security_provider.clone())
        .context("network init failed")?;

    let daemon = Daemon::new(
        resource_manager,
        task_manager,
        executor,
        container_manager,
        network,
        integrity_checker,
        checkpoint_manager,
        config.resource.clone(),
        config.network.clone(),
        config.task_queue.clone(),
        config.container.clone(),
        config.telemetry.clone(),
    );

    Ok(AppHandle::new(config, daemon))
}
