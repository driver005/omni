mod default_rules;
mod result_encryptor;
mod routing_worker;
mod rule_source;
mod session_responder;
mod slot_registry;
mod worker_config;
mod worker_config_builder;
mod worker_identity;

#[tokio::main]
async fn main() {
    std::process::exit(routing_worker::RoutingWorker::run().await);
}
