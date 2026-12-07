//! Adoption of a database migrated by the previous sqlx runner.
//!
//! Run with `APP_DATABASE_URL=postgres://... cargo test -p migrations -- --ignored`.

use migrations::Migrator;
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement};
use uuid::Uuid;

fn database_url() -> String {
    std::env::var("APP_DATABASE_URL").expect("APP_DATABASE_URL must be set for ignored tests")
}

async fn admin_connection() -> DatabaseConnection {
    sea_orm::Database::connect(database_url().as_str())
        .await
        .expect("admin connection")
}

#[tokio::test]
#[ignore = "requires APP_DATABASE_URL"]
async fn adopts_versions_recorded_by_sqlx() {
    let schema = format!("adopt_{}", Uuid::now_v7().simple());
    let admin = admin_connection().await;
    admin
        .execute_unprepared(&format!("DROP SCHEMA IF EXISTS \"{schema}\" CASCADE"))
        .await
        .expect("drop schema");
    admin
        .execute_unprepared(&format!("CREATE SCHEMA \"{schema}\""))
        .await
        .expect("create schema");
    let base = database_url();
    let separator = if base.contains('?') { '&' } else { '?' };
    let scoped = sea_orm::Database::connect(
        format!("{base}{separator}options[search_path]={schema}").as_str(),
    )
    .await
    .expect("scoped connection");

    Migrator::apply(&scoped).await.expect("initial migrate");
    let versions = scoped
        .query_all(Statement::from_string(
            DbBackend::Postgres,
            "SELECT version FROM _omni_migrations ORDER BY version".to_owned(),
        ))
        .await
        .expect("read versions");
    let stems: Vec<String> = versions
        .iter()
        .map(|row| row.try_get_by_index::<String>(0).expect("version"))
        .collect();
    assert!(!stems.is_empty(), "migrations recorded no versions");

    scoped
        .execute_unprepared("DROP TABLE _omni_migrations")
        .await
        .expect("drop new bookkeeping");
    scoped
        .execute_unprepared(
            "CREATE TABLE _sqlx_migrations (version BIGINT PRIMARY KEY, description TEXT)",
        )
        .await
        .expect("legacy table");
    for stem in &stems {
        let number: i64 = stem
            .split('_')
            .next()
            .expect("prefix")
            .parse()
            .expect("numeric version");
        scoped
            .execute(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "INSERT INTO _sqlx_migrations (version, description) VALUES ($1, $2)",
                [number.into(), stem.clone().into()],
            ))
            .await
            .expect("legacy row");
    }

    Migrator::apply(&scoped).await.expect("adopting migrate");
    let adopted = scoped
        .query_one(Statement::from_string(
            DbBackend::Postgres,
            "SELECT count(*) FROM _omni_migrations".to_owned(),
        ))
        .await
        .expect("count")
        .expect("row");
    assert_eq!(
        adopted.try_get_by_index::<i64>(0).expect("count"),
        i64::try_from(stems.len()).expect("fits")
    );

    admin
        .execute_unprepared(&format!("DROP SCHEMA \"{schema}\" CASCADE"))
        .await
        .expect("cleanup");
}
