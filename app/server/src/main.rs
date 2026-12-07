mod app;

#[tokio::main]
async fn main() {
    std::process::exit(app::Server.run().await);
}
