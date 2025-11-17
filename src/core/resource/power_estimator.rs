use std::sync::Arc;

use crate::core::interface::{PlatformResourceProvider, ResourceError};

pub async fn sample_temperature(
    provider: Arc<dyn PlatformResourceProvider>,
) -> Result<Option<f32>, ResourceError> {
    provider.temperature_celsius().await
}

pub async fn sample_battery(
    provider: Arc<dyn PlatformResourceProvider>,
) -> Result<Option<u8>, ResourceError> {
    provider.battery_level_percent().await
}
