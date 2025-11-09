//! Application-wide error definitions and conversions.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),

    #[error("Bootstrap error: {0}")]
    Bootstrap(#[from] BootstrapError),

    #[error("Daemon runtime error: {0}")]
    Daemon(#[from] DaemonError),

    #[error("Unknown error: {0}")]
    Other(String),
}

#[derive(Debug, Error)]
#[error("Configuration load failed: {message}")]
pub struct ConfigError {
    pub message: String,
}

#[derive(Debug, Error)]
#[error("Bootstrap failed: {message}")]
pub struct BootstrapError {
    pub message: String,
}

#[derive(Debug, Error)]
#[error("Daemon error: {message}")]
pub struct DaemonError {
    pub message: String,
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        AppError::Other(err.to_string())
    }
}
