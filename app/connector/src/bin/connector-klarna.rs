//! klarna connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::klarna::Klarna>::new()
            .run()
            .await,
    );
}
