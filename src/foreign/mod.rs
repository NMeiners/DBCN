use std::sync::Arc;

use crate::app::config::{NetworkConfig, ProtocolFormatKind};
use crate::core::interface::{NetworkBridge, NetworkError, SecurityProvider};

pub mod api;
pub mod net;
pub mod protocol;
pub mod session;
pub mod transport;

use net::HttpClient;
use protocol::{ProtocolCodec, ProtocolFormat};
use session::NetworkSession;
use transport::Transport;

/// Builds the full networking stack (client + transport + session).
pub fn build_network_bridge(
    config: &NetworkConfig,
    security: Arc<dyn SecurityProvider>,
) -> Result<Arc<dyn NetworkBridge>, NetworkError> {
    let client = HttpClient::new(config)?;
    let format = match config.protocol_format {
        ProtocolFormatKind::Json => ProtocolFormat::Json,
        ProtocolFormatKind::Cbor => ProtocolFormat::Cbor,
    };
    let codec = ProtocolCodec::new(format);
    let transport = Arc::new(Transport::new(Arc::clone(&client), Arc::clone(&codec)));
    let session = NetworkSession::new(config.clone(), transport, codec, security);
    Ok(Arc::new(session))
}
