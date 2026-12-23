//! The activity records a cleaning turn removed, by whole days: what `records_removed` counts
//! (CON-15.5, STO-8.5, ADM-7.16).

use ceyx_activity_log::day::{ExpiredDay, KeepingTime, expired_days};
use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::error::Failure;
use ceyx_storage::store::ObjectStore;

/// The days past their keeping time before a cleaning turn, whoever runs it: a server or
/// `ceyx storage clean`.
pub struct RemovedDays(Vec<ExpiredDay>);

impl RemovedDays {
    /// The days of `store` past `keep_days` on `clock`, before the turn.
    ///
    /// # Errors
    ///
    /// The failures of [`expired_days`]; [`Failure::internal`] under the least keeping time,
    /// which the configuration refuses (CFG-6.1).
    pub async fn before(
        store: &dyn ObjectStore,
        clock: &dyn Clock,
        keep_days: u32,
    ) -> Result<Self, Failure> {
        let keeping = KeepingTime::new(keep_days).ok_or_else(Failure::internal)?;
        expired_days(store, clock, keeping).await.map(Self)
    }

    /// The records of the days the turn removed whole: those of `store` with no object left.
    ///
    /// # Errors
    ///
    /// The failure of the store.
    pub async fn removed(&self, store: &dyn ObjectStore) -> Result<usize, Failure> {
        let mut removed = 0;
        for expired in &self.0 {
            let left = store.list(&format!("activity/{}/", expired.day)).await?;
            if left.is_empty() {
                removed += usize::try_from(expired.records).map_err(|_| Failure::internal())?;
            }
        }
        Ok(removed)
    }
}
