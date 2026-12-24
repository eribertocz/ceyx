//! The close of a day of the activity log (STO-8.3), measured on the day the data was written:
//! every act on its folders, thousands of them. Its time must grow with the acts of the day and
//! never with their square (PRF-1.15), which this record would show at once.

use std::collections::BTreeSet;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::Failure;
use ceyx_crypto::SigningKey;
use ceyx_maintenance::{DayClosed, MaintenanceSettings, Turns};
use ceyx_storage::store::{ObjectName, ObjectStore};

use crate::installation::provider::KEY;
use crate::library::{LibraryServer, NoneCondemned, kept};
use crate::measured::{Measured, RUNS};
use crate::people::configuration;

/// What the close of a day writes: the joined day and its digest, and the step of the work. The
/// contents of the joined day are named by what they hold, so they may stay.
const WRITTEN: [&str; 2] = ["activity/", "work/day_close/"];

/// The names `store` has of what the close of a day writes.
async fn names(store: &dyn ObjectStore) -> Result<BTreeSet<ObjectName>, Failure> {
    let mut names = BTreeSet::new();
    for prefix in WRITTEN {
        names.extend(store.list(prefix).await?);
    }
    Ok(names)
}

/// The time to close the day of the data in `store`, `RUNS` times on the same store: what each
/// wrote is removed before the next, and what the last wrote stays.
///
/// # Errors
///
/// The failure of the store or of the turn; [`Failure::internal`] when no day was closed.
pub(crate) async fn day_closes(
    store: &'static dyn ObjectStore,
    clock: &'static dyn Clock,
    randomness: &'static dyn Randomness,
) -> Result<Measured, Failure> {
    let key = SigningKey::from_pkcs8(&KEY).map_err(|_| Failure::internal())?;
    let server = LibraryServer::start(store, clock, randomness, kept(NoneCondemned)).await?;
    let turns = Turns {
        writer: server.writer,
        feed: server.feed,
        condemned: server.condemned,
        settings: MaintenanceSettings::read(&configuration()?)?,
    };
    let before = names(store).await?;
    let mut runs: Vec<Duration> = Vec::with_capacity(RUNS);
    for run in 0..RUNS {
        if run > 0 {
            for written in names(store).await?.difference(&before) {
                store.delete(written).await?;
            }
        }
        let start = clock.monotonic();
        let closed = turns.day_close_turn(&key).await?;
        let took = clock.monotonic().duration_since(start);
        if !matches!(closed, DayClosed::Closed(_)) {
            return Err(Failure::internal());
        }
        runs.push(took.ok_or_else(Failure::internal)?);
    }
    Ok(Measured::times("activity.day_close", &runs))
}
