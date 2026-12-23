//! What a store counts of its own work (ADM-6.4, ADM-6.11, ADM-6.15): each request with its time,
//! its outcome and the span of the call when it is made for a request of a person, the conflicts
//! and the void steps. It never holds the name or the bytes of an object (ADM-6.3).

use std::future::Future;
use std::sync::{Arc, OnceLock};

use ceyx_clock_and_randomness::{Clock, MonotonicInstant};
use ceyx_contracts::error::ErrorClass;
use ceyx_telemetry::{
    CallName, CallSpan, Metrics, Outcome, StorageOperation, start_call_of_request,
};

/// The counts of a store. A store is opened before the server knows where its metrics go, so it
/// counts nothing until [`StoreTelemetry::install`].
#[derive(Default)]
pub struct StoreTelemetry(OnceLock<Installed>);

/// What a store counts with.
struct Installed {
    /// The clock of the times.
    clock: Arc<dyn Clock>,
    /// The metrics.
    metrics: Metrics,
}

impl StoreTelemetry {
    /// Counts from now on in `metrics`, with the times of `clock`; the first call counts.
    pub fn install(&self, clock: Arc<dyn Clock>, metrics: Metrics) {
        let _ = self.0.set(Installed { clock, metrics });
    }

    /// Counts one conflict: another writer had taken the step (STO-3.3).
    pub(crate) fn conflict(&self) {
        if let Some(installed) = self.0.get() {
            installed.metrics.storage_conflict();
        }
    }

    /// Counts one void step written (STO-3.11).
    pub(crate) fn void_step(&self) {
        if let Some(installed) = self.0.get() {
            installed.metrics.storage_void_step();
        }
    }

    /// Waits for `request`, one request of `operation`, and counts it with the outcome
    /// `outcome_of` gives of its answer. One this server left before its answer, as
    /// a step read ahead of need, counts as `cancelled`.
    pub(super) async fn measured<Answer>(
        &self,
        operation: StorageOperation,
        request: impl Future<Output = Answer>,
        outcome_of: impl FnOnce(&Answer) -> Outcome,
    ) -> Answer {
        let Some(installed) = self.0.get() else {
            return request.await;
        };
        let mut sent = Sent {
            installed,
            operation,
            started: installed.clock.monotonic(),
            span: Some(start_call_of_request(call_name(operation))),
            outcome: Outcome::Error(ErrorClass::Cancelled),
        };
        let answer = request.await;
        sent.outcome = outcome_of(&answer);
        answer
    }
}

/// The span name of a request of `operation` (ADM-6.15).
const fn call_name(operation: StorageOperation) -> CallName {
    match operation {
        StorageOperation::Read => CallName::StorageRead,
        StorageOperation::Create => CallName::StorageCreate,
        StorageOperation::List => CallName::StorageList,
        StorageOperation::Delete => CallName::StorageDelete,
    }
}

/// A request sent, counted when it ends, answered or not.
struct Sent<'store> {
    /// What it is counted with.
    installed: &'store Installed,
    /// Its operation.
    operation: StorageOperation,
    /// When it was sent.
    started: MonotonicInstant,
    /// Its span, until it ends.
    span: Option<CallSpan>,
    /// Its outcome: until it is answered, that of a request left.
    outcome: Outcome,
}

impl Drop for Sent<'_> {
    fn drop(&mut self) {
        let Installed { clock, metrics } = self.installed;
        let seconds = clock
            .monotonic()
            .duration_since(self.started)
            .unwrap_or_default()
            .as_secs_f64();
        metrics.storage_request_done(self.operation, self.outcome, seconds);
        if let Some(span) = self.span.take() {
            span.end(self.outcome);
        }
    }
}
