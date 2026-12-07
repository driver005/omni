use errors::AppError;
use signal::{PreKeyMessage, Session, StoredSessionBuilder, X3dh};

use crate::client_identity::ClientIdentity;

/// Opens a worker result sealed to this client's prekey bundle.
#[derive(Debug, Default, Clone, Copy)]
pub struct ResultDecryptor;

impl ResultDecryptor {
    /// Decodes the prekey message, derives the responder root, and decrypts the payload.
    pub fn open(&self, identity: &ClientIdentity, ciphertext: &str) -> Result<String, AppError> {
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
        let plaintext = session.decrypt(message.envelope())?;
        String::from_utf8(plaintext)
            .map_err(|error| AppError::Crypto(format!("result is not UTF-8: {error}")))
    }
}
