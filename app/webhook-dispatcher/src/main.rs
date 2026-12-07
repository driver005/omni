//! Merchant webhook relay: drains the outbox and delivers signed events.

mod app;
mod attempt_record;
mod delivery_record;
mod dispatcher_config;
mod endpoint;
mod merchant_webhook_relay;
mod resolved_endpoint;

#[tokio::main]
async fn main() {
    std::process::exit(app::RelayApp::new().run().await);
}
