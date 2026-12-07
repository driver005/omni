//! applepay connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::applepay::ApplePay>::new()
            .run()
            .await,
    );
}
