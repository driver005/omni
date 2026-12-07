use chrono::{DateTime, Utc};
use errors::AppError;
use serde_json::Value;
use uuid::Uuid;

use crate::{EventKind, ExecutionEvent};

/// Builder for [`ExecutionEvent`].
///
/// The id defaults to a fresh UUIDv7, the payload to an empty object and the timestamp to
/// now. The execution id, sequence and kind are required.
#[derive(Debug)]
pub struct ExecutionEventBuilder {
    id: Option<Uuid>,
    execution_id: Option<Uuid>,
    sequence: Option<i64>,
    kind: Option<EventKind>,
    payload: Value,
    created_at: Option<DateTime<Utc>>,
}

impl Default for ExecutionEventBuilder {
    fn default() -> Self {
        Self {
            id: None,
            execution_id: None,
            sequence: None,
            kind: None,
            payload: Value::Object(serde_json::Map::new()),
            created_at: None,
        }
    }
}

impl ExecutionEventBuilder {
    /// Starts an empty builder with defaults applied.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the event id.
    #[must_use]
    pub fn id(mut self, value: Uuid) -> Self {
        self.id = Some(value);
        self
    }

    /// Sets the execution this event belongs to.
    #[must_use]
    pub fn execution_id(mut self, value: Uuid) -> Self {
        self.execution_id = Some(value);
        self
    }

    /// Sets the one-based sequence number.
    #[must_use]
    pub fn sequence(mut self, value: i64) -> Self {
        self.sequence = Some(value);
        self
    }

    /// Sets the event kind.
    #[must_use]
    pub fn kind(mut self, value: EventKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Sets the opaque payload.
    #[must_use]
    pub fn payload(mut self, value: Value) -> Self {
        self.payload = value;
        self
    }

    /// Sets the creation timestamp.
    #[must_use]
    pub fn created_at(mut self, value: DateTime<Utc>) -> Self {
        self.created_at = Some(value);
        self
    }

    /// Validates the required fields and builds the event.
    pub fn build(self) -> Result<ExecutionEvent, AppError> {
        let execution_id = self
            .execution_id
            .ok_or_else(|| AppError::bad_request("execution event execution_id is required"))?;
        let sequence = self
            .sequence
            .ok_or_else(|| AppError::bad_request("execution event sequence is required"))?;
        if sequence <= 0 {
            return Err(AppError::bad_request(
                "execution event sequence must be positive",
            ));
        }
        let kind = self
            .kind
            .ok_or_else(|| AppError::bad_request("execution event kind is required"))?;

        Ok(ExecutionEvent::new(
            self.id.unwrap_or_else(Uuid::now_v7),
            execution_id,
            sequence,
            kind,
            self.payload,
            self.created_at.unwrap_or_else(Utc::now),
        ))
    }
}
