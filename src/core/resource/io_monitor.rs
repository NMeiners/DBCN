use std::sync::Arc;

use crate::core::interface::{PlatformResourceProvider, ResourceError};

pub async fn sample_io(provider: Arc<dyn PlatformResourceProvider>) -> Result<f32, ResourceError> {
    provider.io_activity_score().await
}
