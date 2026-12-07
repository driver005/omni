//! checkout connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::checkout::Checkout>::new()
            .run()
            .await,
    );
}
