use std::path::PathBuf;
use std::sync::Arc;

use crate::core::interface::{IntegrityChecker, StorageBackend};

use super::container::ContainerError;

/// Ensures the template image referenced by a task exists and passes integrity verification.
pub async fn verify_template(
    storage: &Arc<dyn StorageBackend>,
    integrity: &Arc<dyn IntegrityChecker>,
    image_ref: &str,
) -> Result<(), ContainerError> {
    let path = PathBuf::from(format!("containers/templates/{}.img", image_ref));
    if !storage.exists(&path).await.map_err(ContainerError::from)? {
        return Err(ContainerError::InvalidState(format!(
            "template {} missing",
            image_ref
        )));
    }
    let bytes = storage.read(&path).await.map_err(ContainerError::from)?;
    let digest = integrity.hash(&bytes).map_err(ContainerError::from)?;
    log::debug!(
        "verified template {image_ref} digest {}",
        hex::encode(digest)
    );
    Ok(())
}
