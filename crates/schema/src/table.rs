use serde::{Deserialize, Serialize};

use crate::column::Column;
use crate::foreign_key::ForeignKey;

/// One table in the schema graph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
    name: String,
    columns: Vec<Column>,
    foreign_keys: Vec<ForeignKey>,
}

impl Table {
    /// Starts an empty table.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            columns: Vec::new(),
            foreign_keys: Vec::new(),
        }
    }

    /// Adds a column, keeping declaration order.
    #[must_use]
    pub fn column(mut self, column: Column) -> Self {
        self.columns.push(column);
        self
    }

    /// Adds a foreign key.
    #[must_use]
    pub fn foreign_key(mut self, foreign_key: ForeignKey) -> Self {
        self.foreign_keys.push(foreign_key);
        self
    }

    /// Table name as written in SQL.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Replaces a column with the same name, preserving its position.
    #[must_use]
    pub fn replace_column(mut self, column: Column) -> Self {
        if let Some(existing) = self
            .columns
            .iter_mut()
            .find(|current| current.name() == column.name())
        {
            *existing = column;
            return self;
        }
        self.columns.push(column);
        self
    }

    /// Columns in declaration order.
    #[must_use]
    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    /// Foreign keys declared on this table.
    #[must_use]
    pub fn foreign_keys(&self) -> &[ForeignKey] {
        &self.foreign_keys
    }

    /// Looks up a column by name.
    #[must_use]
    pub fn column_named(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|column| column.name() == name)
    }

    /// Applies the ciphertext naming convention to every column.
    pub(crate) fn apply_encryption(&mut self) {
        for column in &mut self.columns {
            if column.name_implies_encryption() {
                column.mark_encrypted();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Table;
    use crate::column::Column;

    #[test]
    fn apply_encryption_marks_only_ciphertext_columns() {
        let mut table = Table::new("messages")
            .column(Column::text("id"))
            .column(Column::text("payload_ciphertext"))
            .column(Column::text("ciphertext"));
        table.apply_encryption();
        assert!(!table.column_named("id").unwrap().declared_encrypted());
        assert!(
            table
                .column_named("payload_ciphertext")
                .unwrap()
                .declared_encrypted()
        );
        assert!(
            table
                .column_named("ciphertext")
                .unwrap()
                .declared_encrypted()
        );
    }
}
