//! `join_children` table: child bookkeeping for one join node.

use sea_orm::entity::prelude::*;

/// Row of `join_children`.
#[derive(Clone, Debug, DeriveEntityModel)]
#[sea_orm(table_name = "join_children")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub execution_id: Uuid,
    pub node_id: String,
    pub child_node_id: String,
    pub status: String,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
}

/// Relations of `join_children`; lookups go through `(execution_id, node_id)`.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
