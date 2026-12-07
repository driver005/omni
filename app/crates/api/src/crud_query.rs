use errors::AppError;

use crate::generated_tables::{GeneratedColumn, GeneratedTable};

/// Sort request for one column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortSpec {
    column: String,
    descending: bool,
}

impl SortSpec {
    /// Parses `column` or `-column`.
    fn parse(table: &GeneratedTable, value: &str) -> Result<Self, AppError> {
        let (name, descending) = value
            .strip_prefix('-')
            .map_or((value, false), |rest| (rest, true));
        Self::resolve_column(table, name)?;
        Ok(Self {
            column: name.to_owned(),
            descending,
        })
    }

    fn resolve_column<'a>(
        table: &'a GeneratedTable,
        name: &str,
    ) -> Result<&'a GeneratedColumn, AppError> {
        let column = table
            .columns
            .iter()
            .find(|column| column.name == name)
            .ok_or_else(|| AppError::bad_request(format!("unknown column {name}")))?;
        if column.encrypted {
            return Err(AppError::bad_request(format!(
                "column {name} is not sortable"
            )));
        }
        Ok(column)
    }

    /// Column name.
    #[must_use]
    pub fn column(&self) -> &str {
        &self.column
    }

    /// Whether the sort is descending.
    #[must_use]
    pub fn descending(&self) -> bool {
        self.descending
    }
}

/// Parsed list request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListQuery {
    filters: Vec<(String, String)>,
    sort: Option<SortSpec>,
    limit: i64,
    offset: i64,
}

impl ListQuery {
    /// Validates filters and sort against the generated table.
    pub fn new(
        table: &GeneratedTable,
        filters: Vec<(String, String)>,
        sort: Option<String>,
        limit: i64,
        offset: i64,
    ) -> Result<Self, AppError> {
        for (name, _) in &filters {
            let column = table
                .columns
                .iter()
                .find(|column| column.name == *name)
                .ok_or_else(|| AppError::bad_request(format!("unknown filter column {name}")))?;
            if column.encrypted {
                return Err(AppError::bad_request(format!(
                    "column {name} is not filterable"
                )));
            }
        }
        let sort = sort
            .as_deref()
            .map(|value| SortSpec::parse(table, value))
            .transpose()?;
        Ok(Self {
            filters,
            sort,
            limit: limit.clamp(1, 100),
            offset: offset.max(0),
        })
    }

    /// Filters as column/value pairs.
    #[must_use]
    pub fn filters(&self) -> &[(String, String)] {
        &self.filters
    }

    /// Sort specification, if any.
    #[must_use]
    pub fn sort(&self) -> Option<&SortSpec> {
        self.sort.as_ref()
    }

    /// Row limit.
    #[must_use]
    pub fn limit(&self) -> i64 {
        self.limit
    }

    /// Row offset.
    #[must_use]
    pub fn offset(&self) -> i64 {
        self.offset
    }
}

/// Builds generated CRUD SQL from validated metadata.
#[derive(Debug, Default, Clone, Copy)]
pub struct CrudSql;

impl CrudSql {
    /// Builds the list query and its filter bind values.
    pub fn list(
        &self,
        table: &GeneratedTable,
        query: &ListQuery,
    ) -> Result<(String, Vec<Option<String>>), AppError> {
        let mut values = Vec::new();
        let mut predicates = Vec::new();
        for (name, value) in query.filters() {
            let column = SortSpec::resolve_column(table, name)?;
            values.push(Some(value.clone()));
            predicates.push(format!(
                "\"{}\" = ${}::{}",
                column.name,
                values.len(),
                column.type_tag
            ));
        }
        let sort = query.sort();
        let (sort_column, direction) = match sort {
            Some(spec) => (
                spec.column(),
                if spec.descending() { "DESC" } else { "ASC" },
            ),
            None => (table.primary_key, "ASC"),
        };
        let limit_placeholder = values.len() + 1;
        let offset_placeholder = values.len() + 2;
        let mut sql = format!("SELECT to_jsonb(t) FROM \"{}\" AS t", table.name);
        if !predicates.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&predicates.join(" AND "));
        }
        sql.push_str(&format!(
            " ORDER BY \"{sort_column}\" {direction} LIMIT ${limit_placeholder} OFFSET ${offset_placeholder}"
        ));
        Ok((sql, values))
    }
}

#[cfg(test)]
mod tests {
    use crate::crud_query::{CrudSql, ListQuery};
    use crate::generated_tables::{GeneratedColumn, GeneratedTable};

    static COLUMNS: &[GeneratedColumn] = &[
        GeneratedColumn {
            name: "id",
            type_tag: "uuid",
            encrypted: false,
            primary_key: true,
            nullable: false,
        },
        GeneratedColumn {
            name: "name",
            type_tag: "text",
            encrypted: false,
            primary_key: false,
            nullable: false,
        },
        GeneratedColumn {
            name: "created_at",
            type_tag: "timestamptz",
            encrypted: false,
            primary_key: false,
            nullable: false,
        },
        GeneratedColumn {
            name: "payload_ciphertext",
            type_tag: "text",
            encrypted: true,
            primary_key: false,
            nullable: false,
        },
    ];

    static TABLE: GeneratedTable = GeneratedTable {
        name: "clients",
        primary_key: "id",
        columns: COLUMNS,
    };

    #[test]
    fn rejects_unknown_and_encrypted_filters() {
        assert!(ListQuery::new(&TABLE, vec![("nope".into(), "x".into())], None, 10, 0).is_err());
        assert!(
            ListQuery::new(
                &TABLE,
                vec![("payload_ciphertext".into(), "x".into())],
                None,
                10,
                0
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_encrypted_sort() {
        assert!(
            ListQuery::new(&TABLE, Vec::new(), Some("payload_ciphertext".into()), 10, 0).is_err()
        );
    }

    #[test]
    fn builds_filters_ordering_and_paging() {
        let query = ListQuery::new(
            &TABLE,
            vec![("name".into(), "acme".into())],
            Some("-created_at".into()),
            10,
            5,
        )
        .expect("query");
        let (sql, values) = CrudSql.list(&TABLE, &query).expect("sql");
        assert!(sql.contains("\"name\" = $1::text"));
        assert!(sql.contains("ORDER BY \"created_at\" DESC"));
        assert!(sql.contains("LIMIT $2 OFFSET $3"));
        assert_eq!(values, vec![Some("acme".to_owned())]);
    }

    #[test]
    fn defaults_to_primary_key_order() {
        let query = ListQuery::new(&TABLE, Vec::new(), None, 10, 0).expect("query");
        let (sql, values) = CrudSql.list(&TABLE, &query).expect("sql");
        assert!(sql.contains("ORDER BY \"id\" ASC"));
        assert!(values.is_empty());
    }
}
