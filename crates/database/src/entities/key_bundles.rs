//! `key_bundles` table: public prekey material for one recipient key.

use sea_orm::entity::prelude::*;

/// Row of `key_bundles`.
///
/// Every column is public key material; there is no private key and no payload.
#[derive(Clone, Debug, DeriveEntityModel)]
#[sea_orm(table_name = "key_bundles")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub key_id: String,
    pub client_id: Option<Uuid>,
    pub identity_key: String,
    pub signed_prekey: String,
    pub prekey_signature: String,
    pub one_time_prekey: Option<String>,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
}

/// Relations of `key_bundles`; the store never joins through `client_id`.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
