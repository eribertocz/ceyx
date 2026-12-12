//! The tests of the measurement (STO-12.1 to STO-12.4), one file per part.

mod settings;

use std::sync::Arc;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};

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
