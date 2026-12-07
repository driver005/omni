use errors::AppError;
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement};

/// Rebuilds the daily rollups from lifecycle status.
///
/// Each pass recomputes every day and merchant so a missed pass is self-healing. Only counts are
/// stored: no amount, destination or payload column is read.
pub struct RollupStore {
    connection: DatabaseConnection,
}

impl RollupStore {
    /// Wraps a SeaORM connection.
    #[must_use]
    pub fn new(connection: DatabaseConnection) -> Self {
        Self { connection }
    }

    /// Runs one full rollup pass and returns how many rows were written.
    ///
    /// # Errors
    ///
    /// Returns a storage error when any statement fails.
    pub async fn refresh(&self) -> Result<u64, AppError> {
        let mut written = 0_u64;
        for statement in [PAYMENT_ROLLUP_SQL, REFUND_ROLLUP_SQL, PAYOUT_ROLLUP_SQL] {
            let result = self
                .connection
                .execute(Statement::from_sql_and_values(
                    DbBackend::Postgres,
                    statement,
                    Vec::<sea_orm::Value>::new(),
                ))
                .await
                .map_err(|error| AppError::Storage(error.to_string()))?;
            written = written.saturating_add(result.rows_affected());
        }
        Ok(written)
    }
}

const PAYMENT_ROLLUP_SQL: &str = "\
INSERT INTO analytics_daily_rollups (day, merchant_id, metric, event_count, updated_at)
SELECT created_at::date, merchant_id, 'payment.' || status, count(*), now()
FROM payment_intents
GROUP BY 1, 2, 3
ON CONFLICT (day, merchant_id, metric)
DO UPDATE SET event_count = EXCLUDED.event_count, updated_at = now()";

const REFUND_ROLLUP_SQL: &str = "\
INSERT INTO analytics_daily_rollups (day, merchant_id, metric, event_count, updated_at)
SELECT created_at::date, merchant_id, 'refund.' || status, count(*), now()
FROM refunds
GROUP BY 1, 2, 3
ON CONFLICT (day, merchant_id, metric)
DO UPDATE SET event_count = EXCLUDED.event_count, updated_at = now()";

const PAYOUT_ROLLUP_SQL: &str = "\
INSERT INTO analytics_daily_rollups (day, merchant_id, metric, event_count, updated_at)
SELECT created_at::date, merchant_id, 'payout.' || status, count(*), now()
FROM payouts
GROUP BY 1, 2, 3
ON CONFLICT (day, merchant_id, metric)
DO UPDATE SET event_count = EXCLUDED.event_count, updated_at = now()";

#[cfg(test)]
mod tests {
    use super::{PAYMENT_ROLLUP_SQL, PAYOUT_ROLLUP_SQL, REFUND_ROLLUP_SQL};

    #[test]
    fn rollups_read_status_only() {
        for statement in [PAYMENT_ROLLUP_SQL, REFUND_ROLLUP_SQL, PAYOUT_ROLLUP_SQL] {
            for forbidden in ["ciphertext", "amount", "currency", "destination", "payload"] {
                assert!(
                    !statement.contains(forbidden),
                    "rollup reads {forbidden}: {statement}"
                );
            }
            assert!(statement.contains("ON CONFLICT (day, merchant_id, metric)"));
        }
    }

    #[test]
    fn metrics_are_namespaced_by_domain() {
        assert!(PAYMENT_ROLLUP_SQL.contains("'payment.'"));
        assert!(REFUND_ROLLUP_SQL.contains("'refund.'"));
        assert!(PAYOUT_ROLLUP_SQL.contains("'payout.'"));
    }
}
