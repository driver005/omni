use std::sync::Mutex;

use chrono::{Duration, Utc};
use contracts::MessageEnvelope;
use errors::AppError;

use crate::{LeasedMessage, MessageStore};

/// One stored message plus its lease bookkeeping.
#[derive(Debug, Clone)]
struct Entry {
    envelope: MessageEnvelope,
    lease_token: Option<String>,
    lease_until: Option<chrono::DateTime<Utc>>,
    attempts: u32,
    available_at: chrono::DateTime<Utc>,
    acked: bool,
}

/// Reference message store kept in memory.
///
/// Claim order is insertion order. A lease is live only while `lease_until` is in the future;
/// ack, nack and renew all reject stale tokens.
#[derive(Debug, Default)]
pub struct InMemoryMessageStore {
    entries: Mutex<Vec<Entry>>,
}

impl InMemoryMessageStore {
    /// Creates an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Vec<Entry>>, AppError> {
        self.entries
            .lock()
            .map_err(|_| AppError::internal("message store lock poisoned"))
    }

    fn live(entry: &Entry, token: &str, now: chrono::DateTime<Utc>) -> bool {
        !entry.acked
            && entry.lease_token.as_deref() == Some(token)
            && entry.lease_until.is_some_and(|until| until > now)
    }
}

#[async_trait::async_trait]
impl MessageStore for InMemoryMessageStore {
    async fn append(&self, envelope: MessageEnvelope) -> Result<(), AppError> {
        let mut entries = self.lock()?;
        if entries
            .iter()
            .any(|entry| entry.envelope.message_id == envelope.message_id)
        {
            return Ok(());
        }
        entries.push(Entry {
            envelope,
            lease_token: None,
            lease_until: None,
            attempts: 0,
            available_at: Utc::now(),
            acked: false,
        });
        Ok(())
    }

    async fn claim(
        &self,
        model: &str,
        _worker_id: &str,
        limit: usize,
        lease_seconds: i64,
    ) -> Result<Vec<LeasedMessage>, AppError> {
        let mut entries = self.lock()?;
        let now = Utc::now();
        let mut leased = Vec::new();

        for entry in entries.iter_mut() {
            if leased.len() >= limit {
                break;
            }
            if entry.acked || entry.envelope.model != model {
                continue;
            }
            if entry.available_at > now {
                continue;
            }
            if entry.lease_until.is_some_and(|until| until > now) {
                continue;
            }
            let token = uuid::Uuid::new_v4().to_string();
            let lease_until = now + Duration::seconds(lease_seconds.max(0));
            entry.lease_token = Some(token.clone());
            entry.lease_until = Some(lease_until);
            leased.push(LeasedMessage::new(
                token,
                entry.envelope.clone(),
                entry.attempts,
                lease_until,
                entry.available_at,
            ));
        }
        Ok(leased)
    }

    async fn ack(&self, message_id: &str, lease_token: &str) -> Result<bool, AppError> {
        let mut entries = self.lock()?;
        let now = Utc::now();
        for entry in entries.iter_mut() {
            if entry.envelope.message_id != message_id {
                continue;
            }
            if !Self::live(entry, lease_token, now) {
                return Ok(false);
            }
            entry.acked = true;
            entry.lease_token = None;
            entry.lease_until = None;
            return Ok(true);
        }
        Ok(false)
    }

    async fn nack(
        &self,
        message_id: &str,
        lease_token: &str,
        _error: &str,
    ) -> Result<bool, AppError> {
        let mut entries = self.lock()?;
        let now = Utc::now();
        for entry in entries.iter_mut() {
            if entry.envelope.message_id != message_id {
                continue;
            }
            if !Self::live(entry, lease_token, now) {
                return Ok(false);
            }
            entry.attempts = entry.attempts.saturating_add(1);
            entry.lease_token = None;
            entry.lease_until = None;
            entry.available_at = now;
            return Ok(true);
        }
        Ok(false)
    }

    async fn renew(
        &self,
        message_id: &str,
        lease_token: &str,
        lease_seconds: i64,
    ) -> Result<bool, AppError> {
        let mut entries = self.lock()?;
        let now = Utc::now();
        for entry in entries.iter_mut() {
            if entry.envelope.message_id != message_id {
                continue;
            }
            if !Self::live(entry, lease_token, now) {
                return Ok(false);
            }
            entry.lease_until = Some(now + Duration::seconds(lease_seconds.max(0)));
            return Ok(true);
        }
        Ok(false)
    }

    async fn count(&self, model: &str) -> Result<usize, AppError> {
        let entries = self.lock()?;
        Ok(entries
            .iter()
            .filter(|entry| !entry.acked && entry.envelope.model == model)
            .count())
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use contracts::MessageEnvelope;

    use super::InMemoryMessageStore;
    use crate::MessageStore;

    fn envelope(id: &str) -> MessageEnvelope {
        MessageEnvelope {
            message_id: id.to_owned(),
            model: "chat".to_owned(),
            recipient_key_id: "key-1".to_owned(),
            ciphertext: "cipher".to_owned(),
            created_at: Utc::now(),
        }
    }

    #[tokio::test]
    async fn append_is_idempotent_by_message_id() {
        let store = InMemoryMessageStore::new();
        store.append(envelope("m1")).await.expect("append");
        store.append(envelope("m1")).await.expect("append");

        assert_eq!(store.count("chat").await.expect("count"), 1);
    }

    #[tokio::test]
    async fn claimed_message_is_not_reclaimed_while_leased() {
        let store = InMemoryMessageStore::new();
        store.append(envelope("m1")).await.expect("append");

        assert_eq!(
            store
                .claim("chat", "w1", 10, 30)
                .await
                .expect("claim")
                .len(),
            1
        );
        assert!(
            store
                .claim("chat", "w2", 10, 30)
                .await
                .expect("claim")
                .is_empty()
        );
    }

    #[tokio::test]
    async fn renew_extends_the_live_lease() {
        let store = InMemoryMessageStore::new();
        store.append(envelope("m1")).await.expect("append");
        let claimed = store.claim("chat", "w1", 10, 30).await.expect("claim");

        assert!(
            store
                .renew("m1", claimed[0].lease_token(), 120)
                .await
                .expect("renew")
        );
        assert!(
            store
                .ack("m1", claimed[0].lease_token())
                .await
                .expect("ack")
        );
    }
}
