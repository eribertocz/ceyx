//! The close of a day of the activity log (STO-8.3), measured on the day the data was written:
//! every act on its folders, thousands of them. Its time must grow with the acts of the day and
//! never with their square (PRF-1.15), which this record would show at once.
//!
//! A server takes this turn by itself and says no time, so a program is asked to close the day
//! once and to print how long it took ([`close_day`]), and the one that asks undoes it.

use std::collections::BTreeSet;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::Failure;
use ceyx_crypto::SigningKey;
use ceyx_maintenance::{DayClosed, MaintenanceSettings, Turns};
use ceyx_storage::store::{ObjectName, ObjectStore};

use crate::installation::provider::KEY;
use crate::library::{LibraryServer, NoneCondemned, kept};
use crate::people::configuration;

/// The name of the record.
pub(crate) const DAY_CLOSE: &str = "activity.day_close";

/// What the close of a day writes: the joined day and its digest, and the step of the work; and
/// what the server that closes it writes of itself. The contents of the joined day are named by
/// what they hold, so they may stay.
const WRITTEN: [&str; 4] = ["activity/", "work/day_close/", "feeds/", "registry/"];

/// What a store holds of what the close of a day writes.
pub(crate) struct Before(BTreeSet<ObjectName>);

impl Before {
    /// What `store` holds now.
    ///
    /// # Errors
    ///
    /// The failure of the store.
    pub(crate) async fn of(store: &dyn ObjectStore) -> Result<Self, Failure> {
        let mut names = BTreeSet::new();
        for prefix in WRITTEN {
            names.extend(store.list(prefix).await?);
        }
        Ok(Self(names))
    }

    /// Removes from `store` what was written after, so that the day can be closed again.
    ///
    /// # Errors
    ///
    /// The failure of the store.
    pub(crate) async fn restore(&self, store: &dyn ObjectStore) -> Result<(), Failure> {
        for written in Self::of(store).await?.0.difference(&self.0) {
            store.delete(written).await?;
        }
        Ok(())
    }
}

/// The time to close the day of the data in `store`.
///
/// # Errors
///
/// The failure of the store or of the turn; [`Failure::internal`] when no day was closed.
pub(crate) async fn close_day(
    store: &'static dyn ObjectStore,
    clock: &'static dyn Clock,
    randomness: &'static dyn Randomness,
) -> Result<Duration, Failure> {
    let key = SigningKey::from_pkcs8(&KEY).map_err(|_| Failure::internal())?;
    let server = LibraryServer::start(store, clock, randomness, kept(NoneCondemned)).await?;
    let turns = Turns {
        writer: server.writer,
        feed: server.feed,
        condemned: server.condemned,
        settings: MaintenanceSettings::read(&configuration()?)?,
    };
    let start = clock.monotonic();
    let closed = turns.day_close_turn(&key).await?;
    let took = clock.monotonic().duration_since(start);
    if !matches!(closed, DayClosed::Closed(_)) {
        return Err(Failure::internal());
    }
    took.ok_or_else(Failure::internal)
}

/// The time in `printed`, what a program asked to close the day printed: the value of the line of
/// the record, in milliseconds.
pub(crate) fn printed_time(printed: &str) -> Option<Duration> {
    printed.lines().find_map(|line| {
        let mut words = line.split(' ');
        let is_it = words.next() == Some(DAY_CLOSE);
        let milliseconds: f64 = words.next().filter(|_| is_it)?.parse().ok()?;
        let in_milliseconds = words.next() == Some("ms");
        let seconds = Duration::try_from_secs_f64(milliseconds / 1_000.0).ok();
        seconds.filter(|_| in_milliseconds)
    })
}
