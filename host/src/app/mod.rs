//! Application-level orchestration layer.
//! Connects configuration, core daemon, and runtime control.

pub mod bootstrap;
pub mod config;
pub mod controller;
pub mod errors;
pub mod telemetry;

/* 
   The `AppHandle` struct represents a fully initialized
   daemon instance. It provides lifecycle control and acts
   as the top-level handle for runtime management.
*/

use crate::core::controller::Daemon; // will exist later

pub struct AppHandle {
    pub daemon: Daemon,
}

impl AppHandle {
    /// Run the main daemon until shutdown or error.
    pub async fn run(&mut self) -> Result<(), errors::AppError> {
        self.daemon.run().await.map_err(errors::AppError::from)
    }
}
