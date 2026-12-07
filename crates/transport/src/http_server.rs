use std::net::SocketAddr;
use std::sync::Arc;

use axum_server::tls_rustls::RustlsConfig;
use errors::AppError;
use routing::{AxumBackend, Router};
use settings::ServerSettings;
use tower_http::limit::RequestBodyLimitLayer;

use crate::{ServerConfig, ServerHandle, TlsConfig};

/// HTTP server builder and runner.
///
/// ```
/// # async fn build() -> Result<(), errors::AppError> {
/// let router = routing::RouteTableBuilder::new()
///     .add(
///         routing::Method::Get,
///         "/health",
///         std::sync::Arc::new(routing::HealthHandler::new()),
///     )
///     .freeze();
/// let handle = transport::HttpServer::builder()
///     .bind(std::net::SocketAddr::from(([127, 0, 0, 1], 0)))
///     .start(router)
///     .await?;
/// handle.shutdown().await?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct HttpServer {
    config: ServerConfig,
}

impl HttpServer {
    /// Starts an unconfigured builder.
    #[must_use]
    pub fn builder() -> Self {
        Self::from_config(ServerConfig::new())
    }

    /// Wraps an existing configuration.
    #[must_use]
    pub fn from_config(config: ServerConfig) -> Self {
        Self { config }
    }

    /// Builds a server from workspace settings.
    pub fn from_settings(settings: &ServerSettings) -> Result<Self, AppError> {
        Ok(Self::from_config(ServerConfig::from_settings(settings)?))
    }

    /// Sets the bind address.
    #[must_use]
    pub fn bind(mut self, address: SocketAddr) -> Self {
        self.config = self.config.bind(address);
        self
    }

    /// Enables TLS.
    #[must_use]
    pub fn with_tls(mut self, tls: TlsConfig) -> Self {
        self.config = self.config.with_tls(tls);
        self
    }

    /// Disables TLS.
    #[must_use]
    pub fn without_tls(mut self) -> Self {
        self.config = self.config.without_tls();
        self
    }

    /// Sets the maximum accepted request body size.
    #[must_use]
    pub fn max_body_bytes(mut self, bytes: usize) -> Self {
        self.config = self.config.max_body_bytes(bytes);
        self
    }

    /// Current configuration.
    #[must_use]
    pub fn config(&self) -> &ServerConfig {
        &self.config
    }

    /// Binds the listener and starts serving in the background.
    ///
    /// Plain configurations serve HTTP/1 only. TLS configurations advertise HTTP/2 through ALPN
    /// and serve HTTP/2 only.
    pub async fn start(self, router: Router) -> Result<ServerHandle, AppError> {
        let max_body_bytes = self.config.max_body_size();
        let app = AxumBackend::to_axum(&router).layer(RequestBodyLimitLayer::new(max_body_bytes));
        let app = AxumBackend::with_body_limit_envelope(app, max_body_bytes);
        let address = self.config.bind_addr();
        let handle: axum_server::Handle<SocketAddr> = axum_server::Handle::new();
        let task = match self.config.tls() {
            Some(tls) => {
                let tls = RustlsConfig::from_config(Arc::new(tls.load()?));
                let server = axum_server::bind_rustls(address, tls)
                    .http2_only()
                    .handle(handle.clone());
                tokio::spawn(async move {
                    server
                        .serve(app.into_make_service())
                        .await
                        .map_err(|error| AppError::internal(format!("server failed: {error}")))
                })
            }
            None => {
                let server = axum_server::bind(address)
                    .http1_only()
                    .handle(handle.clone());
                tokio::spawn(async move {
                    server
                        .serve(app.into_make_service())
                        .await
                        .map_err(|error| AppError::internal(format!("server failed: {error}")))
                })
            }
        };
        let Some(local_addr) = handle.listening().await else {
            return match task.await {
                Ok(Err(error)) => Err(error),
                _ => Err(AppError::Configuration(format!("failed to bind {address}"))),
            };
        };
        Ok(ServerHandle::new(local_addr, handle, task))
    }

    /// Starts the server and runs until `Ctrl-C`.
    pub async fn serve(self, router: Router) -> Result<(), AppError> {
        let handle = self.start(router).await?;
        let signal = tokio::signal::ctrl_c().await;
        handle.shutdown().await?;
        signal.map_err(|error| AppError::internal(format!("failed to listen for Ctrl-C: {error}")))
    }
}

impl Default for HttpServer {
    fn default() -> Self {
        Self::builder()
    }
}
