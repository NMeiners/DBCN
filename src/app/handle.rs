use crate::app::config::HostConfig;
use crate::core::controller::daemon::Daemon;
use crate::core::controller::shutdown::ShutdownToken;

/// Owns the daemon lifecycle and exposes run/shutdown helpers.
pub struct AppHandle {
    _config: HostConfig,
    daemon: Option<Daemon>,
    shutdown: ShutdownToken,
}

impl AppHandle {
    pub fn new(config: HostConfig, daemon: Daemon) -> Self {
        let shutdown = daemon.shutdown_token();
        Self {
            _config: config,
            daemon: Some(daemon),
            shutdown,
        }
    }

    pub fn shutdown_token(&self) -> ShutdownToken {
        self.shutdown.clone()
    }

    pub fn request_shutdown(&self) {
        self.shutdown.request_shutdown();
    }

    pub async fn run(mut self) -> anyhow::Result<()> {
        if let Some(mut daemon) = self.daemon.take() {
            daemon.run().await?;
        }
        Ok(())
    }
}
