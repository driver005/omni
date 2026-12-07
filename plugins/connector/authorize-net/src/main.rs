mod app_config_file;
mod authorize_net_settings;
mod authorize_net_settings_builder;
mod authorize_net_settings_loader;
mod config;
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
    std::process::exit(worker::AuthorizeNetWorker.run().await);
}
