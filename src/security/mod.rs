use std::sync::Arc;

use crate::app::config::SecurityConfig;
use crate::core::interface::{CryptoError, IntegrityChecker, SecurityProvider};

pub mod crypto;
pub mod integrity;
pub mod key_mgmt;

use crypto::HostSecurityProvider;

type SecurityProviders = (Arc<dyn SecurityProvider>, Arc<dyn IntegrityChecker>);

/// Constructs the concrete security providers requested by the config.
pub fn build_security_providers(config: &SecurityConfig) -> Result<SecurityProviders, CryptoError> {
    let (provider, integrity) = HostSecurityProvider::initialize(config)?;
    Ok((Arc::new(provider), Arc::new(integrity)))
}
