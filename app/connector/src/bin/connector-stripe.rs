//! stripe connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::stripe::Stripe>::new()
            .run()
            .await,
    );
}
