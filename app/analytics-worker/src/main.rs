//! Analytics replica: daily lifecycle counters per merchant.

mod analytics_config;
mod app;
mod rollup_store;

#[tokio::main]
async fn main() {
    std::process::exit(app::AnalyticsApp::new().run().await);
}
