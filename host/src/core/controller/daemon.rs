//! Lightweight stub of the Daemon used by the app during bootstrap.

use crate::app::config::Config;
use crate::app::errors::DaemonError;

pub struct Daemon {
    _cfg: Config,
}

impl Daemon {
    /// Create a new daemon from configuration.
    pub fn new(cfg: Config) -> Result<Self, DaemonError> {
        Ok(Daemon { _cfg: cfg })
    }

    /// Run the daemon until shutdown. For the stub, just OK immediately.
    pub async fn run(&mut self) -> Result<(), DaemonError> {
        Ok(())
    }
}
