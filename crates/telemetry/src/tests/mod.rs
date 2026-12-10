//! The unit tests of the log line (ADM-6.9, ADM-6.3, ERR-6.2).

mod fields_and_secrets;
mod line_members;
mod otlp;
mod place_and_spans;
mod time_member;

use std::sync::{Arc, Mutex, PoisonError};

use ceyx_clock_and_randomness::{ManualClock, WallTime};

use crate::{LineSink, LogLines};

/// A sink that keeps the lines it receives.
#[derive(Default)]
struct KeptLines(Mutex<Vec<String>>);

impl LineSink for KeptLines {
    fn write_line(&self, line: &str) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(line.to_owned());
    }
}

/// The lines written while `emit` runs under a `LogLines` whose clock reads `nanoseconds`.
fn lines_at(nanoseconds: i128, emit: impl FnOnce()) -> Vec<String> {
    let kept = Arc::new(KeptLines::default());
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
        nanoseconds,
    )));
    let subscriber = LogLines::new(clock, Arc::clone(&kept) as Arc<dyn LineSink>);
    tracing::subscriber::with_default(subscriber, emit);
    let lines = kept.0.lock().unwrap_or_else(PoisonError::into_inner);
    lines.clone()
}

/// The lines written while `emit` runs, at 2026-12-10T09:00:00.000Z.
fn lines_of(emit: impl FnOnce()) -> Vec<String> {
    lines_at(1_796_893_200_000_000_000, emit)
}

/// The one line written while `emit` runs.
fn one_line(emit: impl FnOnce()) -> String {
    let lines = lines_of(emit);
    assert_eq!(lines.len(), 1, "{lines:?}");
    lines[0].clone()
}

/// The `place` of a macro call at `line` of the file `file`.
fn place(file: &str, line: u32) -> String {
    format!("{}:{line}", file.replace('\\', "/"))
}
