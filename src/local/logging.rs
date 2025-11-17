use std::path::PathBuf;
use std::sync::Arc;

use tokio::fs::{self, OpenOptions};
use tokio::io::AsyncWriteExt;
use tokio::sync::Mutex;

/// Simple asynchronous file-backed log sink used for persistent audit logging.
pub struct LogSink {
    path: PathBuf,
    file: Mutex<Option<tokio::fs::File>>,
}

impl LogSink {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            file: Mutex::new(None),
        }
    }

    async fn ensure_file(&self) -> Result<(), std::io::Error> {
        let mut guard = self.file.lock().await;
        if guard.is_none() {
            if let Some(parent) = self.path.parent() {
                fs::create_dir_all(parent).await?;
            }
            let file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)
                .await?;
            *guard = Some(file);
        }
        Ok(())
    }

    pub async fn write_entry(&self, entry: &str) {
        if self.ensure_file().await.is_err() {
            return;
        }
        if let Some(file) = self.file.lock().await.as_mut() {
            if let Err(err) = file.write_all(format!("{}\n", entry).as_bytes()).await {
                log::warn!("failed to write log sink entry: {err}");
            }
        }
    }
}

pub type SharedLogSink = Arc<LogSink>;
