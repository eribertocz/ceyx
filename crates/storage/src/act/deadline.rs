//! A store through which the "create" of an act's step is sent only within 10 seconds of its
//! announcement (STO-3.16).

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant};

use crate::store::{CreateOutcome, ObjectName, ObjectStore, StoreFuture, StoreTelemetry};

/// The time after its announcement within which an act sends the "create" of its step, and any
/// repeat of it (STO-3.16).
pub(super) const SEND_WITHIN: Duration = Duration::from_secs(10);

/// Whether [`SEND_WITHIN`] has passed on `clock` since `announced`. Two instants of different
/// kinds of clock cannot be compared, and are taken as late.
pub(super) fn is_late(clock: &dyn Clock, announced: MonotonicInstant) -> bool {
    clock
        .monotonic()
        .duration_since(announced)
        .is_none_or(|elapsed| elapsed > SEND_WITHIN)
}

/// The store of an act after its announcement: reads, lists and deletes go through; a create
/// sent late is not sent, is answered "unclear", and marks the act late.
pub(super) struct DeadlineStore<'a> {
    /// The store.
    store: &'a dyn ObjectStore,
    /// The clock of the server.
    clock: &'a dyn Clock,
    /// The instant just before the announcement.
    announced: MonotonicInstant,
    /// Whether a create came late.
    late: AtomicBool,
}

impl<'a> DeadlineStore<'a> {
    /// The store `store` of an act announced at `announced` on `clock`.
    pub(super) const fn new(
        store: &'a dyn ObjectStore,
        clock: &'a dyn Clock,
        announced: MonotonicInstant,
    ) -> Self {
        Self {
            store,
            clock,
            announced,
            late: AtomicBool::new(false),
        }
    }

    /// Whether a create came late, so that the act is abandoned.
    pub(super) fn was_late(&self) -> bool {
        self.late.load(Ordering::SeqCst)
    }
}

impl ObjectStore for DeadlineStore<'_> {
    fn create<'b>(&'b self, name: &'b ObjectName, body: Vec<u8>) -> StoreFuture<'b, CreateOutcome> {
        if is_late(self.clock, self.announced) {
            self.late.store(true, Ordering::SeqCst);
            return Box::pin(async { Ok(CreateOutcome::Unclear) });
        }
        self.store.create(name, body)
    }

    fn read<'b>(
        &'b self,
        name: &'b ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'b, crate::store::ReadOutcome> {
        self.store.read(name, maximum_bytes)
    }

    fn list<'b>(&'b self, prefix: &'b str) -> StoreFuture<'b, Vec<ObjectName>> {
        self.store.list(prefix)
    }

    fn delete<'b>(&'b self, name: &'b ObjectName) -> StoreFuture<'b, ()> {
        self.store.delete(name)
    }
    fn telemetry(&self) -> Option<&StoreTelemetry> {
        self.store.telemetry()
    }
}
