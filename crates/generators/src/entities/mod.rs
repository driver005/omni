//! Entity generation: one plain row struct per schema table.
//!
//! The generator reads the same [`crate::SchemaGraph`] as the REST pipeline but targets the
//! `entities` crate, preserving precise SQL types (`uuid::Uuid`, `i32`, `chrono::DateTime`).

mod entity_emitter;
mod generator;
mod module_emitter;
mod naming;
mod type_mapper;

pub use generator::EntityGenerator;
