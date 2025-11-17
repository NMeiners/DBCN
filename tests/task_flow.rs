use std::sync::Arc;

use dbcn::app::config::ResourceConfig;
use dbcn::core::interface::SecurityProvider;
use dbcn::core::models::task::{ResourceRequest, TaskEnvelope, TaskMetadata, TaskPriority};
use dbcn::core::task::metadata::TaskAdmission;
use dbcn::core::task::TaskManager;
use dbcn::test_support::{MockIntegrityChecker, MockSecurityProvider};
use serde_bytes::ByteBuf;

fn make_envelope() -> TaskEnvelope {
    TaskEnvelope {
        id: "task-1".into(),
        metadata: TaskMetadata {
            task_id: "task-1".into(),
            kind: "unit".into(),
            priority: TaskPriority::Normal,
            required_template: "tmp".into(),
            labels: vec![],
            estimated_work_units: 1,
            max_run_time_sec: None,
        },
        resource_request: ResourceRequest {
            cpu_cores: 1.0,
            memory_bytes: 1024,
            io_bytes_per_sec: None,
            wants_gpu: false,
        },
        payload_bytes: ByteBuf::from(vec![1, 2, 3]),
        payload_hash: ByteBuf::from(vec![1, 2, 3]),
        signature: ByteBuf::from(Vec::new()),
    }
}

#[tokio::test]
async fn task_admission_and_queue_flow() {
    let security = Arc::new(MockSecurityProvider);
    let integrity = Arc::new(MockIntegrityChecker);
    let admission = TaskAdmission::new(
        security.clone(),
        integrity.clone(),
        ResourceConfig::default(),
    );
    let manager = TaskManager::new(admission);
    let mut env = make_envelope();
    let mut canonical = env.clone();
    canonical.signature = ByteBuf::from(Vec::new());
    let bytes = serde_json::to_vec(&canonical).unwrap();
    env.signature = ByteBuf::from(security.sign(&bytes).unwrap());
    manager.admit(env).await.unwrap();
    let ready = manager.dequeue_ready(1).await;
    assert_eq!(ready.len(), 1);
    assert_eq!(ready[0].task().metadata.task_id, "task-1");
}
