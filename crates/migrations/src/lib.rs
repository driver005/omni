//! SQL migrations for the control plane.
//!
//! Files under `sql/` are numbered `NNNN_description.sql`. `build.rs` lists the directory
//! in version order and emits `include_str!` entries, so adding a file never needs a macro
//! or a `DATABASE_URL` at build time. [`Migrator::apply`] runs them over a SeaORM
//! connection and records each version in `_omni_migrations`.
//!
//! `0002_outbox.sql` creates the outbox table; all other control-plane tables are in
//! `0001_control.sql`.

mod checksum;
mod migration_error;
mod migrator;
mod source;

use source::Source;

include!(concat!(env!("OUT_DIR"), "/sources.rs"));

pub use migration_error::MigrationError;
pub use migrator::Migrator;
