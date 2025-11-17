use std::sync::Arc;
use std::time::Duration;

use reqwest::{Client, Method, StatusCode};
use tokio::time::sleep;

use crate::app::config::NetworkConfig;
use crate::core::interface::NetworkError;

/// Low-level HTTP client with retry/backoff policies.
pub struct HttpClient {
    client: Client,
    base_url: String,
    request_timeout: Duration,
    retry_backoff: Duration,
    max_backoff: Duration,
}

impl HttpClient {
    pub fn new(config: &NetworkConfig) -> Result<Arc<Self>, NetworkError> {
        let client = Client::builder()
            .build()
            .map_err(|err| NetworkError::Transport(err.to_string()))?;
        Ok(Arc::new(Self {
            client,
            base_url: config.server_url.clone(),
            request_timeout: Duration::from_secs(config.request_timeout_sec),
            retry_backoff: Duration::from_millis(config.retry_backoff_ms),
            max_backoff: Duration::from_millis(config.max_backoff_ms),
        }))
    }

    pub async fn send_request(
        &self,
        method: Method,
        path: &str,
        body: Option<Vec<u8>>,
    ) -> Result<Vec<u8>, NetworkError> {
        let mut backoff = self.retry_backoff;
        loop {
            let url = format!(
                "{}/{}",
                self.base_url.trim_end_matches('/'),
                path.trim_start_matches('/')
            );
            let mut req = self
                .client
                .request(method.clone(), &url)
                .timeout(self.request_timeout);
            if let Some(payload) = body.clone() {
                req = req.body(payload);
            }
            let response = req.send().await;
            match response {
                Ok(resp) => {
                    let status = resp.status();
                    if status.is_success() {
                        let bytes = resp
                            .bytes()
                            .await
                            .map_err(|err| NetworkError::Transport(err.to_string()))?;
                        return Ok(bytes.to_vec());
                    }
                    if status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS {
                        self.wait_and_backoff(&mut backoff).await;
                        continue;
                    }
                    return Err(NetworkError::Protocol(format!(
                        "server returned status {}",
                        status
                    )));
                }
                Err(err) => {
                    if err.is_timeout() {
                        self.wait_and_backoff(&mut backoff).await;
                        continue;
                    }
                    if err.is_connect() {
                        self.wait_and_backoff(&mut backoff).await;
                        continue;
                    }
                    return Err(NetworkError::Transport(err.to_string()));
                }
            }
        }
    }

    async fn wait_and_backoff(&self, backoff: &mut Duration) {
        sleep(*backoff).await;
        *backoff = (*backoff * 2).min(self.max_backoff);
    }
}
