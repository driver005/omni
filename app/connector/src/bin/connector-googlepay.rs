//! googlepay connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::googlepay::GooglePay>::new()
            .run()
            .await,
    );
}
