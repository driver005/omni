use errors::AppError;

use crate::Router;

/// Pluggable transport backend that serves a frozen [`Router`].
#[async_trait::async_trait]
pub trait RouterBackend: Send + Sync {
    /// Serves `router` on `listener` until the listener fails or the process stops.
    async fn serve(self, router: Router, listener: tokio::net::TcpListener)
    -> Result<(), AppError>;
}
