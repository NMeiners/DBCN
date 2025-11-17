use std::sync::Arc;

use serde::{de::DeserializeOwned, Serialize};
use serde_bytes::ByteBuf;

use crate::core::interface::NetworkError;
use crate::core::models::task::{TaskEnvelope, TaskProgressEnvelope, TaskResultEnvelope};

/// Errors thrown during protocol serialization/deserialization.
#[derive(Debug, thiserror::Error)]
pub enum ProtocolError {
    #[error("serialization failure: {0}")]
    Serialize(String),
    #[error("deserialization failure: {0}")]
    Deserialize(String),
}

#[derive(Clone, Copy, Debug)]
pub enum ProtocolFormat {
    Json,
    Cbor,
}

/// Codec responsible for wire serialization.
pub struct ProtocolCodec {
    format: ProtocolFormat,
}

impl ProtocolCodec {
    pub fn new(format: ProtocolFormat) -> Arc<Self> {
        Arc::new(Self { format })
    }

    pub fn deserialize_tasks(&self, data: &[u8]) -> Result<Vec<TaskEnvelope>, ProtocolError> {
        self.deserialize(data)
    }

    pub fn serialize_envelope(&self, env: &TaskEnvelope) -> Result<Vec<u8>, ProtocolError> {
        self.serialize(env)
    }

    pub fn deserialize_envelope(&self, data: &[u8]) -> Result<TaskEnvelope, ProtocolError> {
        self.deserialize(data)
    }

    pub fn serialize_result(&self, env: &TaskResultEnvelope) -> Result<Vec<u8>, ProtocolError> {
        self.serialize(env)
    }

    pub fn serialize_progress(&self, env: &TaskProgressEnvelope) -> Result<Vec<u8>, ProtocolError> {
        self.serialize(env)
    }

    pub fn canonicalize_result(&self, env: &TaskResultEnvelope) -> Result<Vec<u8>, ProtocolError> {
        let mut clone = env.clone();
        clone.signature = ByteBuf::from(Vec::new());
        self.serialize(&clone)
    }

    pub fn canonicalize_progress(
        &self,
        env: &TaskProgressEnvelope,
    ) -> Result<Vec<u8>, ProtocolError> {
        let mut clone = env.clone();
        clone.signature = ByteBuf::from(Vec::new());
        self.serialize(&clone)
    }

    fn serialize<T: Serialize>(&self, value: &T) -> Result<Vec<u8>, ProtocolError> {
        match self.format {
            ProtocolFormat::Json => {
                serde_json::to_vec(value).map_err(|err| ProtocolError::Serialize(err.to_string()))
            }
            ProtocolFormat::Cbor => {
                serde_cbor::to_vec(value).map_err(|err| ProtocolError::Serialize(err.to_string()))
            }
        }
    }

    fn deserialize<T: DeserializeOwned>(&self, data: &[u8]) -> Result<T, ProtocolError> {
        match self.format {
            ProtocolFormat::Json => serde_json::from_slice(data)
                .map_err(|err| ProtocolError::Deserialize(err.to_string())),
            ProtocolFormat::Cbor => serde_cbor::from_slice(data)
                .map_err(|err| ProtocolError::Deserialize(err.to_string())),
        }
    }
}

impl From<ProtocolError> for NetworkError {
    fn from(err: ProtocolError) -> Self {
        NetworkError::Protocol(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::models::task::{ResourceRequest, TaskEnvelope, TaskMetadata, TaskPriority};
    use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
    use base64::Engine;
    use serde_bytes::ByteBuf;
    use serde_json::Value;

    #[test]
    fn task_envelope_round_trip() {
        let codec = ProtocolCodec::new(ProtocolFormat::Json);
        let envelope = sample_envelope();
        let data = codec.serialize_envelope(&envelope).unwrap();
        let decoded = codec.deserialize_envelope(&data).unwrap();
        assert_eq!(decoded.id, envelope.id);
    }

    #[test]
    fn json_serialization_uses_base64_strings() {
        let codec = ProtocolCodec::new(ProtocolFormat::Json);
        let envelope = sample_envelope();
        let data = codec.serialize_envelope(&envelope).unwrap();
        let value: Value = serde_json::from_slice(&data).unwrap();
        let payload_b64 = value["payload_bytes"]
            .as_str()
            .expect("payload_bytes should be present");
        assert_eq!(payload_b64, BASE64_STANDARD.encode([1u8, 2, 3]));
    }

    fn sample_envelope() -> TaskEnvelope {
        TaskEnvelope {
            id: "task".into(),
            metadata: TaskMetadata {
                task_id: "task".into(),
                kind: "unit".into(),
                priority: TaskPriority::High,
                required_template: "tmp".into(),
                labels: vec![],
                estimated_work_units: 10,
                max_run_time_sec: None,
            },
            resource_request: ResourceRequest {
                cpu_cores: 1.0,
                memory_bytes: 1024,
                io_bytes_per_sec: None,
                wants_gpu: false,
            },
            payload_bytes: ByteBuf::from(vec![1, 2, 3]),
            payload_hash: ByteBuf::from(vec![4, 5, 6]),
            signature: ByteBuf::from(vec![7, 8, 9]),
        }
    }
}
