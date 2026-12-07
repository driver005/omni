//! `task_instances` table: one schedulable unit of work.

use sea_orm::entity::prelude::*;

/// Row of `task_instances`.
///
/// `input_ciphertext`/`output_ciphertext` are sealed payloads paired with their key ids;
/// `control_token` is routing control metadata, not content.
#[derive(Clone, Debug, DeriveEntityModel)]
#[sea_orm(table_name = "task_instances")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub workflow_id: Uuid,
    pub workflow_execution_id: Uuid,
    pub node_id: String,
    pub task_type: String,
    pub status: String,
    pub attempt: i32,
    pub max_attempts: i32,
    pub input_ciphertext: String,
    pub input_key_id: String,
    pub result_key_id: String,
    pub output_ciphertext: Option<String>,
    pub output_key_id: Option<String>,
    pub control_token: Option<Json>,
    pub lease_until: Option<DateTimeUtc>,
    pub worker_id: Option<String>,
    pub error_code: Option<String>,
    pub available_at: Option<DateTimeUtc>,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
    pub branch_index: Option<i32>,
    pub join_node_id: Option<String>,
    pub iteration: i32,
}

/// Relations of `task_instances`; lookups go through the indexed id columns.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
