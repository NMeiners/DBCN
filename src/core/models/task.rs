use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_bytes::ByteBuf;

mod serde_base64 {
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine;
    use serde::{Deserialize, Deserializer, Serializer};
    use serde_bytes::ByteBuf;

    pub fn serialize<S>(bytes: &ByteBuf, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if serializer.is_human_readable() {
            let encoded = STANDARD.encode(bytes.as_ref());
            serializer.serialize_str(&encoded)
        } else {
            serializer.serialize_bytes(bytes.as_ref())
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<ByteBuf, D::Error>
    where
        D: Deserializer<'de>,
    {
        if deserializer.is_human_readable() {
            let encoded = String::deserialize(deserializer)?;
            let decoded = STANDARD
                .decode(encoded.as_bytes())
                .map_err(serde::de::Error::custom)?;
            Ok(ByteBuf::from(decoded))
        } else {
            ByteBuf::deserialize(deserializer)
        }
    }

    pub mod option {
        use super::*;
        use serde::Serializer;

        pub fn serialize<S>(value: &Option<ByteBuf>, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            match value {
                Some(bytes) => serializer.serialize_some(&Wrapper(bytes)),
                None => serializer.serialize_none(),
            }
        }

        struct Wrapper<'a>(&'a ByteBuf);

        impl<'a> serde::Serialize for Wrapper<'a> {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                super::serialize(self.0, serializer)
            }
        }

        pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<ByteBuf>, D::Error>
        where
            D: Deserializer<'de>,
        {
            if deserializer.is_human_readable() {
                let encoded = Option::<String>::deserialize(deserializer)?;
                encoded
                    .map(|value| {
                        STANDARD
                            .decode(value.as_bytes())
                            .map(ByteBuf::from)
                            .map_err(serde::de::Error::custom)
                    })
                    .transpose()
            } else {
                Option::<ByteBuf>::deserialize(deserializer)
            }
        }
    }
}

use super::resource::ResourceSnapshot;

/// Canonical task identifier type.
pub type TaskId = String;

/// Logical task categories provided by the server.
pub type TaskKind = String;

/// Lifecycle states recognized by the daemon scheduler.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum TaskState {
    Pending,
    Ready,
    Running,
    Checkpointed,
    Succeeded,
    Failed,
    Aborted,
}

/// Priority tiers that influence scheduler ordering.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub enum TaskPriority {
    Low,
    Normal,
    High,
}

/// Metadata describing what the task is and how it should run.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaskMetadata {
    pub task_id: TaskId,
    pub kind: TaskKind,
    pub priority: TaskPriority,
    pub required_template: String,
    pub labels: Vec<String>,
    pub estimated_work_units: u64,
    pub max_run_time_sec: Option<u64>,
}

impl TaskMetadata {
    /// Returns a concise label for logging.
    pub fn short_label(&self) -> String {
        format!("{}:{}", self.kind, self.task_id)
    }
}

/// Resource request declared by the server for a task.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResourceRequest {
    pub cpu_cores: f32,
    pub memory_bytes: u64,
    pub io_bytes_per_sec: Option<u64>,
    pub wants_gpu: bool,
}

impl ResourceRequest {
    pub fn normalized_cpu(&self) -> f32 {
        self.cpu_cores.max(0.0)
    }
}

/// In-memory representation of a task within the daemon.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaskRecord {
    pub metadata: TaskMetadata,
    pub resource_request: ResourceRequest,
    pub state: TaskState,
    pub work_units_completed: u64,
    pub retries: u32,
    pub last_checkpoint_seq: Option<u64>,
    pub in_critical_section: bool,
}

impl TaskRecord {
    /// Construct a newly admitted task.
    pub fn new(metadata: TaskMetadata, resource_request: ResourceRequest) -> Self {
        Self {
            metadata,
            resource_request,
            state: TaskState::Pending,
            work_units_completed: 0,
            retries: 0,
            last_checkpoint_seq: None,
            in_critical_section: false,
        }
    }

    /// Update task state, guarding against redundant transitions.
    pub fn transition(&mut self, new_state: TaskState) {
        self.state = new_state;
    }

    /// Record work-unit progress, ensuring monotonicity.
    pub fn add_work_units(&mut self, delta: u64) {
        self.work_units_completed = self.work_units_completed.saturating_add(delta);
    }
}

/// Convenience alias that mirrors the spec’s Task terminology.
pub type Task = TaskRecord;

/// Execution output captured after a task completes.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct TaskResult {
    pub result_payload: Option<Vec<u8>>,
    pub exit_code: Option<i32>,
    pub error_message: Option<String>,
    pub stdout: Option<Vec<u8>>,
    pub stderr: Option<Vec<u8>>,
    pub final_hash: Vec<u8>,
}

/// Wire object describing a task fetched from the server.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaskEnvelope {
    pub id: TaskId,
    pub metadata: TaskMetadata,
    pub resource_request: ResourceRequest,
    #[serde(with = "serde_base64")]
    pub payload_bytes: ByteBuf,
    #[serde(with = "serde_base64")]
    pub payload_hash: ByteBuf,
    #[serde(with = "serde_base64")]
    pub signature: ByteBuf,
}

/// Wire object representing a final task result submission.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaskResultEnvelope {
    pub task_id: TaskId,
    #[serde(with = "serde_base64::option")]
    pub result_payload: Option<ByteBuf>,
    pub exit_code: Option<i32>,
    pub error_message: Option<String>,
    #[serde(with = "serde_base64::option")]
    pub stdout: Option<ByteBuf>,
    #[serde(with = "serde_base64::option")]
    pub stderr: Option<ByteBuf>,
    #[serde(with = "serde_base64")]
    pub final_hash: ByteBuf,
    #[serde(with = "serde_base64")]
    pub signature: ByteBuf,
}

/// Wire object for periodic progress updates.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaskProgressEnvelope {
    pub task_id: TaskId,
    pub state: TaskState,
    pub work_units_completed: u64,
    pub estimated_work_units_total: u64,
    #[serde(with = "serde_base64")]
    pub incremental_hash: ByteBuf,
    #[serde(with = "serde_base64::option")]
    pub checkpoint_digest: Option<ByteBuf>,
    pub resource_snapshot: ResourceSnapshot,
    pub timestamp_utc: i64,
    #[serde(with = "serde_base64")]
    pub signature: ByteBuf,
}

/// Runtime container specification derived from metadata and config.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContainerSpec {
    pub task_id: TaskId,
    pub image_ref: String,
    pub cpu_limit_cores: f32,
    pub memory_limit_bytes: u64,
    pub io_limit_bytes_per_sec: Option<u64>,
    pub env: HashMap<String, String>,
    pub working_dir: String,
    pub mounts: Vec<VolumeMount>,
    pub enable_networking: bool,
    pub enable_gpu: bool,
    pub sandbox_enforce: bool,
}

/// Host filesystem mount descriptor for a container instance.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VolumeMount {
    pub host_path: String,
    pub container_path: String,
    pub read_only: bool,
}

/// Container execution outcome exposed by ContainerManager.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContainerExitStatus {
    pub exit_code: Option<i32>,
    pub signaled: bool,
    pub message: Option<String>,
}

/// Checkpoint summary metadata persisted alongside checkpoint data.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CheckpointRecord {
    pub task_id: TaskId,
    pub sequence: u64,
    pub created_at: DateTime<Utc>,
    pub digest: Vec<u8>,
    pub work_units_completed: u64,
}
