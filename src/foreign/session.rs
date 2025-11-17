use std::sync::Arc;

use async_trait::async_trait;
use serde_bytes::ByteBuf;

use crate::app::config::NetworkConfig;
use crate::core::interface::{NetworkBridge, NetworkError, SecurityProvider};
use crate::core::models::task::{TaskEnvelope, TaskProgressEnvelope, TaskResultEnvelope};

use super::protocol::ProtocolCodec;
use super::transport::Transport;

/// Concrete implementation of the NetworkBridge trait backed by HTTP transport.
pub struct NetworkSession {
    config: NetworkConfig,
    transport: Arc<Transport>,
    codec: Arc<ProtocolCodec>,
    security: Arc<dyn SecurityProvider>,
}

impl NetworkSession {
    pub fn new(
        config: NetworkConfig,
        transport: Arc<Transport>,
        codec: Arc<ProtocolCodec>,
        security: Arc<dyn SecurityProvider>,
    ) -> Self {
        Self {
            config,
            transport,
            codec,
            security,
        }
    }

    fn sign_result(&self, envelope: &mut TaskResultEnvelope) -> Result<(), NetworkError> {
        let canonical = self
            .codec
            .canonicalize_result(envelope)
            .map_err(NetworkError::from)?;
        envelope.signature = ByteBuf::from(self.sign(&canonical)?);
        Ok(())
    }

    fn sign_progress(&self, envelope: &mut TaskProgressEnvelope) -> Result<(), NetworkError> {
        let canonical = self
            .codec
            .canonicalize_progress(envelope)
            .map_err(NetworkError::from)?;
        envelope.signature = ByteBuf::from(self.sign(&canonical)?);
        Ok(())
    }

    fn sign(&self, data: &[u8]) -> Result<Vec<u8>, NetworkError> {
        self.security
            .sign(data)
            .map_err(|err| NetworkError::Protocol(err.to_string()))
    }
}

#[async_trait]
impl NetworkBridge for NetworkSession {
    async fn fetch_tasks(&self, max: usize) -> Result<Vec<TaskEnvelope>, NetworkError> {
        if !self.config.enable_sync {
            return Ok(Vec::new());
        }
        self.transport.rpc_fetch_tasks(max).await
    }

    async fn submit_result(&self, mut result: TaskResultEnvelope) -> Result<(), NetworkError> {
        self.sign_result(&mut result)?;
        self.transport.rpc_submit_result(result).await
    }

    async fn send_progress(&self, mut progress: TaskProgressEnvelope) -> Result<(), NetworkError> {
        self.sign_progress(&mut progress)?;
        self.transport.rpc_send_progress(progress).await
    }

    async fn heartbeat(&self) -> Result<(), NetworkError> {
        if !self.config.enable_sync {
            return Ok(());
        }
        self.transport.rpc_heartbeat().await
    }
}
