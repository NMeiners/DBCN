use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;

use crate::core::interface::NetworkError;
use crate::core::models::task::{TaskEnvelope, TaskProgressEnvelope, TaskResultEnvelope};

use super::net::HttpClient;
use super::protocol::ProtocolCodec;

/// High-level RPC wrapper implemented on top of the HTTP client.
pub struct Transport {
    client: Arc<HttpClient>,
    codec: Arc<ProtocolCodec>,
}

impl Transport {
    pub fn new(client: Arc<HttpClient>, codec: Arc<ProtocolCodec>) -> Self {
        Self { client, codec }
    }

    pub fn codec(&self) -> Arc<ProtocolCodec> {
        Arc::clone(&self.codec)
    }

    pub async fn rpc_fetch_tasks(&self, max: usize) -> Result<Vec<TaskEnvelope>, NetworkError> {
        #[derive(Serialize)]
        struct FetchRequest {
            max: usize,
        }
        let payload = serde_json::to_vec(&FetchRequest { max })
            .map_err(|err| NetworkError::Protocol(err.to_string()))?;
        let bytes = self
            .client
            .send_request(Method::POST, "/v1/tasks/fetch", Some(payload))
            .await?;
        self.codec
            .deserialize_tasks(&bytes)
            .map_err(NetworkError::from)
    }

    pub async fn rpc_submit_result(&self, result: TaskResultEnvelope) -> Result<(), NetworkError> {
        let payload = self
            .codec
            .serialize_result(&result)
            .map_err(NetworkError::from)?;
        self.client
            .send_request(Method::POST, "/v1/tasks/result", Some(payload))
            .await?
            .into_iter()
            .for_each(drop);
        Ok(())
    }

    pub async fn rpc_send_progress(
        &self,
        progress: TaskProgressEnvelope,
    ) -> Result<(), NetworkError> {
        let payload = self
            .codec
            .serialize_progress(&progress)
            .map_err(NetworkError::from)?;
        self.client
            .send_request(Method::POST, "/v1/tasks/progress", Some(payload))
            .await?
            .into_iter()
            .for_each(drop);
        Ok(())
    }

    pub async fn rpc_heartbeat(&self) -> Result<(), NetworkError> {
        self.client
            .send_request(Method::POST, "/v1/heartbeat", None)
            .await?
            .into_iter()
            .for_each(drop);
        Ok(())
    }
}
