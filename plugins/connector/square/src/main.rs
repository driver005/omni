mod app_config_file;
mod config;
mod result_encryptor;
mod result_mapper;
mod session_responder;
mod square_settings;
mod square_settings_builder;
mod square_settings_loader;
mod task_dispatcher;
mod task_failure;
mod task_operation;
mod worker;
mod worker_context;
mod worker_identity;

#[tokio::main]
async fn main() {
    std::process::exit(worker::SquareWorker.run().await);
}
