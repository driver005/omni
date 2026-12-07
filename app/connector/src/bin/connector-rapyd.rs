//! rapyd connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::rapyd::Rapyd>::new()
            .run()
            .await,
    );
}
