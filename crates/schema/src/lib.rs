//! Protocol-agnostic schema graph consumed by code generators.
//!
//! The graph carries no SQL dialect and no live connection: introspectors produce it,
//! generators and contract hashing consume it. Every payload column is identified as
//! ciphertext, either explicitly or through the `*_ciphertext` naming convention applied
//! by [`SchemaGraph::normalize`].

mod column;
mod column_type;
mod foreign_key;
mod migration_introspector;
mod schema_graph;
mod schema_hash;
mod schema_introspector;
mod table;

pub use column::Column;
pub use column_type::ColumnType;
pub use foreign_key::ForeignKey;
pub use migration_introspector::MigrationIntrospector;
pub use schema_graph::SchemaGraph;
pub use schema_hash::SchemaHash;
pub use schema_introspector::SchemaIntrospector;
pub use table::Table;
