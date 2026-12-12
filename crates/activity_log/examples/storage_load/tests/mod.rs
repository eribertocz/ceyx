//! The tests of the measurement (STO-12.1 to STO-12.4, STO-12.8, STO-12.11, STO-12.13), one
//! file per part, with an invented store in memory, a clock whose sleeps end at once and invented
//! random bytes.

mod delay;
mod delayed_store;
mod feed_verdict;
mod feeds;
mod grouped;
mod measure;
mod report;
mod settings;
mod verdict;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_clock_and_randomness::{
    Clock, ManualClock, MonotonicInstant, ScriptedRandomness, Sleep, WallTime,
};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use crate::servers::Ports;

/// 2026-12-10T09:00:00Z in nanoseconds since 1970.
pub(crate) const START_NANOSECONDS: i128 = 1_796_893_200_000_000_000;

/// The ports of a test: a manual clock and no random byte.
pub(crate) fn ports() -> Ports {
    Ports {
        clock: Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
            START_NANOSECONDS,
        ))),
        randomness: Arc::new(ScriptedRandomness::new(Vec::new())),
    }
}

/// `count` invented bytes: a xorshift of `seed`, the same on every platform.
pub(crate) fn invented_bytes(seed: u64, count: usize) -> Vec<u8> {
    let mut state = seed;
    let mut bytes = Vec::with_capacity(count);
    while bytes.len() < count {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        bytes.extend_from_slice(&state.to_be_bytes());
    }
    bytes.truncate(count);
    bytes
}

/// A clock whose sleeps end at once, recording what they were asked to wait.
pub(crate) struct ImmediateClock {
    /// The time, which never moves.
    manual: ManualClock,
    /// The durations of the sleeps, in order.
    pub(crate) sleeps: Mutex<Vec<Duration>>,
}

impl ImmediateClock {
    /// The clock at [`START_NANOSECONDS`].
    pub(crate) fn new() -> Self {
        Self {
            manual: ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS)),
            sleeps: Mutex::new(Vec::new()),
        }
    }
}

impl Clock for ImmediateClock {
    fn wall_time(&self) -> WallTime {
        self.manual.wall_time()
    }

    fn monotonic(&self) -> MonotonicInstant {
        self.manual.monotonic()
    }

    fn sleep(&self, duration: Duration) -> Sleep {
        self.sleeps.lock().unwrap().push(duration);
        Sleep::new(async {})
    }
}

/// A store in memory.
#[derive(Default)]
pub(crate) struct MemoryStore(pub(crate) Mutex<BTreeMap<String, Vec<u8>>>);

impl ObjectStore for MemoryStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        let mut objects = self.0.lock().unwrap();
        let outcome = if objects.contains_key(name.as_str()) {
            CreateOutcome::Exists
        } else {
            objects.insert(name.as_str().to_owned(), body);
            CreateOutcome::Created
        };
        Box::pin(async move { Ok(outcome) })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        let outcome = self
            .0
            .lock()
            .unwrap()
            .get(name.as_str())
            .map_or(ReadOutcome::Absent, |bytes| {
                ReadOutcome::Found(bytes.clone())
            });
        Box::pin(async move { Ok(outcome) })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        let names = self
            .0
            .lock()
            .unwrap()
            .keys()
            .filter(|name| name.starts_with(prefix))
            .map(|name| ObjectName::new(name).unwrap())
            .collect();
        Box::pin(async move { Ok(names) })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.0.lock().unwrap().remove(name.as_str());
        Box::pin(async move { Ok(()) })
    }
}
