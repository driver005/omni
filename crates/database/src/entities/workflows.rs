//! `workflows` table: one versioned workflow definition per `(name, version)`.

use sea_orm::entity::prelude::*;

/// Row of `workflows`.
///
/// `definition_ciphertext` holds the definition envelope produced by the store.
#[derive(Clone, Debug, DeriveEntityModel)]
#[sea_orm(table_name = "workflows")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub name: String,
    pub version: i32,
    pub definition_ciphertext: String,
    pub definition_key_id: Option<String>,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
}

/// Relations of `workflows`; children point back with their own foreign keys.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
