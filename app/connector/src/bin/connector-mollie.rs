//! mollie connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::mollie::Mollie>::new()
            .run()
            .await,
    );
}
