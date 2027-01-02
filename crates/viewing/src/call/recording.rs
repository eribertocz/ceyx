//! The records that the queries of a call began (RCT-2.5): a query may be ended while its own is written,
//! and the answer of the call waits for them, so that who read it whole finds them in the activity log.

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, within};
use tokio::sync::Semaphore;

use crate::records::RecordFuture;

/// More records than a call has queries, each of which has one at most.
const MOST_RECORDS: u32 = 1 << 16;

/// The records of a call in course: each holds a permit until it is written.
pub(crate) struct Recording(Arc<Semaphore>);

impl Default for Recording {
    fn default() -> Self {
        Self(Arc::new(Semaphore::new(MOST_RECORDS as usize)))
    }
}

impl Recording {
    /// Waits for `record`, which goes to its end although this future is dropped.
    pub(super) async fn write(&self, record: RecordFuture) {
        let permit = Arc::clone(&self.0).try_acquire_owned();
        let writing = tokio::spawn(async move {
            // The data is refused also when its record cannot be written.
            let _unwritten = record.await;
            drop(permit);
        });
        let _broken = writing.await;
    }

    /// Waits until none is in course, at most `time` on `clock`.
    pub(super) async fn ended(&self, clock: &dyn Clock, time: Duration) {
        let all = self.0.acquire_many(MOST_RECORDS);
        let _late = within(clock, time, all).await;
    }
}
