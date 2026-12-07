//! sepa connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::sepa::Sepa>::new()
            .run()
            .await,
    );
}
