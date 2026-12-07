use std::net::SocketAddr;
use std::sync::Arc;

use errors::AppError;
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::graceful::GracefulShutdown;
use hyper_util::service::TowerToHyperService;
use routing::Router;
use settings::ServerSettings;
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio_rustls::TlsAcceptor;

use crate::body_limit_service::BodyLimitService;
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

    /// Binds the listener and spawns the accept loop.
    pub async fn start(self, router: Router) -> Result<ServerHandle, AppError> {
        let listener = TcpListener::bind(self.config.bind_addr())
            .await
            .map_err(|error| {
                AppError::Configuration(format!(
                    "failed to bind {}: {error}",
                    self.config.bind_addr()
                ))
            })?;
        let local_addr = listener.local_addr().map_err(|error| {
            AppError::internal(format!("failed to read bound address: {error}"))
        })?;
        let acceptor = match self.config.tls() {
            Some(tls) => Some(TlsAcceptor::from(Arc::new(tls.load()?))),
            None => None,
        };
        let max_body_bytes = self.config.max_body_size();
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let task = tokio::spawn(async move {
            Self::run(listener, router, acceptor, max_body_bytes, shutdown_rx).await
        });
        Ok(ServerHandle::new(local_addr, shutdown_tx, task))
    }

    /// Starts the server and runs until `Ctrl-C`.
    pub async fn serve(self, router: Router) -> Result<(), AppError> {
        let handle = self.start(router).await?;
        let signal = tokio::signal::ctrl_c().await;
        handle.shutdown().await?;
        signal.map_err(|error| AppError::internal(format!("failed to listen for Ctrl-C: {error}")))
    }

    /// Accept loop. TLS connections use HTTP/2 only; plain connections use HTTP/1.
    async fn run(
        listener: TcpListener,
        router: Router,
        acceptor: Option<TlsAcceptor>,
        max_body_bytes: usize,
        mut shutdown: watch::Receiver<bool>,
    ) -> Result<(), AppError> {
        let router = Arc::new(router);
        let graceful = GracefulShutdown::new();

        loop {
            tokio::select! {
                changed = shutdown.changed() => {
                    if changed.is_err() || *shutdown.borrow() {
                        break;
                    }
                }
                accepted = listener.accept() => {
                    let (stream, _) = accepted
                        .map_err(|error| AppError::internal(format!("accept failed: {error}")))?;
                    let service = TowerToHyperService::new(BodyLimitService::new(
                        Arc::clone(&router),
                        max_body_bytes,
                    ));
                    let watcher = graceful.watcher();
                    if let Some(acceptor) = acceptor.as_ref() {
                        let acceptor = acceptor.clone();
                        tokio::spawn(async move {
                            match acceptor.accept(stream).await {
                                Ok(stream) => {
                                    let builder =
                                        hyper::server::conn::http2::Builder::new(TokioExecutor::new());
                                    let connection = builder.serve_connection(TokioIo::new(stream), service);
                                    let _ = watcher.watch(connection).await;
                                }
                                Err(error) => {
                                    tracing::debug!(%error, "TLS handshake failed");
                                }
                            }
                        });
                    } else {
                        tokio::spawn(async move {
                            let builder = hyper::server::conn::http1::Builder::new();
                            let connection = builder.serve_connection(TokioIo::new(stream), service);
                            let _ = watcher.watch(connection).await;
                        });
                    }
                }
            }
        }

        graceful.shutdown().await;
        Ok(())
    }
}

impl Default for HttpServer {
    fn default() -> Self {
        Self::builder()
    }
}
