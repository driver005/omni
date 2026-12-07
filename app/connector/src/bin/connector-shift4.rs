//! shift4 connector worker.

#[tokio::main]
async fn main() {
    std::process::exit(
        connectors::runtime::Worker::<connectors::providers::shift4::Shift4>::new()
            .run()
            .await,
    );
}
