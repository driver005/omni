use std::collections::BTreeMap;
use std::time::Duration;

use client::{ClientIdentity, HttpTransport, ResultDecryptor, TaskEncryptor};
use contracts::{ConnectorEnvelope, StartWorkflow, TaskView};
use errors::{AppError, ErrorKind};
use payments::{ConfirmPayment, CreatePayment};
use serde_json::json;

use crate::payment_config::PaymentConfig;
use crate::workflow_definition::PaymentWorkflow;

const POLL_INTERVAL: Duration = Duration::from_millis(200);

/// Demo client: seals routing metadata and payment payload, builds a ConnectorEnvelope,
/// starts the routed DAG, and decrypts the connector result.
#[derive(Debug, Clone)]
pub struct PaymentClient {
    config: PaymentConfig,
    transport: HttpTransport,
}

impl PaymentClient {
    /// Builds the client and its HTTP transport.
    #[must_use]
    pub fn new(config: PaymentConfig) -> Self {
        let transport = HttpTransport::new(
            &client::ClientConfig::default().with_engine_url(config.engine_url()),
        );
        Self { config, transport }
    }

    /// Runs the full demo.
    pub async fn run(&self) -> i32 {
        logging::Logging.init("info");
        match self.execute().await {
            Ok(()) => 0,
            Err(error) => {
                eprintln!("payment-client failed: {error}");
                1
            }
        }
    }

    async fn execute(&self) -> Result<(), AppError> {
        let identity = ClientIdentity::generate(self.config.client_key_id())?;
        identity.publish(&self.transport).await?;
        if self.config.operation() == "payout" {
            return self.run_payout(&identity).await;
        }

        let routing = json!({
            "merchant_id": "merchant-demo",
            "amount_minor": self.config.amount_minor(),
            "currency": self.config.currency(),
            "method": "card",
            "country": "US",
        })
        .to_string();
        let payment = json!({
            "idempotency_key": format!("demo-{}", uuid::Uuid::now_v7()),
            "amount_minor": self.config.amount_minor(),
            "currency": self.config.currency(),
            "payment_method_token": "tok_mock",
            "metadata": {},
        })
        .to_string();

        let encryptor = TaskEncryptor;
        let routing_sealed = encryptor
            .seal(
                &self.transport,
                &identity,
                self.config.router_key_id(),
                &routing,
            )
            .await?;
        let stripe_sealed = encryptor
            .seal(
                &self.transport,
                &identity,
                self.config.connector_key_id(),
                &payment,
            )
            .await?;

        let mut connectors = BTreeMap::new();
        connectors.insert(self.config.connector_id().to_owned(), stripe_sealed);
        let envelope =
            ConnectorEnvelope::new(routing_sealed, self.config.router_key_id(), connectors);
        envelope.validate()?;
        let input = envelope.encode()?;

        let definition = PaymentWorkflow::definition(
            self.config.workflow_name(),
            self.config.router_key_id(),
            self.config.connector_key_id(),
            self.config.client_key_id(),
            self.config.connector_id(),
        );
        let _: serde_json::Value = self
            .transport
            .post_json("/v1/workflows", &definition)
            .await?;

        let (execution_id, payment_id) = match self.config.merchant_id() {
            Some(merchant_id) => {
                let (execution, payment) = self.start_through_api(merchant_id, &input).await?;
                (execution, Some(payment))
            }
            None => (self.start_execution(&input).await?, None),
        };
        println!(
            "{}",
            json!({"state": "STARTED", "execution_id": execution_id})
        );

        self.wait_for_completion(&execution_id).await?;
        let provider_reference = self.decrypt_result(&identity, &execution_id).await?;
        if let Some(payment_id) = payment_id.as_deref() {
            self.capture_and_refund(&identity, payment_id, &provider_reference)
                .await?;
        }
        Ok(())
    }

    async fn start_execution(&self, input: &str) -> Result<String, AppError> {
        let started: serde_json::Value = self
            .transport
            .post_json(
                "/v1/workflows/start",
                &StartWorkflow {
                    name: self.config.workflow_name().to_owned(),
                    version: 1,
                    input_ciphertext: input.to_owned(),
                    input_key_id: self.config.router_key_id().to_owned(),
                    recipient_key_id: self.config.router_key_id().to_owned(),
                },
            )
            .await?;
        started["execution_id"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| AppError::internal("start response missing execution_id"))
    }

    async fn start_through_api(
        &self,
        merchant_id: &str,
        input: &str,
    ) -> Result<(String, String), AppError> {
        let merchant_id = uuid::Uuid::parse_str(merchant_id)
            .map_err(|error| AppError::bad_request(error.to_string()))?;
        let idempotency_key = format!("demo-{}", uuid::Uuid::now_v7());
        let created: serde_json::Value = self
            .transport
            .post_json(
                "/v1/payments",
                &CreatePayment::new(
                    merchant_id,
                    idempotency_key,
                    input,
                    self.config.router_key_id(),
                    self.config.client_key_id(),
                    self.config.connector_id(),
                )?,
            )
            .await?;
        let payment_id = created["id"]
            .as_str()
            .ok_or_else(|| AppError::internal("payment response missing id"))?
            .to_owned();
        let payment_uuid = uuid::Uuid::parse_str(&payment_id).map_err(AppError::internal)?;
        let confirmed: serde_json::Value = self
            .transport
            .post_json(
                &format!("/v1/payments/{payment_id}/confirm"),
                &ConfirmPayment::new(payment_uuid, input, self.config.router_key_id())?,
            )
            .await?;
        if let Some(execution) = confirmed["workflow_execution_id"].as_str() {
            return Ok((execution.to_owned(), payment_id));
        }
        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        loop {
            let payment: serde_json::Value = self
                .transport
                .get_json(&format!("/v1/payments/{payment_id}"))
                .await?;
            if let Some(execution) = payment["workflow_execution_id"].as_str() {
                return Ok((execution.to_owned(), payment_id));
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(AppError::internal("payment did not start a workflow"));
            }
            tokio::time::sleep(POLL_INTERVAL).await;
        }
    }

    async fn run_payout(&self, identity: &ClientIdentity) -> Result<(), AppError> {
        let merchant_id = self
            .config
            .merchant_id()
            .ok_or_else(|| AppError::internal("APP_MERCHANT_ID is required for payouts"))?;
        let merchant_uuid = uuid::Uuid::parse_str(merchant_id).map_err(AppError::internal)?;
        let payload = json!({
            "idempotency_key": format!("payout-{}", uuid::Uuid::now_v7()),
            "amount_minor": self.config.amount_minor(),
            "currency": self.config.currency(),
            "payment_method_token": "bank_account",
            "metadata": {},
        })
        .to_string();
        let sealed = TaskEncryptor
            .seal(
                &self.transport,
                identity,
                self.config.connector_key_id(),
                &payload,
            )
            .await?;
        let view: serde_json::Value = self
            .transport
            .post_json(
                "/v1/payouts",
                &payments::CreatePayout::new(
                    merchant_uuid,
                    format!("payout-{}", uuid::Uuid::now_v7()),
                    sealed,
                    self.config.connector_key_id(),
                    self.config.client_key_id(),
                    self.config.connector_id(),
                )?,
            )
            .await?;
        let payout_id = view["id"]
            .as_str()
            .ok_or_else(|| AppError::internal("payout response missing id"))?
            .to_owned();
        let execution_id = view["workflow_execution_id"]
            .as_str()
            .ok_or_else(|| AppError::internal("payout response missing execution id"))?
            .to_owned();
        println!(
            "{}",
            json!({"state": "PAYOUT_CREATED", "payout_id": payout_id})
        );
        self.wait_for_completion(&execution_id).await?;
        let provider_reference = self.decrypt_result(identity, &execution_id).await?;

        let payout_uuid = uuid::Uuid::parse_str(&payout_id).map_err(AppError::internal)?;
        let cancel_payload = json!({
            "idempotency_key": format!("payout-cancel-{}", uuid::Uuid::now_v7()),
            "amount_minor": self.config.amount_minor(),
            "currency": self.config.currency(),
            "payment_method_token": provider_reference,
            "metadata": {},
        })
        .to_string();
        let cancel_sealed = TaskEncryptor
            .seal(
                &self.transport,
                identity,
                self.config.connector_key_id(),
                &cancel_payload,
            )
            .await?;
        let cancelled: serde_json::Value = self
            .transport
            .post_json(
                &format!("/v1/payouts/{payout_id}/cancel"),
                &payments::CancelPayout::new(
                    payout_uuid,
                    cancel_sealed,
                    self.config.connector_key_id(),
                )?,
            )
            .await?;
        let cancel_execution = cancelled["cancel_execution_id"]
            .as_str()
            .ok_or_else(|| AppError::internal("payout cancel response missing execution id"))?
            .to_owned();
        self.wait_for_completion(&cancel_execution).await?;
        println!(
            "{}",
            json!({"state": "PAYOUT_CANCELED", "payout_id": payout_id})
        );
        Ok(())
    }

    async fn capture_and_refund(
        &self,
        identity: &ClientIdentity,
        payment_id: &str,
        provider_reference: &str,
    ) -> Result<(), AppError> {
        let payment_uuid = uuid::Uuid::parse_str(payment_id).map_err(AppError::internal)?;
        let encryptor = TaskEncryptor;
        match self.config.operation() {
            "void" => {
                return self
                    .void_payment(identity, payment_id, provider_reference)
                    .await;
            }
            "sync" => {
                return self
                    .sync_payment(identity, payment_id, provider_reference)
                    .await;
            }
            _ => {}
        }
        let capture_payload = json!({
            "idempotency_key": format!("capture-{}", uuid::Uuid::now_v7()),
            "amount_minor": self.config.amount_minor(),
            "currency": self.config.currency(),
            "payment_method_token": provider_reference,
            "metadata": {},
        })
        .to_string();
        let capture_sealed = encryptor
            .seal(
                &self.transport,
                identity,
                self.config.connector_key_id(),
                &capture_payload,
            )
            .await?;
        let _: serde_json::Value = self
            .transport
            .post_json(
                &format!("/v1/payments/{payment_id}/capture"),
                &payments::CapturePayment::new(
                    payment_uuid,
                    capture_sealed,
                    self.config.connector_key_id(),
                )?,
            )
            .await?;
        self.wait_for_payment(payment_id, "succeeded").await?;
        println!("{}", json!({"state": "CAPTURED", "payment_id": payment_id}));

        let refund_payload = json!({
            "idempotency_key": format!("refund-{}", uuid::Uuid::now_v7()),
            "amount_minor": self.config.amount_minor(),
            "currency": self.config.currency(),
            "payment_method_token": provider_reference,
            "metadata": {},
        })
        .to_string();
        let refund_sealed = encryptor
            .seal(
                &self.transport,
                identity,
                self.config.connector_key_id(),
                &refund_payload,
            )
            .await?;
        let refund: serde_json::Value = self
            .transport
            .post_json(
                &format!("/v1/payments/{payment_id}/refund"),
                &payments::RefundPayment::new(
                    payment_uuid,
                    format!("refund-{}", uuid::Uuid::now_v7()),
                    refund_sealed,
                    self.config.connector_key_id(),
                    self.config.client_key_id(),
                )?,
            )
            .await?;
        let refund_id = refund["id"]
            .as_str()
            .ok_or_else(|| AppError::internal("refund response missing id"))?;
        let refund_execution_id = refund["workflow_execution_id"].as_str().map(str::to_owned);
        self.wait_for_refund(refund_id).await?;
        println!("{}", json!({"state": "REFUNDED", "refund_id": refund_id}));
        if self.config.operation() == "refund-sync" {
            let execution_id = refund_execution_id
                .ok_or_else(|| AppError::internal("refund has no execution id"))?;
            let provider_reference = self.decrypt_result(identity, &execution_id).await?;
            return self
                .sync_refund(identity, refund_id, &provider_reference)
                .await;
        }
        Ok(())
    }

    async fn sync_refund(
        &self,
        identity: &ClientIdentity,
        refund_id: &str,
        provider_reference: &str,
    ) -> Result<(), AppError> {
        let refund_uuid = uuid::Uuid::parse_str(refund_id).map_err(AppError::internal)?;
        let payload = json!({
            "idempotency_key": format!("refund-sync-{}", uuid::Uuid::now_v7()),
            "amount_minor": self.config.amount_minor(),
            "currency": self.config.currency(),
            "payment_method_token": provider_reference,
            "metadata": {},
        })
        .to_string();
        let sealed = TaskEncryptor
            .seal(
                &self.transport,
                identity,
                self.config.connector_key_id(),
                &payload,
            )
            .await?;
        let view: serde_json::Value = self
            .transport
            .post_json(
                &format!("/v1/refunds/{refund_id}/sync"),
                &payments::SyncRefund::new(refund_uuid, sealed, self.config.connector_key_id())?,
            )
            .await?;
        let execution_id = view["sync_execution_id"]
            .as_str()
            .ok_or_else(|| AppError::internal("refund sync response has no execution id"))?
            .to_owned();
        self.wait_for_completion(&execution_id).await?;
        let result = self.decrypt_result(identity, &execution_id).await?;
        println!(
            "{}",
            json!({"state": "REFUND_SYNCED", "refund_id": refund_id, "result": result})
        );
        Ok(())
    }

    async fn sync_payment(
        &self,
        identity: &ClientIdentity,
        payment_id: &str,
        provider_reference: &str,
    ) -> Result<(), AppError> {
        let payment_uuid = uuid::Uuid::parse_str(payment_id).map_err(AppError::internal)?;
        let payload = json!({
            "idempotency_key": format!("sync-{}", uuid::Uuid::now_v7()),
            "amount_minor": self.config.amount_minor(),
            "currency": self.config.currency(),
            "payment_method_token": provider_reference,
            "metadata": {},
        })
        .to_string();
        let sealed = TaskEncryptor
            .seal(
                &self.transport,
                identity,
                self.config.connector_key_id(),
                &payload,
            )
            .await?;
        let view: serde_json::Value = self
            .transport
            .post_json(
                &format!("/v1/payments/{payment_id}/sync"),
                &payments::SyncPayment::new(payment_uuid, sealed, self.config.connector_key_id())?,
            )
            .await?;
        let execution_id = view["sync_execution_id"]
            .as_str()
            .ok_or_else(|| AppError::internal("sync response has no execution id"))?
            .to_owned();
        self.wait_for_completion(&execution_id).await?;
        let result = self.decrypt_result(identity, &execution_id).await?;
        println!(
            "{}",
            json!({"state": "SYNCED", "payment_id": payment_id, "result": result})
        );
        Ok(())
    }

    async fn void_payment(
        &self,
        identity: &ClientIdentity,
        payment_id: &str,
        provider_reference: &str,
    ) -> Result<(), AppError> {
        let payment_uuid = uuid::Uuid::parse_str(payment_id).map_err(AppError::internal)?;
        let payload = json!({
            "idempotency_key": format!("void-{}", uuid::Uuid::now_v7()),
            "amount_minor": self.config.amount_minor(),
            "currency": self.config.currency(),
            "payment_method_token": provider_reference,
            "metadata": {},
        })
        .to_string();
        let sealed = TaskEncryptor
            .seal(
                &self.transport,
                identity,
                self.config.connector_key_id(),
                &payload,
            )
            .await?;
        let _: serde_json::Value = self
            .transport
            .post_json(
                &format!("/v1/payments/{payment_id}/void"),
                &payments::VoidPayment::new(payment_uuid, sealed, self.config.connector_key_id())?,
            )
            .await?;
        self.wait_for_payment(payment_id, "canceled").await?;
        println!("{}", json!({"state": "VOIDED", "payment_id": payment_id}));
        Ok(())
    }

    async fn wait_for_payment(&self, payment_id: &str, expected: &str) -> Result<(), AppError> {
        let deadline =
            tokio::time::Instant::now() + Duration::from_secs(self.config.timeout_secs());
        loop {
            let payment: serde_json::Value = self
                .transport
                .get_json(&format!("/v1/payments/{payment_id}"))
                .await?;
            if payment["status"].as_str() == Some(expected) {
                return Ok(());
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(AppError::internal("capture did not complete"));
            }
            tokio::time::sleep(POLL_INTERVAL).await;
        }
    }

    async fn wait_for_refund(&self, refund_id: &str) -> Result<(), AppError> {
        let deadline =
            tokio::time::Instant::now() + Duration::from_secs(self.config.timeout_secs());
        loop {
            let refund: serde_json::Value = self
                .transport
                .get_json(&format!("/v1/refunds/{refund_id}"))
                .await?;
            if refund["status"].as_str() == Some("succeeded") {
                return Ok(());
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(AppError::internal("refund did not complete"));
            }
            tokio::time::sleep(POLL_INTERVAL).await;
        }
    }

    async fn wait_for_completion(&self, execution_id: &str) -> Result<(), AppError> {
        let deadline =
            tokio::time::Instant::now() + Duration::from_secs(self.config.timeout_secs());
        loop {
            let view: serde_json::Value = self
                .transport
                .get_json(&format!("/v1/executions/{execution_id}"))
                .await?;
            let status = view["status"].as_str().unwrap_or("UNKNOWN");
            if status == "COMPLETED" {
                return Ok(());
            }
            if matches!(status, "FAILED" | "CANCELLED") {
                return Err(AppError::internal(format!("execution ended {status}")));
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(AppError::request(
                    ErrorKind::Unavailable,
                    "payment workflow timed out",
                ));
            }
            tokio::time::sleep(POLL_INTERVAL).await;
        }
    }

    async fn decrypt_result(
        &self,
        identity: &ClientIdentity,
        execution_id: &str,
    ) -> Result<String, AppError> {
        let tasks: Vec<TaskView> = self
            .transport
            .get_json(&format!("/v1/tasks?workflow_id={execution_id}"))
            .await?;
        for task in tasks.iter().rev() {
            let Some(ciphertext) = task.output_ciphertext.as_deref() else {
                continue;
            };
            if task.output_key_id.as_deref() != Some(self.config.client_key_id()) {
                continue;
            }
            let Ok(plaintext) = ResultDecryptor.open(identity, ciphertext) else {
                continue;
            };
            let Ok(value) = serde_json::from_str::<serde_json::Value>(&plaintext) else {
                continue;
            };
            if value.get("provider_reference").is_some() {
                println!(
                    "{}",
                    json!({
                        "state": "RESULT",
                        "connector": task.task_type,
                        "status": value.get("status"),
                        "provider_reference": value.get("provider_reference"),
                    })
                );
                if let Some(reference) = value["provider_reference"].as_str() {
                    return Ok(reference.to_owned());
                }
            }
        }
        Err(AppError::not_found("no decryptable connector result"))
    }
}
