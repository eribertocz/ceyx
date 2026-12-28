//! What every row of the measurement uses: the ports of the run, the object store it measures
//! and the installations it makes there, copied from what was written in memory (STO-12.21).

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Randomness, Sleep, WallTime};
use ceyx_contracts::error::Failure;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::library::kept;
use crate::memory_store::MemoryStore;
use crate::reference::Reference;
use crate::stores::{PrefixStore, ServerStore};

/// The most objects copied at once, over every installation of the run.
const COPIED_AT_ONCE: usize = 64;

/// The sends of a copied object at most, after answers that are not clear (STO-3.8).
const MOST_SENDS: usize = 3;

/// The objects a copy leaves out, as a restored archive does (STO-11.16): the feeds of the
/// servers that wrote the data, which are gone.
const LEFT_OUT: [&str; 2] = ["feeds/", "registry/"];

/// A clock ahead of another, or behind it, by a fixed time: the wall time of a turn that is due
/// later (STO-9.3).
pub(crate) struct ShiftedClock {
    /// The other clock.
    clock: &'static dyn Clock,
    /// How far ahead its wall time is, in nanoseconds.
    ahead: i128,
}

impl ShiftedClock {
    /// `clock` with its wall time `hours` ahead, or behind when negative.
    pub(crate) const fn new(clock: &'static dyn Clock, hours: i64) -> Self {
        /// The nanoseconds of an hour.
        const HOUR: i128 = 3_600_000_000_000;
        Self {
            clock,
            ahead: hours as i128 * HOUR,
        }
    }
}

impl Clock for ShiftedClock {
    fn wall_time(&self) -> WallTime {
        WallTime::from_unix_nanoseconds(self.clock.wall_time().unix_nanoseconds() + self.ahead)
    }

    fn monotonic(&self) -> MonotonicInstant {
        self.clock.monotonic()
    }

    fn sleep(&self, duration: Duration) -> Sleep {
        self.clock.sleep(duration)
    }
}

/// The ports and the store of the run.
#[derive(Clone)]
pub(crate) struct Run {
    /// The clock port.
    pub(crate) clock: &'static dyn Clock,
    /// The randomness port.
    pub(crate) randomness: &'static dyn Randomness,
    /// The object store, without a delay.
    pub(crate) store: Arc<dyn ObjectStore>,
    /// The reference its start is timed beside, if there is one.
    pub(crate) reference: Option<Reference>,
    /// The room for the copies.
    room: Arc<Semaphore>,
}

/// Creates the object `name` holding `bytes` in `store`.
async fn create(store: &dyn ObjectStore, name: &str, bytes: Vec<u8>) -> Result<(), Failure> {
    let name = ObjectName::new(name)?;
    for _ in 0..MOST_SENDS {
        match store.create(&name, bytes.clone()).await? {
            CreateOutcome::Created | CreateOutcome::Exists => return Ok(()),
            CreateOutcome::Unclear => {}
        }
    }
    Err(Failure::internal())
}

impl Run {
    /// A run on `store` with the ports `clock` and `randomness`.
    pub(crate) fn new(
        clock: &'static dyn Clock,
        randomness: &'static dyn Randomness,
        store: Arc<dyn ObjectStore>,
    ) -> Self {
        Self {
            clock,
            randomness,
            store,
            reference: None,
            room: Arc::new(Semaphore::new(COPIED_AT_ONCE)),
        }
    }

    /// This run, beside `reference`.
    pub(crate) fn beside(self, reference: Option<Reference>) -> Self {
        Self { reference, ..self }
    }

    /// The installation `name`, without a delay.
    pub(crate) fn installation(&self, name: &str) -> Arc<dyn ObjectStore> {
        Arc::new(PrefixStore::new(Arc::clone(&self.store), name))
    }

    /// The store of a server of `installation`, with the delay of STO-12.1.
    pub(crate) fn delayed(&self, installation: &Arc<dyn ObjectStore>) -> ServerStore {
        ServerStore::new(Arc::clone(installation), self.clock, self.randomness)
    }

    /// The same store, kept for the whole run.
    pub(crate) fn server_store(&self, installation: &Arc<dyn ObjectStore>) -> &'static ServerStore {
        kept(self.delayed(installation))
    }

    /// Copies what `written` holds into `installation`, without the feeds.
    ///
    /// # Errors
    ///
    /// The failure of the store.
    pub(crate) async fn copy(
        &self,
        written: MemoryStore,
        installation: &Arc<dyn ObjectStore>,
    ) -> Result<(), Failure> {
        let mut copies = JoinSet::new();
        for (name, bytes) in written.take()? {
            if LEFT_OUT.iter().any(|left| name.starts_with(left)) {
                continue;
            }
            let place = Arc::clone(&self.room)
                .acquire_owned()
                .await
                .map_err(|_| Failure::internal())?;
            let store = Arc::clone(installation);
            copies.spawn(async move {
                let _place = place;
                create(&*store, &name, bytes).await
            });
            while let Some(copied) = copies.try_join_next() {
                copied.map_err(|_| Failure::internal())??;
            }
        }
        while let Some(copied) = copies.join_next().await {
            copied.map_err(|_| Failure::internal())??;
        }
        Ok(())
    }

    /// The time since `start`.
    pub(crate) fn since(&self, start: MonotonicInstant) -> Duration {
        self.clock
            .monotonic()
            .duration_since(start)
            .unwrap_or_default()
    }
}

/// The value of `sorted`, in increasing order, that `percent` of a hundred of them do not pass;
/// zero for none.
pub(crate) fn percentile(sorted: &[Duration], percent: usize) -> Duration {
    let place = (sorted.len() * percent).div_ceil(100).saturating_sub(1);
    sorted.get(place).copied().unwrap_or_default()
}
