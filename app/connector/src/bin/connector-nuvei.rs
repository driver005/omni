//! nuvei connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::nuvei::Nuvei>::new()
            .run()
            .await,
    );
}
