//! Writing in groups with a scripted clock (case 4 of #195; STO-5.14, STO-12.11).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, MonotonicInstant, WallTime};

use super::START_NANOSECONDS;
use crate::grouped::{GroupAnswer, GroupWrite, SharedLog, queue, run_groups};

/// A writer that writes every record and notes the size and the time of each write.
struct NotingWriter {
    /// The clock of the test.
    clock: ManualClock,
    /// The size and the time of every write.
    writes: Arc<Mutex<Vec<(usize, MonotonicInstant)>>>,
}

impl GroupWrite for NotingWriter {
    type Record = u32;

    async fn write(&mut self, records: Vec<u32>) -> GroupAnswer {
        self.writes
            .lock()
            .unwrap()
            .push((records.len(), self.clock.monotonic()));
        GroupAnswer {
            written: records.len(),
            failed: false,
            identity_changed: false,
        }
    }
}

#[tokio::test]
async fn sto_12_11_3_000_records_put_at_once_are_three_writes_of_1_000_50_ms_apart() {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS));
    let writes = Arc::new(Mutex::new(Vec::new()));
    let (records, mut waiting) = queue::<u32>();
    let mut putters = tokio::task::JoinSet::new();
    for record in 0..3_000 {
        let records = records.clone();
        putters.spawn(async move { records.put(record).await });
    }
    while waiting.len() < 3_000 {
        tokio::task::yield_now().await;
    }
    records.stop();
    let mut noting = NotingWriter {
        clock: clock.clone(),
        writes: Arc::clone(&writes),
    };
    let log = Arc::new(SharedLog::default());
    let groups = {
        let clock = clock.clone();
        let log = Arc::clone(&log);
        tokio::spawn(async move { run_groups(&mut noting, &mut waiting, &clock, &log).await })
    };
    while !groups.is_finished() {
        clock.advance(Duration::from_millis(10));
        tokio::task::yield_now().await;
    }
    let answers = putters.join_all().await;
    assert!(answers.iter().all(|written| *written));
    let writes = writes.lock().unwrap().clone();
    let sizes: Vec<usize> = writes.iter().map(|(size, _)| *size).collect();
    assert_eq!(sizes, [1_000, 1_000, 1_000]);
    for pair in writes.windows(2) {
        let apart = pair[1].1.duration_since(pair[0].1).unwrap();
        assert!(apart >= Duration::from_millis(50), "{apart:?}");
    }
    assert_eq!(log.lock().unwrap().writes.len(), 3);
}
