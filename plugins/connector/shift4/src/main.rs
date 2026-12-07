mod app_config_file;
mod config;
mod result_encryptor;
mod result_mapper;
mod session_responder;
mod shift4_settings;
mod shift4_settings_builder;
mod shift4_settings_loader;
mod task_dispatcher;
mod task_failure;
mod task_operation;
mod worker;
mod worker_context;
mod worker_identity;

#[tokio::main]
async fn main() {
    std::process::exit(worker::Shift4Worker.run().await);
}
