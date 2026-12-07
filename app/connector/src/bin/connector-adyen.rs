//! Adyen connector worker.
//!
//! Claims only `adyen.*` tasks, decrypts them with its own Signal identity, and posts signed
//! results. The provider is fixed at compile time.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::adyen::Adyen>::new()
            .run()
            .await,
    );
}
