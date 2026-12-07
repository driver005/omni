//! affirm connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::affirm::Affirm>::new()
            .run()
            .await,
    );
}
