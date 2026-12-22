//! The tests of the turns of Maintenance (STO-9, STO-11.6, CON-53, CON-56), over a store in
//! memory, with the clock moved by hand.

mod cleaning;
mod days;
mod others;
mod store;
mod trash;
mod turns;
mod upkeep;

use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Uuid;
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::{ContentName, StepWriter};
use tokio::sync::Mutex;

use crate::settings::{CleaningBy, MaintenanceSettings};
use crate::turn::Turns;
use store::MemoryStore;

/// The first instant of the tests: 2026-12-18T09:00:00Z.
const START_NANOSECONDS: i128 = 1_797_584_400_000_000_000;

/// `value`, kept for the whole test.
fn kept<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

/// No content is condemned.
struct NoneCondemned;

impl CondemnedContent for NoneCondemned {
    fn is_condemned(&self, _: &ContentName) -> Result<bool, Failure> {
        Ok(false)
    }
}

/// The settings of the defaults of the configuration.
fn settings() -> MaintenanceSettings {
    MaintenanceSettings {
        snapshot_every: Duration::from_mins(10),
        snapshot_records: 5_000,
        removal_wait: Duration::from_hours(24),
        verify_every: Duration::from_hours(30 * 24),
        cleaning_every: Duration::from_hours(24),
        cleaning: CleaningBy::Server,
        keep_activity_days: 400,
        keep_feeds: Duration::from_hours(24),
        keep_bundles: Duration::from_hours(30 * 24),
    }
}

/// A server of the tests: its store, clock and the parts of its turns.
struct Server {
    /// The store.
    store: &'static MemoryStore,
    /// The clock.
    clock: &'static ManualClock,
    /// The writer of steps.
    writer: &'static StepWriter<'static>,
    /// The feed.
    feed: &'static Mutex<FeedWriter<'static>>,
}

impl Server {
    /// A server over an empty store.
    async fn new() -> Self {
        let store: &'static MemoryStore = kept(MemoryStore::default());
        let clock = kept(ManualClock::new(WallTime::from_unix_nanoseconds(
            START_NANOSECONDS,
        )));
        let bytes = (0..1_048_576_u32)
            .map(|index| u8::try_from(index.wrapping_mul(7) % 251).unwrap())
            .collect();
        let randomness = kept(ScriptedRandomness::new(bytes));
        let writer = kept(StepWriter {
            store,
            clock,
            randomness,
            server: Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap(),
        });
        let feed = FeedWriter::start(store, clock, randomness, Version::parse("0.3.0").unwrap())
            .await
            .unwrap();
        Self {
            store,
            clock,
            writer,
            feed: kept(Mutex::new(feed)),
        }
    }

    /// The turns of the server with `settings`.
    fn turns(&self, settings: MaintenanceSettings) -> Turns<'static, 'static> {
        Turns {
            writer: self.writer,
            feed: self.feed,
            condemned: kept(NoneCondemned),
            settings,
        }
    }

    /// Moves the clock forward by `hours`.
    fn advance_hours(&self, hours: u64) {
        self.clock.advance(Duration::from_hours(hours));
    }
}
