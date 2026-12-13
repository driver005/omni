use std::net::SocketAddr;

use tokio::net::TcpListener;

use crate::api;
use crate::config::Config;
use crate::db;
use crate::error::AppError;
use crate::state::AppState;
use crate::web;

/// Boots the server and runs until shutdown.
///
/// # Errors
///
/// Returns the first fatal boot or serving error.
pub async fn run() -> Result<(), AppError> {
    let config = Config::from_env()?;
    std::fs::create_dir_all("data")?;
    let connect = db::connect(config.database_url()).await?;
    let state = AppState::new(connect, config);
    let router = api::router(state.clone()).merge(web::router(state.clone()));
    let address: SocketAddr = state
        .config()
        .bind()
        .parse()
        .map_err(|_| AppError::BadRequest("BIND is not a socket address".to_owned()))?;
    let listener = TcpListener::bind(address).await?;
    tracing::info!(%address, "kleinanzeigen bot listening");
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

async fn shutdown() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("shutdown requested");
}
