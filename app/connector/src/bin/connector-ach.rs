//! ach connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::ach::Ach>::new()
            .run()
            .await,
    );
}
