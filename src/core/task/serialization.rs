use crate::core::models::task::TaskRecord;

#[derive(Debug, thiserror::Error)]
pub enum TaskSerializationError {
    #[error("serialization failed: {0}")]
    Serialize(String),
    #[error("deserialization failed: {0}")]
    Deserialize(String),
}

pub fn serialize_task(record: &TaskRecord) -> Result<Vec<u8>, TaskSerializationError> {
    bincode::serialize(record).map_err(|err| TaskSerializationError::Serialize(err.to_string()))
}

pub fn deserialize_task(bytes: &[u8]) -> Result<TaskRecord, TaskSerializationError> {
    bincode::deserialize(bytes).map_err(|err| TaskSerializationError::Deserialize(err.to_string()))
}
