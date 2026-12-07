//! Integration coverage for the PostgreSQL outbox store.
//!
//! Run with `APP_DATABASE_URL=postgres://... cargo test -p outbox -- --ignored`.
//! The default run skips these.

use database::DatabaseBuilder;
use outbox::{OutboxEvent, OutboxStore, PostgresOutboxStore};

fn database_url() -> String {
    std::env::var("APP_DATABASE_URL").expect("APP_DATABASE_URL must be set for ignored tests")
}

#[tokio::test]
#[ignore = "requires APP_DATABASE_URL and a live PostgreSQL database"]
async fn append_pending_and_mark_roundtrip() {
    let database = DatabaseBuilder::new(database_url())
        .with_max_connections(2)
        .build()
        .expect("valid database url");
    database.migrate().await.expect("migrations apply");

    let store = PostgresOutboxStore::new(database.pool().clone());
    let event = OutboxEvent::new(
        uuid::Uuid::now_v7().to_string(),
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
}
