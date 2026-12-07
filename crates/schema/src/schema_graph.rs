use contracts::ContractHash;
use serde::{Deserialize, Serialize};

use crate::schema_hash::SchemaHash;
use crate::table::Table;

/// Protocol-agnostic description of a database schema.
///
/// Generators consume this graph instead of talking to a live database, so the same
/// description can drive DDL, entity mapping, and contract hashing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaGraph {
    tables: Vec<Table>,
}

impl SchemaGraph {
    /// Starts an empty graph.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a table, keeping declaration order.
    #[must_use]
    pub fn table(mut self, table: Table) -> Self {
        self.tables.push(table);
        self
    }

    /// Replaces a table with the same name, preserving its position.
    #[must_use]
    pub fn replace_table(mut self, table: Table) -> Self {
        if let Some(existing) = self
            .tables
            .iter_mut()
            .find(|current| current.name() == table.name())
        {
            *existing = table;
            return self;
        }
        self.tables.push(table);
        self
    }

    /// Tables in declaration order.
    #[must_use]
    pub fn tables(&self) -> &[Table] {
        &self.tables
    }

    /// Looks up a table by name.
    #[must_use]
    pub fn table_named(&self, name: &str) -> Option<&Table> {
        self.tables.iter().find(|table| table.name() == name)
    }

    /// Forces `encrypted = true` on every column whose name follows the ciphertext
    /// convention (`*_ciphertext` or exactly `ciphertext`).
    ///
    /// This is the enforcement point that keeps plaintext payload columns out of the
    /// graph even when an introspector reports them without flags.
    pub fn normalize(&mut self) {
        for table in &mut self.tables {
            table.apply_encryption();
        }
    }

    /// Consuming form of [`SchemaGraph::normalize`].
    #[must_use]
    pub fn normalized(mut self) -> Self {
        self.normalize();
        self
    }

    /// Canonical, order-independent fragments fed into the hash functions.
    #[must_use]
    pub fn fragments(&self) -> Vec<String> {
        let mut tables: Vec<&Table> = self.tables.iter().collect();
        tables.sort_by(|left, right| left.name().cmp(right.name()));

        let mut fragments = Vec::new();
        for table in tables {
            fragments.push(format!("table:{}", table.name()));

            let mut columns: Vec<String> = table
                .columns()
                .iter()
                .map(|column| format!("column:{}.{}", table.name(), column.fingerprint()))
                .collect();
            columns.sort();
            fragments.extend(columns);

            let mut keys: Vec<String> = table
                .foreign_keys()
                .iter()
                .map(|key| format!("foreign_key:{}.{}", table.name(), key.fingerprint()))
                .collect();
            keys.sort();
            fragments.extend(keys);
        }
        fragments
    }

    /// Hash of the graph, independent of declaration order.
    #[must_use]
    pub fn hash(&self) -> SchemaHash {
        SchemaHash::compute(self)
    }

    /// Hash in the wire-contract type, so boot checks and generators agree.
    #[must_use]
    pub fn contract_hash(&self) -> ContractHash {
        ContractHash::compute(&self.fragments())
    }
}

#[cfg(test)]
mod tests {
    use super::SchemaGraph;
    use crate::column::Column;
    use crate::column_type::ColumnType;
    use crate::foreign_key::ForeignKey;
    use crate::table::Table;

    fn sample() -> SchemaGraph {
        SchemaGraph::new()
            .table(
                Table::new("messages")
                    .column(Column::new("id", ColumnType::Uuid).primary_key())
                    .column(Column::text("recipient_key_id"))
                    .column(Column::text("payload_ciphertext"))
                    .column(Column::text("ciphertext"))
                    .column(Column::text("model"))
                    .foreign_key(ForeignKey::new("recipient_key_id", "key_bundles", "key_id")),
            )
            .table(
                Table::new("clients")
                    .column(Column::new("id", ColumnType::Uuid).primary_key())
                    .column(Column::text("name")),
            )
    }

    #[test]
    fn normalize_marks_ciphertext_columns_encrypted() {
        let mut graph = sample();
        graph.normalize();
        let messages = graph.table_named("messages").expect("messages table");
        let payload = messages
            .column_named("payload_ciphertext")
            .expect("payload column");
        let bare = messages
            .column_named("ciphertext")
            .expect("bare ciphertext");
        let model = messages.column_named("model").expect("model column");
        assert!(payload.declared_encrypted());
        assert!(bare.declared_encrypted());
        assert!(!model.declared_encrypted());
    }

    #[test]
    fn normalize_is_idempotent() {
        let once = sample().normalized();
        let twice = once.clone().normalized();
        assert_eq!(once, twice);
    }

    #[test]
    fn contract_hash_is_64_hex_chars_and_stable() {
        let first = sample().contract_hash();
        let second = sample().contract_hash();
        assert_eq!(first.as_str(), second.as_str());
        assert_eq!(first.as_str().len(), 64);
        assert!(first.as_str().chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn graph_hash_matches_schema_hash_of_same_graph() {
        let graph = sample();
        assert_eq!(
            graph.hash().as_str(),
            crate::SchemaHash::compute(&graph).as_str()
        );
    }
}
