use std::net::SocketAddr;

use errors::AppError;
use tokio::task::JoinHandle;

/// Live server handle returned by [`crate::HttpServer::start`].
pub struct ServerHandle {
    local_addr: SocketAddr,
    handle: axum_server::Handle<SocketAddr>,
    task: Option<JoinHandle<Result<(), AppError>>>,
}

impl ServerHandle {
    /// Creates a handle around the bound address, the axum-server control handle and the serving
    /// task.
    pub(crate) fn new(
        local_addr: SocketAddr,
        handle: axum_server::Handle<SocketAddr>,
        task: JoinHandle<Result<(), AppError>>,
    ) -> Self {
        Self {
            local_addr,
            handle,
            task: Some(task),
        }
    }

    /// Address the listener is bound to. Useful when the caller binds port `0`.
    #[must_use]
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    /// Stops accepting connections, drains in-flight requests and waits for the serving task.
    pub async fn shutdown(mut self) -> Result<(), AppError> {
        self.handle.graceful_shutdown(None);
        match self.task.take() {
            Some(task) => match task.await {
                Ok(result) => result,
                Err(error) => Err(AppError::internal(format!("server task failed: {error}"))),
            },
            None => Ok(()),
        }
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        self.handle.shutdown();
    }
}
