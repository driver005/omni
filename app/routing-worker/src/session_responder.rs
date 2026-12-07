//! Opens inbound prekey messages addressed to the worker identity.

use errors::AppError;
use signal::{PreKeyMessage, Session, StoredSessionBuilder, X3dh};

use crate::worker_identity::WorkerIdentity;

/// Responder side of the X3DH handshake plus session bootstrap.
#[derive(Debug, Default, Clone, Copy)]
pub struct SessionResponder;

impl SessionResponder {
    /// Creates the responder.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Decodes `ciphertext`, derives the responder root, and decrypts the payload.
    ///
    /// Returns the initiator-chosen session id, the plaintext, and the open session so the
    /// caller can persist it or reply on the same ratchet.
    pub fn open(
        &self,
        identity: &WorkerIdentity,
        ciphertext: &str,
    ) -> Result<(String, String, Session), AppError> {
        let message = PreKeyMessage::decode(ciphertext)?;
        let root = X3dh::new().responder_secret(
            identity.identity(),
            identity.signed_pre_key(),
            Some(identity.one_time_pre_key()),
            &message.initiator_identity()?,
            &message.ephemeral()?,
        )?;
        let mut session = Session::responder(
            &root,
            StoredSessionBuilder::new(message.session_id())
                .signed_pre_key(identity.signed_pre_key()),
        )?;
        let plaintext = String::from_utf8(session.decrypt(message.envelope())?)
            .map_err(|error| AppError::Crypto(format!("plaintext is not valid UTF-8: {error}")))?;
        Ok((message.session_id().to_owned(), plaintext, session))
    }
}

#[cfg(test)]
mod tests {
    use crypto::{KeyExchange, PublicKey};
    use signal::{PreKeyMessage, Session, StoredSessionBuilder, X3dh};

    use super::SessionResponder;
    use crate::worker_identity::WorkerIdentity;

    #[test]
    fn responder_decrypts_initiator_pre_key_message() {
        let responder = WorkerIdentity::generate("worker-a").expect("responder identity");
        let initiator = WorkerIdentity::generate("client-b").expect("initiator identity");
        let exchange = KeyExchange::new();
        let ephemeral = exchange.generate();
        let root = X3dh::new()
            .initiator_secret(initiator.identity(), responder.bundle(), &ephemeral)
            .expect("initiator root");
        let remote =
            PublicKey::from_base64(&responder.bundle().signed_prekey).expect("signed prekey");
        let mut session = Session::initiator(
            &root,
            StoredSessionBuilder::new("session-1").remote_ratchet(&remote),
        )
        .expect("initiator session");
        let envelope = session.encrypt(b"hello").expect("encrypt");
        let message = PreKeyMessage::new(
            "session-1",
            initiator.identity().public().encode(),
            exchange.public(&ephemeral).to_base64(),
            envelope,
        )
        .encode()
        .expect("prekey message");

        let (session_id, plaintext, _session) = SessionResponder::new()
            .open(&responder, &message)
            .expect("open");
        assert_eq!(session_id, "session-1");
        assert_eq!(plaintext, "hello");
    }
}
