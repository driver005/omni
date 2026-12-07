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
mod worldpay_settings;
mod worldpay_settings_builder;
mod worldpay_settings_loader;

#[tokio::main]
async fn main() {
    std::process::exit(worker::WorldpayWorker.run().await);
}
