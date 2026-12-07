mod app_config_file;
mod config;
mod nuvei_settings;
mod nuvei_settings_builder;
mod nuvei_settings_loader;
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
    std::process::exit(worker::NuveiWorker.run().await);
}
