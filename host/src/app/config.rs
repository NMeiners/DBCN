//! Configuration loader and validation layer.

use std::path::Path;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub general: GeneralConfig,
    pub network: NetworkConfig,
    pub resource: ResourceConfig,
    pub security: SecurityConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    pub node_id: Option<String>,
    pub log_level: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub server_url: Option<String>,
    pub enable_sync: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceConfig {
    pub cpu_limit: Option<f32>,
    pub memory_limit: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub enable_integrity_check: bool,
    pub key_path: Option<String>,
}

/// Load configuration file (YAML/TOML/JSON) into structured `Config`.
pub async fn load_config(_path: &Path) -> Result<Config, crate::app::errors::ConfigError> {
    // Placeholder: actual file loading will be implemented later.
    // For now, ignore the provided path and return a default config to let bootstrap proceed.
    Ok(Config {
        general: GeneralConfig { node_id: None, log_level: Some("info".to_string()) },
        network: NetworkConfig { server_url: None, enable_sync: false },
        resource: ResourceConfig { cpu_limit: None, memory_limit: None },
        security: SecurityConfig { enable_integrity_check: true, key_path: None },
    })
}
