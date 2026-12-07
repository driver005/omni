//! `edges` table: directed control-flow edges of a workflow definition.

use sea_orm::entity::prelude::*;

/// Row of `edges`.
#[derive(Clone, Debug, DeriveEntityModel)]
#[sea_orm(table_name = "edges")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub workflow_id: Uuid,
    pub from_node: String,
    pub to_node: String,
    pub branch_index: Option<i32>,
    pub created_at: DateTimeUtc,
}

/// Relations of `edges`; callers filter by `workflow_id`.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
