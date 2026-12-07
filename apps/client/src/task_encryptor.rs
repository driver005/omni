use contracts::PreKeyBundle;
use crypto::{KeyExchange, PublicKey};
use errors::AppError;
use signal::{PreKeyMessage, Session, StoredSessionBuilder, X3dh};
use uuid::Uuid;

use crate::client_identity::ClientIdentity;
use crate::http_transport::HttpTransport;

/// Seals a task input to a worker's published prekey bundle.
#[derive(Debug, Default, Clone, Copy)]
pub struct TaskEncryptor;

impl TaskEncryptor {
    /// Fetches the worker bundle, runs X3DH, and returns an encoded prekey message.
    pub async fn seal(
        &self,
        transport: &HttpTransport,
        identity: &ClientIdentity,
        worker_key_id: &str,
        plaintext: &str,
    ) -> Result<String, AppError> {
        let bundle: PreKeyBundle = transport
            .get_json(&format!("/v1/keys/{worker_key_id}"))
            .await?;
        let exchange = KeyExchange::new();
        let ephemeral = exchange.generate();
        let root = X3dh::new().initiator_secret(identity.identity(), &bundle, &ephemeral)?;
        let remote = PublicKey::from_base64(&bundle.signed_prekey)?;
        let session_id = Uuid::now_v7().to_string();
        let mut session = Session::initiator(
            &root,
            StoredSessionBuilder::new(&session_id).remote_ratchet(&remote),
        )?;
        let envelope = session.encrypt(plaintext.as_bytes())?;
        PreKeyMessage::new(
            session_id,
            identity.identity().public().encode(),
            exchange.public(&ephemeral).to_base64(),
            envelope,
        )
        .encode()
    }
}
