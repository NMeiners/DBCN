use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::interface::StorageError;

/// Errors that occur while loading or validating configuration.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("failed to read config: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to parse config: {0}")]
    Parse(String),
    #[error("configuration invalid: {0}")]
    Invalid(String),
    #[error("storage path invalid: {0}")]
    Storage(String),
}

/// Root host configuration as described in the specification.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct HostConfig {
    pub general: GeneralConfig,
    pub network: NetworkConfig,
    pub storage: StorageConfig,
    pub resource: ResourceConfig,
    pub security: SecurityConfig,
    pub container: ContainerConfig,
    pub telemetry: TelemetryConfig,
    pub task_queue: TaskQueueConfig,
    pub checkpoint: CheckpointConfig,
}

impl HostConfig {
    /// Load configuration from disk or fall back to defaults when the file is missing.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        if path.exists() {
            let bytes = fs::read(path)?;
            let cfg: HostConfig = serde_json::from_slice(&bytes)
                .map_err(|err| ConfigError::Parse(err.to_string()))?;
            cfg.validate()?;
            Ok(cfg)
        } else {
            let cfg = HostConfig::default();
            cfg.validate()?;
            Ok(cfg)
        }
    }

    /// Validates all nested configs according to the spec invariants.
    pub fn validate(&self) -> Result<(), ConfigError> {
        self.general.validate()?;
        self.network.validate()?;
        self.storage.validate()?;
        self.resource.validate()?;
        self.security.validate()?;
        self.container.validate()?;
        self.telemetry.validate()?;
        self.task_queue.validate()?;
        self.checkpoint.validate()?;
        Ok(())
    }
}

/// General host configuration controlling log level and daemon enabling.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GeneralConfig {
    pub log_level: LogLevel,
    pub enable_daemon: bool,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            log_level: LogLevel::Info,
            enable_daemon: true,
        }
    }
}

impl GeneralConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        let _ = self.log_level.to_level_filter();
        Ok(())
    }
}

/// Supported log level values.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub fn to_level_filter(&self) -> log::LevelFilter {
        match self {
            LogLevel::Trace => log::LevelFilter::Trace,
            LogLevel::Debug => log::LevelFilter::Debug,
            LogLevel::Info => log::LevelFilter::Info,
            LogLevel::Warn => log::LevelFilter::Warn,
            LogLevel::Error => log::LevelFilter::Error,
        }
    }
}

/// Networking options for the foreign bridge.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub enable_sync: bool,
    pub server_url: String,
    pub fetch_batch_size: usize,
    pub heartbeat_interval_sec: u64,
    pub request_timeout_sec: u64,
    pub retry_backoff_ms: u64,
    pub max_backoff_ms: u64,
    #[serde(default)]
    pub protocol_format: ProtocolFormatKind,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            enable_sync: true,
            server_url: "https://api.dbcn.invalid".to_string(),
            fetch_batch_size: 2,
            heartbeat_interval_sec: 30,
            request_timeout_sec: 10,
            retry_backoff_ms: 500,
            max_backoff_ms: 10_000,
            protocol_format: ProtocolFormatKind::Json,
        }
    }
}

impl NetworkConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.enable_sync && self.server_url.trim().is_empty() {
            return Err(ConfigError::Invalid(
                "network.server_url must be set".into(),
            ));
        }
        if self.fetch_batch_size == 0 {
            return Err(ConfigError::Invalid(
                "network.fetch_batch_size must be > 0".into(),
            ));
        }
        if self.heartbeat_interval_sec == 0
            || self.request_timeout_sec == 0
            || self.retry_backoff_ms == 0
        {
            return Err(ConfigError::Invalid(
                "network timing fields must be > 0".into(),
            ));
        }
        if self.retry_backoff_ms > self.max_backoff_ms {
            return Err(ConfigError::Invalid(
                "network.retry_backoff_ms must be <= max_backoff_ms".into(),
            ));
        }
        Ok(())
    }
}

/// Supported wire formats for protocol serialization.
#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq, Default)]
pub enum ProtocolFormatKind {
    #[default]
    Json,
    Cbor,
}

/// Storage layout configuration.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StorageConfig {
    pub root_path: PathBuf,
    pub temp_path: PathBuf,
    pub payload_path: PathBuf,
    pub checkpoint_path: PathBuf,
    pub results_path: PathBuf,
    pub metadata_path: PathBuf,
    pub template_path: PathBuf,
    pub skeleton_path: PathBuf,
    pub runtime_path: PathBuf,
    pub max_temp_usage_mb: u64,
}

impl Default for StorageConfig {
    fn default() -> Self {
        let root = PathBuf::from("dbcn_root");
        Self {
            root_path: root.clone(),
            temp_path: root.join("temp"),
            payload_path: root.join("tasks").join("payloads"),
            checkpoint_path: root.join("tasks").join("checkpoints"),
            results_path: root.join("tasks").join("results"),
            metadata_path: root.join("tasks").join("metadata"),
            template_path: root.join("containers").join("templates"),
            skeleton_path: root.join("containers").join("skeletons"),
            runtime_path: root.join("containers").join("runtime"),
            max_temp_usage_mb: 1024,
        }
    }
}

impl StorageConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.max_temp_usage_mb == 0 {
            return Err(ConfigError::Invalid(
                "storage.max_temp_usage_mb must be > 0".into(),
            ));
        }
        for path in [
            &self.temp_path,
            &self.payload_path,
            &self.checkpoint_path,
            &self.results_path,
            &self.metadata_path,
            &self.template_path,
            &self.skeleton_path,
            &self.runtime_path,
        ] {
            self.ensure_within_root(path)?;
        }
        Ok(())
    }

    fn ensure_within_root(&self, path: &Path) -> Result<(), ConfigError> {
        let absolute_root =
            fs::canonicalize(&self.root_path).unwrap_or_else(|_| self.root_path.clone());
        let absolute_path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            absolute_root.join(path)
        };
        if !absolute_path.starts_with(&absolute_root) {
            return Err(ConfigError::Storage(format!(
                "{} escapes storage root",
                path.display()
            )));
        }
        Ok(())
    }

    /// Ensures the directory structure exists prior to daemon startup.
    pub fn prepare_layout(&self) -> Result<(), ConfigError> {
        let all_paths = [
            &self.root_path,
            &self.temp_path,
            &self.payload_path,
            &self.checkpoint_path,
            &self.results_path,
            &self.metadata_path,
            &self.template_path,
            &self.skeleton_path,
            &self.runtime_path,
        ];
        for path in all_paths {
            fs::create_dir_all(path)?;
        }
        Ok(())
    }
}

/// Resource sampling policy configuration.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResourceConfig {
    pub sample_interval_ms: u64,
    pub cpu_cap_percent: f32,
    pub memory_cap_mb: u64,
    pub io_cap_mb_per_sec: u64,
    pub thermal_limit_celsius: f32,
    pub burst_threshold_percent: f32,
    pub pause_on_user_activity: bool,
}

impl Default for ResourceConfig {
    fn default() -> Self {
        Self {
            sample_interval_ms: 1_000,
            cpu_cap_percent: 35.0,
            memory_cap_mb: 2048,
            io_cap_mb_per_sec: 512,
            thermal_limit_celsius: 85.0,
            burst_threshold_percent: 80.0,
            pause_on_user_activity: true,
        }
    }
}

impl ResourceConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.sample_interval_ms == 0
            || !(0.0..=100.0).contains(&self.cpu_cap_percent)
            || self.memory_cap_mb == 0
            || self.io_cap_mb_per_sec == 0
            || !(40.0..=110.0).contains(&self.thermal_limit_celsius)
            || !(0.0..=100.0).contains(&self.burst_threshold_percent)
        {
            return Err(ConfigError::Invalid("resource config invalid".into()));
        }
        Ok(())
    }
}

/// Security subsystem configuration.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub hash_algorithm: String,
    pub signature_algorithm: String,
    pub encryption_algorithm: String,
    pub key_store_path: PathBuf,
    pub encrypt_checkpoints: bool,
    pub encrypt_payloads: bool,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            hash_algorithm: "sha256".into(),
            signature_algorithm: "ed25519".into(),
            encryption_algorithm: "aes-gcm".into(),
            key_store_path: PathBuf::from("dbcn_root/state/keys"),
            encrypt_checkpoints: false,
            encrypt_payloads: false,
        }
    }
}

impl SecurityConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        let supported_hash = ["sha256"];
        if !supported_hash.contains(&self.hash_algorithm.as_str()) {
            return Err(ConfigError::Invalid("unsupported hash algorithm".into()));
        }
        if self.signature_algorithm != "ed25519" {
            return Err(ConfigError::Invalid(
                "signature_algorithm must be ed25519".into(),
            ));
        }
        if self.encryption_algorithm != "aes-gcm" {
            return Err(ConfigError::Invalid(
                "encryption_algorithm must be aes-gcm".into(),
            ));
        }
        Ok(())
    }
}

/// Container execution limits.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContainerConfig {
    pub max_concurrent_containers: usize,
    pub default_cpu_limit_cores: f32,
    pub default_memory_limit_mb: u64,
    pub enable_networking_by_default: bool,
    pub enable_gpu_by_default: bool,
    pub sandbox_enforce: bool,
}

impl Default for ContainerConfig {
    fn default() -> Self {
        Self {
            max_concurrent_containers: 2,
            default_cpu_limit_cores: 1.0,
            default_memory_limit_mb: 1024,
            enable_networking_by_default: false,
            enable_gpu_by_default: false,
            sandbox_enforce: true,
        }
    }
}

impl ContainerConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.max_concurrent_containers == 0
            || self.default_cpu_limit_cores <= 0.0
            || self.default_memory_limit_mb == 0
        {
            return Err(ConfigError::Invalid("container config invalid".into()));
        }
        Ok(())
    }
}

/// Telemetry reporting configuration.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TelemetryConfig {
    pub enabled: bool,
    pub interval_sec: u64,
    pub log_resource_snapshots: bool,
}

impl Default for TelemetryConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_sec: 30,
            log_resource_snapshots: true,
        }
    }
}

impl TelemetryConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.enabled && self.interval_sec == 0 {
            return Err(ConfigError::Invalid(
                "telemetry.interval_sec must be > 0 when enabled".into(),
            ));
        }
        Ok(())
    }
}

/// Task queue behavior configuration.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaskQueueConfig {
    pub max_pending_tasks: usize,
    pub max_retries_per_task: u32,
}

impl Default for TaskQueueConfig {
    fn default() -> Self {
        Self {
            max_pending_tasks: 128,
            max_retries_per_task: 3,
        }
    }
}

impl TaskQueueConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.max_pending_tasks == 0 {
            return Err(ConfigError::Invalid(
                "task_queue.max_pending_tasks must be > 0".into(),
            ));
        }
        Ok(())
    }
}

/// Checkpointing policy configuration.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CheckpointConfig {
    pub enabled: bool,
    pub max_checkpoints_per_task: u32,
    pub checkpoint_interval_sec: u64,
}

impl Default for CheckpointConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_checkpoints_per_task: 4,
            checkpoint_interval_sec: 60,
        }
    }
}

impl CheckpointConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.enabled && (self.max_checkpoints_per_task == 0 || self.checkpoint_interval_sec == 0)
        {
            return Err(ConfigError::Invalid(
                "checkpoint config invalid when enabled".into(),
            ));
        }
        Ok(())
    }
}

/// Helper so storage module can translate config errors into storage ones.
impl From<ConfigError> for StorageError {
    fn from(err: ConfigError) -> Self {
        StorageError::Unavailable(err.to_string())
    }
}
