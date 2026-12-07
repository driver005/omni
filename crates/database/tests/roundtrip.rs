//! Integration coverage that requires a live PostgreSQL instance.
//!
//! Run with `APP_DATABASE_URL=postgres://... cargo test -p database -- --ignored`.
//! The default test run skips these. Every test creates its own scratch schema, applies the
//! migrations there, and drops the schema afterwards, so a pre-populated database is never
//! touched.

use chrono::Utc;
use contracts::MessageEnvelope;
use contracts::TaskStatus;
use contracts::WorkflowDefinition;
use database::DatabaseBuilder;
use database::EngineTaskStore;
use database::EngineWorkflowStore;
use database::MessageStore;
use database::PgMessageStore;
use database::PgTaskStore;
use database::PgWorkflowStore;
use database::TaskStore;
use database::WorkflowStore;
use entities::TaskInstance;
use sea_orm::ConnectionTrait;
use sea_orm::DatabaseConnection;
use sea_orm::DbBackend;
use sea_orm::Statement;
use uuid::Uuid;

fn database_url() -> String {
    std::env::var("APP_DATABASE_URL").expect("APP_DATABASE_URL must be set for ignored tests")
}

fn schema_name(prefix: &str) -> String {
    format!("{prefix}_{}", Uuid::now_v7().simple())
}

fn scoped_url(schema: &str) -> String {
    let base = database_url();
    let separator = if base.contains('?') { '&' } else { '?' };
    format!("{base}{separator}options[search_path]={schema}")
}

async fn admin_connection() -> DatabaseConnection {
    sea_orm::Database::connect(database_url().as_str())
        .await
        .expect("admin connection")
}

async fn create_schema(admin: &DatabaseConnection, schema: &str) {
    admin
        .execute_unprepared(&format!("DROP SCHEMA IF EXISTS \"{schema}\" CASCADE"))
        .await
        .expect("scratch schema reset");
    admin
        .execute_unprepared(&format!("CREATE SCHEMA \"{schema}\""))
        .await
        .expect("scratch schema created");
}

async fn drop_schema(admin: &DatabaseConnection, schema: &str) {
    admin
        .execute_unprepared(&format!("DROP SCHEMA IF EXISTS \"{schema}\" CASCADE"))
        .await
        .expect("scratch schema dropped");
}

async fn recorded_migrations(admin: &DatabaseConnection, schema: &str) -> Vec<String> {
    let statement = Statement::from_string(
        DbBackend::Postgres,
        format!("SELECT version FROM \"{schema}\"._omni_migrations ORDER BY version"),
    );
    admin
        .query_all(statement)
        .await
        .expect("migration bookkeeping readable")
        .iter()
        .map(|row| row.try_get_by_index::<String>(0).expect("version column"))
        .collect()
}

#[tokio::test]
#[ignore = "requires APP_DATABASE_URL and a live PostgreSQL database"]
async fn migrations_apply_from_scratch_and_reapply_idempotently() {
    let admin = admin_connection().await;
    let schema = schema_name("omni_migrations");
    create_schema(&admin, &schema).await;

    let database = DatabaseBuilder::new(scoped_url(&schema))
        .with_max_connections(2)
        .build()
        .expect("valid database url");
    database
        .migrate()
        .await
        .expect("migrations apply from scratch");
    database.connect().await.expect("database reachable");

    let recorded = recorded_migrations(&admin, &schema).await;
    assert!(!recorded.is_empty(), "every migration must be recorded");
    assert_eq!(recorded[0], "0001_control");
    assert!(recorded.iter().any(|version| version == "0002_outbox"));
    assert!(
        recorded
            .iter()
            .any(|version| version == "0208_execution_events"),
        "later migrations must be recorded too"
    );

    database
        .migrate()
        .await
        .expect("reapplying skips applied files");
    assert_eq!(
        recorded_migrations(&admin, &schema).await,
        recorded,
        "reapplying must not record duplicates"
    );

    let store = PgTaskStore::new(database.clone());
    let claimed = store
        .claim("worker-1", &["http.fetch".to_owned()], 30, 10)
        .await
        .expect("claim query runs");
    assert!(claimed.len() <= 10);

    admin
        .execute_unprepared(&format!(
            "UPDATE \"{schema}\"._omni_migrations SET checksum = 'drifted' WHERE version = '0001_control'"
        ))
        .await
        .expect("recorded checksum modified");
    let error = database
        .migrate()
        .await
        .expect_err("checksum drift must stop the runner");
    assert!(
        error.to_string().contains("0001_control"),
        "drift error names the changed version: {error}"
    );

    drop_schema(&admin, &schema).await;
}

#[tokio::test]
#[ignore = "requires APP_DATABASE_URL and a live PostgreSQL database"]
async fn seaorm_message_and_task_roundtrip() {
    let admin = admin_connection().await;
    let schema = schema_name("omni_roundtrip");
    create_schema(&admin, &schema).await;

    let database = DatabaseBuilder::new(scoped_url(&schema))
        .with_max_connections(2)
        .build()
        .expect("valid database url");
    database.migrate().await.expect("migrations apply");
    database.connect().await.expect("database reachable");

    let messages = PgMessageStore::new(database.clone());
    let recipient = format!("rk_{}", Uuid::now_v7());
    let envelope = MessageEnvelope {
        message_id: Uuid::now_v7().to_string(),
        model: "mls".to_owned(),
        recipient_key_id: recipient.clone(),
        ciphertext: "sealed-envelope".to_owned(),
        created_at: Utc::now(),
    };
    messages.append(&envelope).await.expect("message appended");
    let claimed = messages
        .claim(&recipient, 30, 10)
        .await
        .expect("message claim runs");
    assert_eq!(claimed.len(), 1);
    assert_eq!(claimed[0].message_id, envelope.message_id);
    assert_eq!(claimed[0].ciphertext, "sealed-envelope");
    messages
        .ack(&envelope.message_id)
        .await
        .expect("message acknowledged");
    let after_ack = messages
        .claim(&recipient, 30, 10)
        .await
        .expect("second claim runs");
    assert!(after_ack.is_empty());

    let workflows = PgWorkflowStore::new(database.clone());
    let definition = WorkflowDefinition {
        name: format!("roundtrip-{}", Uuid::now_v7()),
        version: 1,
        nodes: Vec::new(),
        edges: Vec::new(),
    };
    let workflow_id = workflows
        .upsert_definition(&definition)
        .await
        .expect("definition stored");
    let execution = workflows
        .create_execution(&workflow_id, "sealed-input", "ck_1")
        .await
        .expect("execution created");
    assert_eq!(execution.workflow_id.to_string(), workflow_id);

    let task_type = format!("roundtrip.{}", Uuid::now_v7());
    let task_id = Uuid::now_v7();
    let now = Utc::now();
    let task = TaskInstance {
        id: task_id,
        workflow_id: Uuid::parse_str(&workflow_id).expect("workflow id"),
        workflow_execution_id: execution.id,
        node_id: "extract".to_owned(),
        task_type: task_type.clone(),
        status: "QUEUED".to_owned(),
        attempt: 0,
        max_attempts: 3,
        input_ciphertext: "sealed-task-input".to_owned(),
        input_key_id: "ck_1".to_owned(),
        result_key_id: "rk_client".to_owned(),
        output_ciphertext: None,
        output_key_id: None,
        control_token: None,
        branch_index: None,
        join_node_id: None,
        iteration: 0,
        lease_until: None,
        worker_id: None,
        error_code: None,
        available_at: None,
        created_at: now,
        updated_at: now,
    };
    let tasks = PgTaskStore::new(database.clone());
    tasks.insert_task(&task).await.expect("task inserted");
    let claimed_tasks = tasks
        .claim("roundtrip-worker", &[task_type], 30, 10)
        .await
        .expect("task claim runs");
    let claimed_task = claimed_tasks
        .iter()
        .find(|view| view.id == task_id.to_string())
        .expect("claimed task is present");
    assert_eq!(claimed_task.input_ciphertext, "sealed-task-input");
    assert_eq!(claimed_task.attempt, 1);

    tasks
        .complete(
            &task_id.to_string(),
            "roundtrip-worker",
            "sealed-task-output",
            "rk_client",
            None,
        )
        .await
        .expect("task completed");
    let stored = tasks
        .by_workflow(&execution.id.to_string())
        .await
        .expect("task lookup runs");
    let stored = stored
        .iter()
        .find(|view| view.id == task_id.to_string())
        .expect("completed task is present");
    assert_eq!(
        stored.output_ciphertext.as_deref(),
        Some("sealed-task-output")
    );
    assert_eq!(stored.status, TaskStatus::Completed);

    let engine_tasks = EngineTaskStore::new(database.clone());
    let record = orchestrator::TaskStore::get(&engine_tasks, &task_id.to_string())
        .await
        .expect("engine task lookup")
        .expect("task record");
    assert_eq!(record.id(), task_id.to_string());
    let listed =
        orchestrator::TaskStore::list_by_workflow(&engine_tasks, &execution.id.to_string())
            .await
            .expect("engine list runs");
    assert_eq!(listed.len(), 1);
    let counts =
        orchestrator::TaskStore::count_children(&engine_tasks, &execution.id.to_string(), "join")
            .await
            .expect("child counts run");
    assert_eq!(counts.total(), 0);

    let engine_workflows = EngineWorkflowStore::new(database.clone());
    orchestrator::WorkflowStore::set_execution_status(
        &engine_workflows,
        &execution.id.to_string(),
        orchestrator::ExecutionStatus::Completed,
    )
    .await
    .expect("engine status set");
    let execution_record =
        orchestrator::WorkflowStore::execution(&engine_workflows, &execution.id.to_string())
            .await
            .expect("engine execution lookup")
            .expect("execution record");
    assert_eq!(execution_record.name(), definition.name.as_str());
    assert_eq!(execution_record.version(), 1);
    assert_eq!(
        execution_record.status(),
        orchestrator::ExecutionStatus::Completed
    );

    drop_schema(&admin, &schema).await;
}
