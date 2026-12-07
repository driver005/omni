mod app;
mod merchant_webhook_adapter;

#[tokio::main]
async fn main() {
    std::process::exit(app::Server.run().await);
}
