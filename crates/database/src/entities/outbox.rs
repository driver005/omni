//! `outbox` table: transactional events awaiting dispatch.

use sea_orm::entity::prelude::*;

/// Row of `outbox`.
///
/// `payload_ciphertext` stays opaque; the relay only routes by `topic`.
#[derive(Clone, Debug, DeriveEntityModel)]
#[sea_orm(table_name = "outbox")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub topic: String,
    pub payload_ciphertext: String,
    pub created_at: DateTimeUtc,
    pub dispatched_at: Option<DateTimeUtc>,
}

/// Relations of `outbox`; the table is standalone.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
