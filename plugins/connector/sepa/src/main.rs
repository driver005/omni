mod app_config_file;
mod config;
mod result_encryptor;
mod result_mapper;
mod sepa_settings;
mod sepa_settings_builder;
mod sepa_settings_loader;
mod session_responder;
mod task_dispatcher;
mod task_failure;
mod task_operation;
mod worker;
mod worker_context;
mod worker_identity;

#[tokio::main]
async fn main() {
    std::process::exit(worker::SepaWorker.run().await);
}
