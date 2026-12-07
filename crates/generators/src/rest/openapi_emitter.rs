use errors::AppError;
use serde_json::{Map, Value, json};

use crate::column_type::ColumnType;
use crate::generate_options::GenerateOptions;
use crate::rest::header::GeneratedHeader;
use crate::rest::naming::Naming;
use crate::schema_column::SchemaColumn;
use crate::schema_graph::SchemaGraph;
use crate::schema_table::SchemaTable;

/// Emits `generated/openapi.json`: an OpenAPI 3.1 document for the generated REST surface.
///
/// Encrypted columns are marked `x-encrypted: true`, `readOnly: true`, and are excluded from
/// every query, filter, sort, and write-request schema.
#[derive(Debug, Clone, Copy, Default)]
pub struct OpenApiEmitter;

impl OpenApiEmitter {
    /// Builds the emitter.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Renders the OpenAPI document as pretty-printed JSON.
    ///
    /// # Errors
    ///
    /// Returns an internal error if serialisation fails.
    pub fn emit(
        &self,
        graph: &SchemaGraph,
        options: &GenerateOptions,
        header: &GeneratedHeader,
    ) -> Result<String, AppError> {
        let naming = Naming::new();
        let mut paths = Map::new();
        let mut schemas = Map::new();

        for table in graph.tables() {
            let type_name = naming.type_name(table.name());
            let create_name = naming.create_type_name(table.name());
            let patch_name = naming.patch_type_name(table.name());

            schemas.insert(type_name.clone(), self.row_schema(table));
            schemas.insert(create_name.clone(), self.create_schema(table));
            schemas.insert(patch_name.clone(), self.patch_schema(table));

            let collection = options.route_path(table.name());
            let item = format!("{collection}/{{id}}");
            let row_ref = format!("#/components/schemas/{type_name}");
            let create_ref = format!("#/components/schemas/{create_name}");
            let patch_ref = format!("#/components/schemas/{patch_name}");
            let tag = table.name().to_owned();

            let mut collection_path = Map::new();
            collection_path.insert(
                "get".to_owned(),
                self.list_operation(table, &tag, &row_ref, &naming),
            );
            collection_path.insert(
                "post".to_owned(),
                self.create_operation(table, &tag, &create_ref, &row_ref),
            );
            paths.insert(collection, Value::Object(collection_path));

            let mut item_path = Map::new();
            item_path.insert(
                "get".to_owned(),
                self.item_operation(&naming, "get", table, &tag, &row_ref, None),
            );
            item_path.insert(
                "patch".to_owned(),
                self.item_operation(&naming, "patch", table, &tag, &row_ref, Some(&patch_ref)),
            );
            item_path.insert(
                "delete".to_owned(),
                self.delete_operation(&naming, table, &tag),
            );
            paths.insert(item.clone(), Value::Object(item_path));
            paths.insert(
                format!("{item}/claim"),
                json!({ "post": self.action_operation(&naming, "claim", table, &tag, &row_ref) }),
            );
            paths.insert(
                format!("{item}/result"),
                json!({ "post": self.action_operation(&naming, "result", table, &tag, &row_ref) }),
            );
        }

        let mut components = Map::new();
        components.insert("schemas".to_owned(), Value::Object(schemas));

        let version = &header.contract_hash()[..header.contract_hash().len().min(12)];
        let document = json!({
            "openapi": "3.1.0",
            "x-generated-by": header.json_marker(),
            "info": {
                "title": format!("{} API", options.crate_name()),
                "version": version,
                "description": "Generated REST surface. Encrypted columns are output-only.",
            },
            "servers": [{ "url": options.base_path() }],
            "paths": Value::Object(paths),
            "components": Value::Object(components),
        });

        serde_json::to_string_pretty(&document)
            .map_err(|error| AppError::Internal(error.to_string()))
    }

    /// Schema for one column; encrypted columns are opaque read-only strings.
    fn column_schema(&self, column: &SchemaColumn) -> Value {
        if column.is_encrypted() {
            return json!({
                "type": "string",
                "x-encrypted": true,
                "readOnly": true,
                "description": "Ciphertext. Output only; never accepted in filters or write payloads.",
            });
        }
        match column.column_type() {
            ColumnType::Uuid | ColumnType::Text | ColumnType::Bytea => json!({ "type": "string" }),
            ColumnType::Timestamp => json!({ "type": "string", "format": "date-time" }),
            ColumnType::Integer | ColumnType::BigInteger => {
                json!({ "type": "integer", "format": "int64" })
            }
            ColumnType::Float => json!({ "type": "number", "format": "double" }),
            ColumnType::Boolean => json!({ "type": "boolean" }),
            ColumnType::Json => json!({
                "type": ["object", "array", "string", "number", "boolean", "null"],
            }),
        }
    }

    /// Schema carrying nullability for one column.
    fn nullable_column_schema(&self, column: &SchemaColumn) -> Value {
        let mut schema = self.column_schema(column);
        if column.is_nullable()
            && !column.is_encrypted()
            && let Some(type_value) = schema
                .get("type")
                .and_then(Value::as_str)
                .map(str::to_owned)
        {
            schema["type"] = Value::Array(vec![
                Value::String(type_value),
                Value::String("null".to_owned()),
            ]);
        }
        schema
    }

    /// Response schema for one row.
    fn row_schema(&self, table: &SchemaTable) -> Value {
        let mut properties = Map::new();
        let mut required = Vec::new();
        for column in table.columns() {
            properties.insert(
                column.name().to_owned(),
                self.nullable_column_schema(column),
            );
            if !column.is_nullable() {
                required.push(Value::String(column.name().to_owned()));
            }
        }
        let mut schema = json!({
            "type": "object",
            "properties": Value::Object(properties),
            "required": required,
        });
        if !table.foreign_keys().is_empty() {
            let relations: Vec<Value> = table
                .foreign_keys()
                .iter()
                .map(|key| {
                    json!({
                        "column": key.column(),
                        "table": key.table(),
                        "ref_column": key.ref_column(),
                    })
                })
                .collect();
            schema["x-relations"] = Value::Array(relations);
        }
        schema
    }

    /// Request schema for `POST`, excluding encrypted and server-generated columns.
    fn create_schema(&self, table: &SchemaTable) -> Value {
        let mut properties = Map::new();
        let mut required = Vec::new();
        for column in table.writable_columns() {
            properties.insert(
                column.name().to_owned(),
                self.nullable_column_schema(column),
            );
            if !column.is_nullable() {
                required.push(Value::String(column.name().to_owned()));
            }
        }
        json!({
            "type": "object",
            "properties": Value::Object(properties),
            "required": required,
            "additionalProperties": false,
        })
    }

    /// Request schema for `PATCH`: every writable column optional.
    fn patch_schema(&self, table: &SchemaTable) -> Value {
        let mut properties = Map::new();
        for column in table.writable_columns() {
            properties.insert(
                column.name().to_owned(),
                self.nullable_column_schema(column),
            );
        }
        json!({
            "type": "object",
            "properties": Value::Object(properties),
            "additionalProperties": false,
        })
    }

    /// Query parameters: pagination, exact-match filters, and sort keys.
    ///
    /// Filters and sort keys are built only from `table.query_columns()`, which excludes
    /// encrypted columns.
    fn query_parameters(&self, table: &SchemaTable) -> Vec<Value> {
        let mut params = vec![
            json!({
                "name": "limit",
                "in": "query",
                "required": false,
                "schema": { "type": "integer", "format": "int32", "minimum": 1, "maximum": 1000 },
            }),
            json!({
                "name": "offset",
                "in": "query",
                "required": false,
                "schema": { "type": "integer", "format": "int64", "minimum": 0 },
            }),
        ];
        let filterable = table.query_columns();
        for column in &filterable {
            params.push(json!({
                "name": column.name(),
                "in": "query",
                "required": false,
                "description": "Exact-match filter.",
                "schema": self.nullable_column_schema(column),
            }));
        }
        let sortable: Vec<Value> = filterable
            .iter()
            .map(|column| Value::String(column.name().to_owned()))
            .collect();
        params.push(json!({
            "name": "sort",
            "in": "query",
            "required": false,
            "description": "Column to order by; prefix with '-' for descending.",
            "schema": { "type": "string", "enum": sortable },
        }));
        params
    }

    /// `GET /{table}` operation.
    fn list_operation(
        &self,
        table: &SchemaTable,
        tag: &str,
        row_ref: &str,
        naming: &Naming,
    ) -> Value {
        json!({
            "tags": [tag],
            "operationId": naming.method("list", table.name()),
            "summary": format!("List {}", table.name()),
            "parameters": self.query_parameters(table),
            "responses": {
                "200": {
                    "description": "Rows matching the filters.",
                    "content": { "application/json": { "schema": {
                        "type": "array",
                        "items": { "$ref": row_ref },
                    } } },
                },
                "400": self.error_response("Invalid filter or pagination."),
            },
        })
    }

    /// `POST /{table}` operation.
    fn create_operation(
        &self,
        table: &SchemaTable,
        tag: &str,
        create_ref: &str,
        row_ref: &str,
    ) -> Value {
        let naming = Naming::new();
        json!({
            "tags": [tag],
            "operationId": naming.method("create", table.name()),
            "summary": format!("Create a row in {}", table.name()),
            "requestBody": {
                "required": true,
                "content": { "application/json": { "schema": { "$ref": create_ref } } },
            },
            "responses": {
                "201": {
                    "description": "Created row, including output-only columns.",
                    "content": { "application/json": { "schema": { "$ref": row_ref } } },
                },
                "400": self.error_response("Invalid payload."),
                "422": self.error_response("Payload failed validation."),
            },
        })
    }

    /// `GET`/`PATCH` on one row.
    fn item_operation(
        &self,
        naming: &Naming,
        verb: &str,
        table: &SchemaTable,
        tag: &str,
        row_ref: &str,
        body_ref: Option<&str>,
    ) -> Value {
        let mut operation = json!({
            "tags": [tag],
            "operationId": naming.item_method(verb, table.name()),
            "summary": format!("{verb} one row of {}", table.name()),
            "parameters": [self.id_parameter(table)],
            "responses": {
                "200": {
                    "description": "Row, including output-only columns.",
                    "content": { "application/json": { "schema": { "$ref": row_ref } } },
                },
                "404": self.error_response("Row not found."),
            },
        });
        if let Some(body_ref) = body_ref
            && let Some(object) = operation.as_object_mut()
        {
            object.insert(
                "requestBody".to_owned(),
                json!({
                    "required": true,
                    "content": { "application/json": { "schema": { "$ref": body_ref } } },
                }),
            );
            if let Some(responses) = object.get_mut("responses").and_then(Value::as_object_mut) {
                responses.insert("400".to_owned(), self.error_response("Invalid payload."));
            }
        }
        operation
    }

    /// `DELETE` on one row.
    fn delete_operation(&self, naming: &Naming, table: &SchemaTable, tag: &str) -> Value {
        json!({
            "tags": [tag],
            "operationId": naming.item_method("delete", table.name()),
            "summary": format!("Delete one row of {}", table.name()),
            "parameters": [self.id_parameter(table)],
            "responses": {
                "204": { "description": "Deleted." },
                "404": self.error_response("Row not found."),
            },
        })
    }

    /// Custom worker action (`claim` / `result`) on one row.
    fn action_operation(
        &self,
        naming: &Naming,
        action: &str,
        table: &SchemaTable,
        tag: &str,
        row_ref: &str,
    ) -> Value {
        json!({
            "tags": [tag],
            "operationId": naming.item_method(action, table.name()),
            "summary": format!("{action} action for one row of {}", table.name()),
            "parameters": [self.id_parameter(table)],
            "requestBody": {
                "required": false,
                "content": { "application/json": { "schema": { "type": "object" } } },
            },
            "responses": {
                "200": {
                    "description": "Action result.",
                    "content": { "application/json": { "schema": { "$ref": row_ref } } },
                },
                "404": self.error_response("Row not found."),
                "409": self.error_response("Action conflicts with the current state."),
            },
        })
    }

    /// Path parameter carrying the table primary key.
    fn id_parameter(&self, table: &SchemaTable) -> Value {
        json!({
            "name": "id",
            "in": "path",
            "required": true,
            "description": format!("Primary key ({}) of the row.", table.key_name()),
            "schema": { "type": "string" },
        })
    }

    /// Standard error envelope response.
    fn error_response(&self, description: &str) -> Value {
        json!({
            "description": description,
            "content": { "application/json": { "schema": {
                "type": "object",
                "properties": { "error": { "type": "string" } },
                "required": ["error"],
            } } },
        })
    }
}
