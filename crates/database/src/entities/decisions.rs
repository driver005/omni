//! `decisions` table: the opaque routing decision produced by one node.

use sea_orm::entity::prelude::*;

/// Row of `decisions`.
#[derive(Clone, Debug, DeriveEntityModel)]
#[sea_orm(table_name = "decisions")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub execution_id: Uuid,
    pub node_id: String,
    pub decision_ciphertext: String,
    pub decision_key_id: Option<String>,
    pub created_at: DateTimeUtc,
}

/// Relations of `decisions`; callers filter by `execution_id`.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
