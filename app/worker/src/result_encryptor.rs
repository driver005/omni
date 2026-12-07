//! Encrypts task results to the requesting client's published prekey bundle.

use std::sync::Arc;

use contracts::PreKeyBundle;
use crypto::{KeyExchange, PublicKey};
use errors::{AppError, ErrorKind};
use signal::{PreKeyMessage, Session, StoredSessionBuilder, X3dh};

use crate::worker_identity::WorkerIdentity;

/// Initiator side of a fresh X3DH handshake for each result.
pub struct ResultEncryptor {
    identity: Arc<WorkerIdentity>,
    engine_url: String,
    api_token: String,
}

impl ResultEncryptor {
    /// Builds an encryptor that authenticates with the worker identity.
    #[must_use]
    pub fn new(
        identity: Arc<WorkerIdentity>,
        engine_url: impl Into<String>,
        api_token: impl Into<String>,
    ) -> Self {
        Self {
            identity,
            engine_url: engine_url.into().trim_end_matches('/').to_owned(),
            api_token: api_token.into(),
        }
    }

    /// Fetches the client bundle, opens a fresh session, and seals `plaintext`.
    ///
    /// The returned string is an encoded [`PreKeyMessage`] carrying the worker's
    /// identity, a fresh X3DH ephemeral key, the session id, and the ratcheted envelope.
    pub async fn seal(
        &self,
        http: &reqwest::Client,
        client_key_id: &str,
        plaintext: &str,
    ) -> Result<String, AppError> {
        if client_key_id.trim().is_empty() {
            return Err(AppError::bad_request("result key id is required"));
        }
        let url = format!("{}/v1/keys/{client_key_id}", self.engine_url);
        let mut request = http.get(&url);
        if !self.api_token.is_empty() {
            request = request.bearer_auth(&self.api_token);
        }
        let response = request
            .send()
            .await
            .map_err(|error| AppError::request(ErrorKind::Unavailable, error.to_string()))?;
        if !response.status().is_success() {
            return Err(AppError::request(
                ErrorKind::Unavailable,
                format!(
                    "fetching key {client_key_id} returned {}",
                    response.status()
                ),
            ));
        }
        let bundle: PreKeyBundle = response.json().await.map_err(AppError::internal)?;
        self.encrypt_with_bundle(&bundle, plaintext)
    }

    fn encrypt_with_bundle(
        &self,
        bundle: &PreKeyBundle,
        plaintext: &str,
    ) -> Result<String, AppError> {
        let exchange = KeyExchange::new();
        let ephemeral = exchange.generate();
        let root = X3dh::new().initiator_secret(self.identity.identity(), bundle, &ephemeral)?;
        let remote = PublicKey::from_base64(&bundle.signed_prekey)?;
        let session_id = uuid::Uuid::new_v4().to_string();
        let mut session = Session::initiator(
            &root,
            StoredSessionBuilder::new(session_id.clone()).remote_ratchet(&remote),
        )?;
        let envelope = session.encrypt(plaintext.as_bytes())?;
        PreKeyMessage::new(
            session_id,
            self.identity.identity().public().encode(),
            exchange.public(&ephemeral).to_base64(),
            envelope,
        )
        .encode()
    }
}

impl std::fmt::Debug for ResultEncryptor {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ResultEncryptor")
            .field("key_id", &self.identity.key_id())
            .field("engine_url", &self.engine_url)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use signal::{PreKeyMessage, Session, StoredSessionBuilder, X3dh};

    use super::ResultEncryptor;
    use crate::worker_identity::WorkerIdentity;

    #[test]
    fn encryptor_builds_pre_key_message_client_can_decrypt() {
        let worker = Arc::new(WorkerIdentity::generate("worker-a").expect("worker identity"));
        let client = WorkerIdentity::generate("client-b").expect("client identity");
        let encryptor = ResultEncryptor::new(Arc::clone(&worker), "http://127.0.0.1:8080", "");
        let encoded = encryptor
            .encrypt_with_bundle(client.bundle(), "result payload")
            .expect("encrypt");
        let message = PreKeyMessage::decode(&encoded).expect("decode");
        assert!(!message.session_id().is_empty());
        assert_eq!(
            message.identity_key(),
            worker.identity().public().encode().as_str()
        );

        let root = X3dh::new()
            .responder_secret(
                client.identity(),
                client.signed_pre_key(),
                Some(client.one_time_pre_key()),
                &message.initiator_identity().expect("initiator identity"),
                &message.ephemeral().expect("ephemeral key"),
            )
            .expect("responder root");
        let mut session = Session::responder(
            &root,
            StoredSessionBuilder::new(message.session_id()).signed_pre_key(client.signed_pre_key()),
        )
        .expect("responder session");
        let plaintext = session.decrypt(message.envelope()).expect("decrypt");
        assert_eq!(plaintext, b"result payload");
    }
}
