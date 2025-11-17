use std::sync::Arc;

use crate::app::config::ResourceConfig;
use crate::core::interface::{IntegrityChecker, SecurityProvider};
use serde_bytes::ByteBuf;

use crate::core::models::task::{ResourceRequest, TaskEnvelope, TaskRecord};

/// Errors that can happen while admitting a task envelope.
#[derive(Debug, thiserror::Error)]
pub enum TaskAdmissionError {
    #[error("signature verification failed")]
    InvalidSignature,
    #[error("payload hash mismatch")]
    PayloadMismatch,
    #[error("resource request invalid: {0}")]
    InvalidResources(String),
    #[error("serialization error: {0}")]
    Serialization(String),
}

/// Validates incoming envelopes before they enter the queue.
pub struct TaskAdmission {
    security: Arc<dyn SecurityProvider>,
    integrity: Arc<dyn IntegrityChecker>,
    resource_config: ResourceConfig,
}

impl TaskAdmission {
    pub fn new(
        security: Arc<dyn SecurityProvider>,
        integrity: Arc<dyn IntegrityChecker>,
        resource_config: ResourceConfig,
    ) -> Self {
        Self {
            security,
            integrity,
            resource_config,
        }
    }

    pub fn admit(&self, envelope: TaskEnvelope) -> Result<TaskRecord, TaskAdmissionError> {
        self.verify_signature(&envelope)?;
        self.verify_payload_hash(&envelope)?;
        self.validate_resources(&envelope.resource_request)?;
        Ok(TaskRecord::new(
            envelope.metadata.clone(),
            envelope.resource_request.clone(),
        ))
    }

    fn verify_signature(&self, envelope: &TaskEnvelope) -> Result<(), TaskAdmissionError> {
        let canonical = self
            .canonicalize(envelope)
            .map_err(TaskAdmissionError::Serialization)?;
        self.security
            .verify(&canonical, envelope.signature.as_ref())
            .map_err(|_| TaskAdmissionError::InvalidSignature)
    }

    fn verify_payload_hash(&self, envelope: &TaskEnvelope) -> Result<(), TaskAdmissionError> {
        self.integrity
            .verify_hash(
                envelope.payload_bytes.as_ref(),
                envelope.payload_hash.as_ref(),
            )
            .map_err(|_| TaskAdmissionError::PayloadMismatch)
    }

    fn validate_resources(&self, request: &ResourceRequest) -> Result<(), TaskAdmissionError> {
        if request.cpu_cores <= 0.0 || request.cpu_cores > 8.0 {
            return Err(TaskAdmissionError::InvalidResources(
                "cpu_cores out of range".into(),
            ));
        }
        let mem_cap = self.resource_config.memory_cap_mb * 1024 * 1024;
        if request.memory_bytes == 0 || request.memory_bytes > mem_cap {
            return Err(TaskAdmissionError::InvalidResources(
                "memory_bytes exceeds host cap".into(),
            ));
        }
        if let Some(io) = request.io_bytes_per_sec {
            let io_cap = self.resource_config.io_cap_mb_per_sec * 1024 * 1024;
            if io > io_cap {
                return Err(TaskAdmissionError::InvalidResources(
                    "io_bytes_per_sec exceeds host cap".into(),
                ));
            }
        }
        Ok(())
    }

    fn canonicalize(&self, envelope: &TaskEnvelope) -> Result<Vec<u8>, String> {
        let mut clone = envelope.clone();
        clone.signature = ByteBuf::from(Vec::new());
        serde_json::to_vec(&clone).map_err(|err| err.to_string())
    }
}
