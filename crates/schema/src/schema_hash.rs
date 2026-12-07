use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::schema_graph::SchemaGraph;

/// Stable fingerprint of an introspected schema graph.
///
/// Two graphs that differ only in declaration order produce the same hash; any change to
/// a table, column, type, flag, or foreign key changes it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SchemaHash(String);

impl SchemaHash {
    /// Computes the hash over the graph's canonical fragments.
    #[must_use]
    pub fn compute(graph: &SchemaGraph) -> Self {
        let mut digest = Sha256::new();
        for fragment in graph.fragments() {
            digest.update(fragment.as_bytes());
            digest.update([0u8]);
        }
        Self(hex::encode(digest.finalize()))
    }

    /// Wraps an already computed digest.
    #[must_use]
    pub fn parse(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// The lowercase hex digest.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::SchemaHash;
    use crate::column::Column;
    use crate::column_type::ColumnType;
    use crate::schema_graph::SchemaGraph;
    use crate::table::Table;

    fn graph() -> SchemaGraph {
        SchemaGraph::new()
            .table(
                Table::new("clients")
                    .column(Column::new("id", ColumnType::Uuid).primary_key())
                    .column(Column::text("name")),
            )
            .table(
                Table::new("messages")
                    .column(Column::new("id", ColumnType::Uuid).primary_key())
                    .column(Column::text("payload_ciphertext")),
            )
    }

    #[test]
    fn hash_is_stable_across_declaration_order() {
        let forward = graph();
        let reversed = SchemaGraph::new()
            .table(
                Table::new("messages")
                    .column(Column::text("payload_ciphertext"))
                    .column(Column::new("id", ColumnType::Uuid).primary_key()),
            )
            .table(
                Table::new("clients")
                    .column(Column::text("name"))
                    .column(Column::new("id", ColumnType::Uuid).primary_key()),
            );
        assert_eq!(
            SchemaHash::compute(&forward).as_str(),
            SchemaHash::compute(&reversed).as_str()
        );
    }

    #[test]
    fn hash_changes_when_a_type_changes() {
        let base = SchemaHash::compute(&graph());
        let changed = SchemaHash::compute(
            &SchemaGraph::new().table(
                Table::new("clients")
                    .column(Column::new("id", ColumnType::Uuid).primary_key())
                    .column(Column::new("name", ColumnType::Bytea)),
            ),
        );
        assert_ne!(base, changed);
    }
}
