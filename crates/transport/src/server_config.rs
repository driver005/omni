use std::net::SocketAddr;

use errors::AppError;
use settings::ServerSettings;

use crate::{HttpServer, TlsConfig};

const DEFAULT_MAX_BODY_BYTES: usize = 8 * 1024 * 1024;

/// Immutable HTTP server configuration.
///
/// Construct it with [`ServerConfig::new`] or [`ServerConfig::from_settings`], chain the fluent
/// mutators, then call [`ServerConfig::build`] to get an [`HttpServer`].
#[derive(Debug, Clone)]
pub struct ServerConfig {
    bind: SocketAddr,
    tls: Option<TlsConfig>,
    max_body_bytes: usize,
}

impl ServerConfig {
    /// Creates a configuration bound to `0.0.0.0:8080` with an 8 MiB body limit and no TLS.
    #[must_use]
    pub fn new() -> Self {
        Self {
            bind: SocketAddr::from(([0, 0, 0, 0], 8080)),
            tls: None,
            max_body_bytes: DEFAULT_MAX_BODY_BYTES,
        }
    }

    /// Builder-style alias for [`ServerConfig::new`].
    #[must_use]
    pub fn builder() -> Self {
        Self::new()
    }

    /// Builds a configuration from workspace settings.
    ///
    /// TLS is enabled only when both `cert_path` and `key_path` are non-empty.
    pub fn from_settings(settings: &ServerSettings) -> Result<Self, AppError> {
        let bind = settings.bind.parse::<SocketAddr>().map_err(|error| {
            AppError::Configuration(format!("invalid bind address {}: {error}", settings.bind))
        })?;
        let tls = match (settings.cert_path.is_empty(), settings.key_path.is_empty()) {
            (true, true) => None,
            (false, false) => Some(TlsConfig::new(&settings.cert_path, &settings.key_path)),
            _ => {
                return Err(AppError::Configuration(
                    "cert_path and key_path must both be set or both be empty".to_owned(),
                ));
            }
        };
        Ok(Self {
            bind,
            tls,
            max_body_bytes: settings.max_body_bytes,
        })
    }

    /// Sets the bind address.
    #[must_use]
    pub fn bind(mut self, address: SocketAddr) -> Self {
        self.bind = address;
        self
    }

    /// Enables TLS with the given certificate and key.
    #[must_use]
    pub fn with_tls(mut self, tls: TlsConfig) -> Self {
        self.tls = Some(tls);
        self
    }

    /// Disables TLS.
    #[must_use]
    pub fn without_tls(mut self) -> Self {
        self.tls = None;
        self
    }

    /// Sets the maximum accepted request body size in bytes.
    #[must_use]
    pub fn max_body_bytes(mut self, bytes: usize) -> Self {
        self.max_body_bytes = bytes;
        self
    }

    /// Configured bind address.
    #[must_use]
    pub fn bind_addr(&self) -> SocketAddr {
        self.bind
    }

    /// Configured TLS material, when TLS is enabled.
    #[must_use]
    pub fn tls(&self) -> Option<&TlsConfig> {
        self.tls.as_ref()
    }

    /// Configured maximum request body size.
    #[must_use]
    pub fn max_body_size(&self) -> usize {
        self.max_body_bytes
    }

    /// Converts the configuration into a server.
    #[must_use]
    pub fn build(self) -> HttpServer {
        HttpServer::from_config(self)
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self::new()
    }
}
