//! SQL migrations for the control plane.
//!
//! Files under `sql/` are numbered `NNNN_description.sql` so `sqlx` applies them in
//! version order. They are embedded at compile time by [`sqlx::migrate!`], which reads
//! the directory relative to this crate's manifest and therefore never needs a
//! `DATABASE_URL` at build time. Apply them with [`MIGRATOR`] (the database crate's
//! `Database::migrate` does exactly that).
//!
//! `0002_outbox.sql` creates the outbox table; all other control-plane tables are in
//! `0001_control.sql`.

/// Embedded, ordered migration set.
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./sql");
