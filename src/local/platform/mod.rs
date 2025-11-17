use async_trait::async_trait;
use sysinfo::System;
use tokio::sync::Mutex;

use crate::core::interface::{PlatformResourceProvider, ResourceError};

/// Cross-platform system metrics provider backed by sysinfo.
pub struct SystemResourceProvider {
    system: Mutex<System>,
}

impl SystemResourceProvider {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        Self {
            system: Mutex::new(sys),
        }
    }
}

impl Default for SystemResourceProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl PlatformResourceProvider for SystemResourceProvider {
    async fn cpu_usage_percent(&self) -> Result<f32, ResourceError> {
        let mut sys = self.system.lock().await;
        sys.refresh_cpu();
        let cpus = sys.cpus();
        if cpus.is_empty() {
            return Err(ResourceError::Unsupported("cpu"));
        }
        let total: f32 = cpus.iter().map(|cpu| cpu.cpu_usage()).sum();
        Ok((total / cpus.len() as f32).clamp(0.0, 100.0))
    }

    async fn memory_used_bytes(&self) -> Result<u64, ResourceError> {
        let mut sys = self.system.lock().await;
        sys.refresh_memory();
        Ok(sys.used_memory() * 1024)
    }

    async fn memory_total_bytes(&self) -> Result<u64, ResourceError> {
        let mut sys = self.system.lock().await;
        sys.refresh_memory();
        Ok(sys.total_memory() * 1024)
    }

    async fn io_activity_score(&self) -> Result<f32, ResourceError> {
        Ok(0.0)
    }

    async fn temperature_celsius(&self) -> Result<Option<f32>, ResourceError> {
        Ok(None)
    }

    async fn battery_level_percent(&self) -> Result<Option<u8>, ResourceError> {
        Ok(None)
    }

    async fn user_active(&self) -> Result<bool, ResourceError> {
        let cpu = self.cpu_usage_percent().await?;
        Ok(cpu > 50.0)
    }
}
