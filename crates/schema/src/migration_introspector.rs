use std::path::PathBuf;

use errors::AppError;

use crate::column::Column;
use crate::column_type::ColumnType;
use crate::schema_graph::SchemaGraph;
use crate::schema_introspector::SchemaIntrospector;
use crate::table::Table;

/// Introspects `CREATE TABLE` statements in a directory of SQL migrations.
///
/// This is the database-free path used by code generation and CI: the migrations are the
/// source of truth, so generated artifacts cannot drift from the schema that ships. It
/// understands the subset used by this workspace: one column per line, inline or table-level
/// primary keys, and constraint clauses on their own lines.
#[derive(Debug, Clone)]
pub struct MigrationIntrospector {
    directory: PathBuf,
}

impl MigrationIntrospector {
    /// Creates an introspector rooted at `directory`.
    #[must_use]
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    /// Parses tables out of one SQL document.
    #[must_use]
    pub fn parse(&self, sql: &str) -> Vec<Table> {
        let mut tables = Vec::new();
        let mut current: Option<(String, Vec<Column>, Vec<String>)> = None;

        for raw_line in sql.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with("--") {
                continue;
            }
            if let Some(rest) = line.strip_prefix("CREATE TABLE ") {
                let name = rest
                    .split(['(', ' '])
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .to_owned();
                current = Some((name, Vec::new(), Vec::new()));
                continue;
            }
            let Some((_, columns, primary_keys)) = current.as_mut() else {
                continue;
            };
            if line.starts_with(')') {
                let (name, columns, primary_keys) = current.take().expect("present");
                tables.push(self.finish_table(&name, columns, &primary_keys));
                continue;
            }
            if line.starts_with("PRIMARY KEY") {
                let inner = line
                    .trim_start_matches("PRIMARY KEY")
                    .trim()
                    .trim_start_matches('(')
                    .trim_end_matches([')', ','])
                    .to_owned();
                primary_keys.extend(inner.split(',').map(|part| part.trim().to_owned()));
                continue;
            }
            if line.starts_with("UNIQUE")
                || line.starts_with("CONSTRAINT")
                || line.starts_with("FOREIGN KEY")
                || line.starts_with("CHECK")
            {
                continue;
            }
            if let Some(column) = self.parse_column(line) {
                columns.push(column);
            }
        }

        tables
    }

    fn finish_table(&self, name: &str, columns: Vec<Column>, primary_keys: &[String]) -> Table {
        let mut table = Table::new(name);
        for mut column in columns {
            if column.is_primary_key() || primary_keys.iter().any(|key| key == column.name()) {
                column = column.primary_key();
            }
            table = table.column(column);
        }
        table
    }

    fn parse_column(&self, line: &str) -> Option<Column> {
        let cleaned = line.trim_end_matches(',').trim();
        let mut parts = cleaned.split_whitespace();
        let name = parts.next()?.trim_matches('"').to_owned();
        let sql_type = parts.next()?.to_owned();
        let upper = cleaned.to_uppercase();
        let primary_key = upper.contains("PRIMARY KEY");
        let nullable = !upper.contains("NOT NULL") && !primary_key;
        let mut column = Column::new(name.clone(), self.map_type(&sql_type)).nullable(nullable);
        if primary_key {
            column = column.primary_key();
        }
        if name.ends_with("_ciphertext") || name == "ciphertext" {
            column = column.encrypted();
        }
        Some(column)
    }

    fn map_type(&self, sql_type: &str) -> ColumnType {
        match sql_type.to_uppercase().as_str() {
            "UUID" => ColumnType::Uuid,
            "INTEGER" | "INT" | "INT4" => ColumnType::Integer,
            "BIGINT" | "INT8" => ColumnType::BigInteger,
            "BOOLEAN" | "BOOL" => ColumnType::Boolean,
            "TIMESTAMPTZ" | "TIMESTAMP" => ColumnType::TimestampTz,
            "JSON" | "JSONB" => ColumnType::Json,
            "BYTEA" => ColumnType::Bytea,
            _ => ColumnType::Text,
        }
    }
}

#[async_trait::async_trait]
impl SchemaIntrospector for MigrationIntrospector {
    async fn introspect(&self) -> Result<SchemaGraph, AppError> {
        let mut paths: Vec<PathBuf> = std::fs::read_dir(&self.directory)
            .map_err(|error| {
                AppError::Configuration(format!("{}: {error}", self.directory.display()))
            })?
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "sql"))
            .collect();
        paths.sort();
        let mut graph = SchemaGraph::new();
        for path in paths {
            let sql = std::fs::read_to_string(&path)
                .map_err(|error| AppError::Configuration(format!("{}: {error}", path.display())))?;
            for table in self.parse(&sql) {
                graph = graph.table(table);
            }
        }
        Ok(graph.normalized())
    }
}

#[cfg(test)]
mod tests {
    use super::MigrationIntrospector;

    const SQL: &str = "\
CREATE TABLE notes (
    id          UUID        PRIMARY KEY,
    title       TEXT        NOT NULL,
    payload_ciphertext TEXT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE edges (
    id UUID PRIMARY KEY,
    note_id UUID NOT NULL,
    branch_index INTEGER
);
";

    #[test]
    fn parses_tables_and_columns() {
        let introspector = MigrationIntrospector::new("/tmp");
        let tables = introspector.parse(SQL);
        assert_eq!(tables.len(), 2);
        assert_eq!(tables[0].name(), "notes");
        assert_eq!(tables[0].columns().len(), 4);
        assert!(
            tables[0]
                .column_named("id")
                .is_some_and(|c| c.is_primary_key())
        );
        assert!(
            tables[0]
                .column_named("payload_ciphertext")
                .is_some_and(|c| c.is_encrypted())
        );
        assert_eq!(tables[1].name(), "edges");
    }

    #[test]
    fn ciphertext_columns_are_marked() {
        let introspector = MigrationIntrospector::new("/tmp");
        let tables = introspector.parse(SQL);
        let title = tables[0].column_named("title").expect("title");
        assert!(!title.is_encrypted());
    }
}
