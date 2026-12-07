//! authorize-net connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::authorize_net::AuthorizeNet>::new()
            .run()
            .await,
    );
}
