//! `messages` table: one opaque encrypted envelope queued for a recipient key.

use sea_orm::entity::prelude::*;

/// Row of `messages`.
///
/// `payload_ciphertext` is the sealed envelope; the store never sees plaintext.
#[derive(Clone, Debug, DeriveEntityModel)]
#[sea_orm(table_name = "messages")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub recipient_key_id: String,
    pub model: String,
    pub payload_ciphertext: String,
    pub attempt: i32,
    pub lease_until: Option<DateTimeUtc>,
    pub created_at: DateTimeUtc,
    pub delivered_at: Option<DateTimeUtc>,
    pub acked_at: Option<DateTimeUtc>,
}

/// Relations of `messages`; the table has no foreign keys.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
