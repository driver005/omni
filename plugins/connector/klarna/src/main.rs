mod app_config_file;
mod config;
mod klarna_settings;
mod klarna_settings_builder;
mod klarna_settings_loader;
mod result_encryptor;
mod result_mapper;
mod session_responder;
mod task_dispatcher;
mod task_failure;
mod task_operation;
mod worker;
mod worker_context;
mod worker_identity;

#[tokio::main]
async fn main() {
    std::process::exit(worker::KlarnaWorker.run().await);
}
