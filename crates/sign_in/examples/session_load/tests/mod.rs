//! The tests of the measurement (STO-12.1, STO-12.2, STO-12.12, STO-12.14), one file per part,
//! with an invented store in memory, a clock whose sleeps move it at once and invented random
//! bytes.

mod delay;
mod delayed_store;
mod held;
mod renewal;
mod report;
mod settings;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_clock_and_randomness::{
    Clock, ManualClock, MonotonicInstant, Randomness, ScriptedRandomness, Sleep, WallTime,
};
use ceyx_contracts::error::Failure;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use crate::servers::{Ports, RunKey, Server};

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

/// The ports of a run in memory: a clock whose sleeps move it, and endless invented bytes.
pub(crate) fn running_ports() -> Ports {
    Ports {
        clock: Arc::new(MovingClock::new()),
        randomness: Arc::new(InventedRandomness(Mutex::new(0x5eed_0000_0000_0001))),
    }
}

/// `count` servers over one store in memory, with `ports` and one key.
pub(crate) fn servers(ports: &Ports, count: usize) -> Vec<Arc<Server>> {
    let store: Arc<dyn ObjectStore> = Arc::new(MemoryStore::default());
    let key = RunKey::new(ports).unwrap();
    (0..count)
        .map(|_| Arc::new(Server::over(Arc::clone(&store), ports, &key).unwrap()))
        .collect()
}

/// `count` invented bytes: a xorshift of `seed`, the same on every platform.
pub(crate) fn invented_bytes(seed: u64, count: usize) -> Vec<u8> {
    let mut state = seed;
    let mut bytes = Vec::with_capacity(count);
    while bytes.len() < count {
        state = next(state);
        bytes.extend_from_slice(&state.to_be_bytes());
    }
    bytes.truncate(count);
    bytes
}

/// The xorshift after `state`.
const fn next(mut state: u64) -> u64 {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    state
}

/// Endless invented bytes: a xorshift, the same on every platform.
struct InventedRandomness(Mutex<u64>);

impl Randomness for InventedRandomness {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), Failure> {
        let mut state = self.0.lock().unwrap();
        for byte in bytes {
            *state = next(*state);
            *byte = state.to_be_bytes()[0];
        }
        Ok(())
    }
}

/// A clock whose sleeps end at once, moving it forward by what they were asked to wait.
pub(crate) struct MovingClock(ManualClock);

impl MovingClock {
    /// The clock at [`START_NANOSECONDS`].
    pub(crate) fn new() -> Self {
        Self(ManualClock::new(WallTime::from_unix_nanoseconds(
            START_NANOSECONDS,
        )))
    }
}

impl Clock for MovingClock {
    fn wall_time(&self) -> WallTime {
        self.0.wall_time()
    }

    fn monotonic(&self) -> MonotonicInstant {
        self.0.monotonic()
    }

    fn sleep(&self, duration: Duration) -> Sleep {
        self.0.advance(duration);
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
