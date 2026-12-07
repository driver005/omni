//! braintree connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::braintree::Braintree>::new()
            .run()
            .await,
    );
}
