mod app_config_file;
mod config;
mod result_encryptor;
mod result_mapper;
mod session_responder;
mod stripe_settings;
mod stripe_settings_builder;
mod stripe_settings_loader;
mod task_dispatcher;
mod task_failure;
mod task_operation;
mod worker;
mod worker_context;
mod worker_identity;

#[tokio::main]
async fn main() {
    std::process::exit(worker::StripeWorker.run().await);
}
