mod result_encryptor;
mod session_responder;
mod worker;
mod worker_identity;

#[tokio::main]
async fn main() {
    std::process::exit(worker::Worker.run().await);
}
