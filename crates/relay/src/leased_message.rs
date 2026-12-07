use chrono::{DateTime, Utc};
use contracts::MessageEnvelope;

/// One message handed to a worker under a lease.
///
/// The envelope's ciphertext is opaque; the relay stores and returns it verbatim.
#[derive(Debug, Clone)]
pub struct LeasedMessage {
    message_id: String,
    lease_token: String,
    envelope: MessageEnvelope,
    attempts: u32,
    lease_until: DateTime<Utc>,
    available_at: DateTime<Utc>,
}

impl LeasedMessage {
    /// Creates a lease view.
    #[must_use]
    pub fn new(
        lease_token: impl Into<String>,
        envelope: MessageEnvelope,
        attempts: u32,
        lease_until: DateTime<Utc>,
        available_at: DateTime<Utc>,
    ) -> Self {
        Self {
            message_id: envelope.message_id.clone(),
            lease_token: lease_token.into(),
            envelope,
            attempts,
            lease_until,
            available_at,
        }
    }

    /// Stored message id.
    #[must_use]
    pub fn message_id(&self) -> &str {
        &self.message_id
    }

    /// Opaque token that must be echoed on ack, nack and renew.
    #[must_use]
    pub fn lease_token(&self) -> &str {
        &self.lease_token
    }

    /// The stored envelope.
    #[must_use]
    pub fn envelope(&self) -> &MessageEnvelope {
        &self.envelope
    }

    /// Delivery attempts recorded so far.
    #[must_use]
    pub fn attempts(&self) -> u32 {
        self.attempts
    }

    /// Lease deadline.
    #[must_use]
    pub fn lease_until(&self) -> DateTime<Utc> {
        self.lease_until
    }

    /// Earliest time the message may be claimed again.
    #[must_use]
    pub fn available_at(&self) -> DateTime<Utc> {
        self.available_at
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use contracts::MessageEnvelope;

    use super::LeasedMessage;

    fn envelope() -> MessageEnvelope {
        MessageEnvelope {
            message_id: "m1".to_owned(),
            model: "chat".to_owned(),
            recipient_key_id: "key-1".to_owned(),
            ciphertext: "cipher".to_owned(),
            created_at: Utc::now(),
        }
    }

    #[test]
    fn lease_mirrors_envelope_id_and_token() {
        let now = Utc::now();
        let leased = LeasedMessage::new("lease-1", envelope(), 2, now, now);

        assert_eq!(leased.message_id(), "m1");
        assert_eq!(leased.lease_token(), "lease-1");
        assert_eq!(leased.attempts(), 2);
        assert_eq!(leased.envelope().ciphertext, "cipher");
    }
}
