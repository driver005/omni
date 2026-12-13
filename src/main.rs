//! Entry point: `kleinanzeigen` serves the API, the htmx UI and the crawl scheduler.

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,sqlx=warn")),
        )
        .init();
    if let Err(error) = kleinanzeigen::app::run().await {
        eprintln!("kleinanzeigen failed: {error}");
        std::process::exit(1);
    }
}
