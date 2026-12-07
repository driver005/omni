mod payment_client;
mod payment_config;
mod workflow_definition;

#[tokio::main]
async fn main() {
    std::process::exit(
        payment_client::PaymentClient::new(payment_config::PaymentConfig::from_env())
            .run()
            .await,
    );
}
