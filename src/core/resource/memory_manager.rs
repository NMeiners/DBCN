use std::sync::Arc;

use crate::core::interface::{PlatformResourceProvider, ResourceError};

/// Returns (used_bytes, total_bytes).
pub async fn sample_memory(
    provider: Arc<dyn PlatformResourceProvider>,
) -> Result<(u64, u64), ResourceError> {
    let used = provider.memory_used_bytes().await?;
    let total = provider.memory_total_bytes().await?;
    Ok((used, total))
}
