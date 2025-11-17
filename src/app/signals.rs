use crate::core::controller::shutdown::ShutdownToken;

/// Installs CTRL+C handlers that request daemon shutdown.
pub fn install_signal_handlers(shutdown: ShutdownToken) {
    tokio::spawn(async move {
        if let Err(err) = tokio::signal::ctrl_c().await {
            log::error!("ctrl_c handler failed: {err}");
            return;
        }
        log::info!("shutdown signal received");
        shutdown.request_shutdown();
    });
}
