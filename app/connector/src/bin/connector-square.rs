//! square connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::square::Square>::new()
            .run()
            .await,
    );
}
