use std::path::PathBuf;

use dbcn::app::{bootstrap, signals};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();
    let config_path = std::env::var("DBCN_CONFIG").unwrap_or_else(|_| "config/host.json".into());
    let path = PathBuf::from(config_path);
    let app = bootstrap::bootstrap(&path).await?;
    signals::install_signal_handlers(app.shutdown_token());
    app.run().await?;
    Ok(())
}
