//! Application bootstrap and dependency wiring.

use crate::app::{config::Config, errors::BootstrapError, AppHandle};
use crate::core::controller::Daemon; // core module will be implemented later

/// Initialize the daemon and supporting systems.
///
/// Creates all major components, wires dependencies,
/// and returns an `AppHandle` ready to run.
pub async fn init(cfg: Config) -> Result<AppHandle, BootstrapError> {
    // TODO: Initialize subsystems (security, local, foreign)
    // and pass them into the Daemon constructor.

    // Placeholder daemon for now.
    let daemon = Daemon::new(cfg).map_err(|e| BootstrapError {
        message: format!("Failed to start daemon: {:?}", e),
    })?;

    Ok(AppHandle { daemon })
}
