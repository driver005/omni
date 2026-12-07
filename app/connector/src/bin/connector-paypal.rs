//! paypal connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::paypal::PayPal>::new()
            .run()
            .await,
    );
}
