//! Integration coverage for the PostgreSQL outbox store.
//!
//! Run with `APP_DATABASE_URL=postgres://... cargo test -p outbox -- --ignored`.
//! The test creates its own scratch schema, applies the migrations there and drops it.

use database::DatabaseBuilder;
use outbox::{OutboxEvent, OutboxStore, PostgresOutboxStore};
use sea_orm::ConnectionTrait;
use uuid::Uuid;

fn database_url() -> String {
    std::env::var("APP_DATABASE_URL").expect("APP_DATABASE_URL must be set for ignored tests")
}

#[tokio::test]
#[ignore = "requires APP_DATABASE_URL and a live PostgreSQL database"]
async fn append_pending_and_mark_roundtrip() {
    let base = database_url();
    let admin = sea_orm::Database::connect(base.as_str())
        .await
        .expect("admin connection");
    let schema = format!("outbox_scratch_{}", Uuid::now_v7().simple());
    admin
        .execute_unprepared(&format!("DROP SCHEMA IF EXISTS \"{schema}\" CASCADE"))
        .await
        .expect("scratch schema reset");
    admin
        .execute_unprepared(&format!("CREATE SCHEMA \"{schema}\""))
        .await
        .expect("scratch schema created");

    let separator = if base.contains('?') { '&' } else { '?' };
    let database = DatabaseBuilder::new(format!("{base}{separator}options[search_path]={schema}"))
        .with_max_connections(2)
        .build()
        .expect("valid database url");
    database
        .migrate()
        .await
        .expect("migrations apply from scratch");

    let store = PostgresOutboxStore::new(database.connection().clone());
    let event = OutboxEvent::new(
        Uuid::now_v7().to_string(),
        "task.ready",
        "ciphertext",
        "aggregate-1",
        chrono::Utc::now(),
    );

    store.append(&event).await.expect("append");
    store.append(&event).await.expect("duplicate append");

    let pending = store.pending(100).await.expect("pending");
    assert_eq!(
        pending
            .iter()
            .filter(|item| item.event_id() == event.event_id())
            .count(),
        1
    );
    assert!(store.mark_dispatched(event.event_id()).await.expect("mark"));
    assert!(
        !store
            .pending(100)
            .await
            .expect("pending after mark")
            .iter()
            .any(|item| item.event_id() == event.event_id())
    );

    admin
        .execute_unprepared(&format!("DROP SCHEMA IF EXISTS \"{schema}\" CASCADE"))
        .await
        .expect("scratch schema dropped");
}
