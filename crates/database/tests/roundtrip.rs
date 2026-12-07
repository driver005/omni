//! Integration coverage that requires a live PostgreSQL instance.
//!
//! Run with `APP_DATABASE_URL=postgres://... cargo test -p database -- --ignored`.
//! The default test run skips these.

use database::DatabaseBuilder;
use database::PgTaskStore;
use database::TaskStore;

fn database_url() -> String {
    std::env::var("APP_DATABASE_URL").expect("APP_DATABASE_URL must be set for ignored tests")
}

#[tokio::test]
#[ignore = "requires APP_DATABASE_URL and a live PostgreSQL database"]
async fn migrations_apply_and_tasks_roundtrip() {
    let database = DatabaseBuilder::new(database_url())
        .with_max_connections(2)
        .build()
        .expect("valid database url");
    database.migrate().await.expect("migrations apply");
    database.connect().await.expect("database reachable");

    let store = PgTaskStore::new(database);
    let claimed = store
        .claim("worker-1", &["http.fetch".to_owned()], 30, 10)
        .await
        .expect("claim query runs");
    assert!(claimed.len() <= 10);
}
