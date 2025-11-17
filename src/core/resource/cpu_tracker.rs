use std::sync::Arc;

use crate::core::interface::{PlatformResourceProvider, ResourceError};

/// Samples CPU usage utilising the platform provider.
pub async fn sample_cpu(provider: Arc<dyn PlatformResourceProvider>) -> Result<f32, ResourceError> {
    provider.cpu_usage_percent().await
}
