//! The tests of the measurement (STO-12.5 to STO-12.7, STO-12.9, STO-12.10, STO-12.15, STO-12.16,
//! STO-12.19 to STO-12.23), with a store in memory, a clock that runs fast and randomness of a
//! fixed seed: each row runs at a small size.

mod data;
mod parts;
mod reference;
mod rows;

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Sleep, SystemClock, WallTime};

use crate::library::kept;
use crate::memory_store::MemoryStore;
use crate::run::Run;
use crate::seeded::SeededRandomness;

/// How many times faster than the time of the machine the clock of the tests runs.
const TIMES_FASTER: u32 = 10;

/// A clock that runs fast, so that a wait of the measurement takes little time in a test.
struct FastClock {
    /// The clock of the machine.
    clock: SystemClock,
    /// When it started.
    start: MonotonicInstant,
    /// The wall time then.
    wall: WallTime,
}

impl FastClock {
    /// A clock that starts now.
    fn new() -> Self {
        Self {
            clock: SystemClock,
            start: SystemClock.monotonic(),
            wall: SystemClock.wall_time(),
        }
    }

    /// The time since the start, on this clock.
    fn passed(&self) -> Duration {
        let since = self.clock.monotonic().duration_since(self.start);
        since.unwrap_or_default() * TIMES_FASTER
    }
}

impl Clock for FastClock {
    fn wall_time(&self) -> WallTime {
        let passed = i128::try_from(self.passed().as_nanos()).unwrap();
        WallTime::from_unix_nanoseconds(self.wall.unix_nanoseconds() + passed)
    }

    fn monotonic(&self) -> MonotonicInstant {
        self.start.checked_add(self.passed()).unwrap()
    }

    fn sleep(&self, duration: Duration) -> Sleep {
        self.clock.sleep(duration / TIMES_FASTER)
    }
}

/// A run on a store in memory, with a fast clock.
fn run() -> Run {
    Run::new(
        kept(FastClock::new()),
        kept(SeededRandomness::new(12)),
        Arc::new(MemoryStore::default()),
    )
}
