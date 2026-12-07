//! worldpay connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::worldpay::Worldpay>::new()
            .run()
            .await,
    );
}
