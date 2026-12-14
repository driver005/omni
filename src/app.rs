use std::net::SocketAddr;

use tokio::net::TcpListener;

use std::sync::Arc;

use crate::ai::Analyst;
use crate::api;
use crate::config::Config;
use crate::db;
use crate::error::AppError;
use crate::scrape::ScrapeClient;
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
    db::repo::Repo::new(&connect)
        .seed_shopify_stores(config.sources().shopify_stores())
        .await?;
    let scraper = Arc::new(ScrapeClient::new(&config)?);
    let analyst: Arc<dyn crate::ai::PriceAnalyst> = Arc::new(Analyst::from_config(config.ai()));
    let state = AppState::new(connect, config, scraper, analyst);
    tokio::spawn(crate::jobs::Scheduler::new(state.clone()).run());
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
