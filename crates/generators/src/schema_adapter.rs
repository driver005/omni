use schema::ColumnType as SqlColumnType;
use schema::SchemaGraph as UpstreamSchemaGraph;

use crate::column_type::ColumnType;
use crate::schema_column::SchemaColumn;
use crate::schema_foreign_key::SchemaForeignKey;
use crate::schema_graph::SchemaGraph;
use crate::schema_table::SchemaTable;

/// Adapts the upstream `schema` graph onto the generator view.
///
/// The two crates intentionally keep separate types: `schema` owns SQL metadata, the
/// generator owns presentation metadata. The adapter is the only place the mapping lives.
#[derive(Debug, Default, Clone, Copy)]
pub struct SchemaAdapter;

impl SchemaAdapter {
    /// Converts every table and column, preserving declaration order.
    #[must_use]
    pub fn adapt(&self, upstream: &UpstreamSchemaGraph) -> SchemaGraph {
        let mut graph = SchemaGraph::new();
        for table in upstream.tables() {
            let mut converted = SchemaTable::new(table.name());
            for column in table.columns() {
                converted = converted.with_column(
                    SchemaColumn::new(column.name(), self.map_type(column.sql_type()))
                        .with_encrypted(column.is_encrypted())
                        .with_nullable(column.is_nullable())
                        .with_primary_key(column.is_primary_key()),
                );
            }
            for key in table.foreign_keys() {
                converted = converted.with_foreign_key(SchemaForeignKey::new(
                    key.column(),
                    key.table(),
                    key.ref_column(),
                ));
            }
            graph = graph.with_table(converted);
        }
        graph
    }

    fn map_type(&self, column_type: SqlColumnType) -> ColumnType {
        match column_type {
            SqlColumnType::Boolean => ColumnType::Boolean,
            SqlColumnType::Integer => ColumnType::Integer,
            SqlColumnType::BigInteger => ColumnType::BigInteger,
            SqlColumnType::TimestampTz => ColumnType::Timestamp,
            SqlColumnType::Json => ColumnType::Json,
            SqlColumnType::Uuid => ColumnType::Uuid,
            SqlColumnType::Text => ColumnType::Text,
            SqlColumnType::Bytea => ColumnType::Bytea,
        }
    }
}

#[cfg(test)]
mod tests {
    use schema::{Column, SchemaGraph, Table};

    use super::SchemaAdapter;

    #[test]
    fn maps_an_upstream_graph_and_keeps_encryption() {
        let upstream = SchemaGraph::new().table(
            Table::new("notes")
                .column(Column::new("id", schema::ColumnType::Uuid).primary_key())
                .column(Column::new("payload_ciphertext", schema::ColumnType::Text).encrypted()),
        );
        let adapted = SchemaAdapter.adapt(&upstream);
        let notes = adapted.table("notes").expect("notes");
        assert!(notes.primary_key().is_some());
        assert!(
            notes
                .columns()
                .iter()
                .any(|column| column.is_encrypted() && column.name() == "payload_ciphertext")
        );
    }
}
