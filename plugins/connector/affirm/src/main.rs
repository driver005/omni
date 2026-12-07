mod affirm_settings;
mod affirm_settings_builder;
mod affirm_settings_loader;
mod app_config_file;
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
    std::process::exit(worker::AffirmWorker.run().await);
}
