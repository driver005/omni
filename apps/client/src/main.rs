//! `client` binary.

use client::{Client, ClientConfig};

#[tokio::main]
async fn main() {
    if let Err(error) = Client::new(ClientConfig::from_env()).run().await {
        eprintln!("client failed: {error}");
        std::process::exit(1);
    }
}
