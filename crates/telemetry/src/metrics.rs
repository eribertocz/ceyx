//! The metrics of 0.1.0 to 0.5.0 (ADM-6.4, ADM-6.11, ADM-6.14): one method per metric, and no label
//! but `door`, `route`, `outcome`, `operation`, `work`, `class`, `decision` and `signal`.

mod of_0_3_0;
mod of_0_5_0;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use opentelemetry::KeyValue;
use opentelemetry::metrics::{Counter, Gauge, Histogram, Meter};

use crate::export::Signal;
use crate::trace_names::{Door, Outcome};

use of_0_3_0::InstrumentsOf030;
pub use of_0_3_0::{ActivityOutcome, MaintenanceWork};
use of_0_5_0::InstrumentsOf050;
pub use of_0_5_0::{RefusedClass, RetryDecision};

/// The upper bounds of every histogram in seconds (ADM-6.14).
const SECONDS_BOUNDS: [f64; 13] = [
    0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0, 30.0, 60.0,
];

/// An operation on storage (ADM-6.11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageOperation {
    /// A read.
    Read,
    /// A create.
    Create,
    /// A list.
    List,
    /// A delete.
    Delete,
}

impl StorageOperation {
    /// The name of the operation: `read`, `create`, `list` or `delete`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            StorageOperation::Read => "read",
            StorageOperation::Create => "create",
            StorageOperation::List => "list",
            StorageOperation::Delete => "delete",
        }
    }
}

/// The instruments of the metrics of 0.1.0 to 0.5.0.
struct Instruments {
    /// `ceyx_requests_total`.
    requests: Counter<u64>,
    /// `ceyx_request_duration_seconds`.
    request_duration: Histogram<f64>,
    /// The value of `ceyx_requests_in_progress`, read when the metrics are collected: written by
    /// each request, two that end at once could leave the older count.
    requests_in_progress: Arc<AtomicU64>,
    /// `ceyx_storage_requests_total`.
    storage_requests: Counter<u64>,
    /// `ceyx_storage_request_duration_seconds`.
    storage_request_duration: Histogram<f64>,
    /// `ceyx_storage_conflicts_total`.
    storage_conflicts: Counter<u64>,
    /// `ceyx_storage_void_steps_total`.
    storage_void_steps: Counter<u64>,
    /// `ceyx_feeds_round_age_seconds`.
    feeds_round_age: Gauge<f64>,
    /// `ceyx_index_entries`.
    index_entries: Gauge<u64>,
    /// `ceyx_servers_alive`.
    servers_alive: Gauge<u64>,
    /// `ceyx_sign_ins_total`.
    sign_ins: Counter<u64>,
    /// `ceyx_sessions_open`.
    sessions_open: Gauge<u64>,
    /// The instruments of 0.3.0.
    of_0_3_0: InstrumentsOf030,
    /// The instruments of 0.5.0.
    of_0_5_0: InstrumentsOf050,
}

/// A histogram in seconds named `name`, with the bounds of ADM-6.14.
fn seconds_histogram(meter: &Meter, name: &'static str) -> Histogram<f64> {
    meter
        .f64_histogram(name)
        .with_boundaries(SECONDS_BOUNDS.to_vec())
        .build()
}

/// A counter without a label named `name`. It is sent from the start, with the value 0, so that
/// an alert on it has a value before the first event.
fn counter_from_zero(meter: &Meter, name: &'static str) -> Counter<u64> {
    let counter = meter.u64_counter(name).build();
    counter.add(0, &[]);
    counter
}

/// Registers `ceyx_requests_in_progress` on `meter` and gives its value.
fn observe_in_progress(meter: &Meter) -> Arc<AtomicU64> {
    let count = Arc::new(AtomicU64::new(0));
    let observed = Arc::clone(&count);
    meter
        .u64_observable_gauge("ceyx_requests_in_progress")
        .with_callback(move |observer| observer.observe(observed.load(Ordering::SeqCst), &[]))
        .build();
    count
}

impl Instruments {
    /// The instruments made by `meter`.
    fn new(meter: &Meter) -> Self {
        Self {
            requests: meter.u64_counter("ceyx_requests_total").build(),
            request_duration: seconds_histogram(meter, "ceyx_request_duration_seconds"),
            requests_in_progress: observe_in_progress(meter),
            storage_requests: meter.u64_counter("ceyx_storage_requests_total").build(),
            storage_request_duration: seconds_histogram(
                meter,
                "ceyx_storage_request_duration_seconds",
            ),
            storage_conflicts: counter_from_zero(meter, "ceyx_storage_conflicts_total"),
            storage_void_steps: counter_from_zero(meter, "ceyx_storage_void_steps_total"),
            feeds_round_age: meter.f64_gauge("ceyx_feeds_round_age_seconds").build(),
            index_entries: meter.u64_gauge("ceyx_index_entries").build(),
            servers_alive: meter.u64_gauge("ceyx_servers_alive").build(),
            sign_ins: meter.u64_counter("ceyx_sign_ins_total").build(),
            sessions_open: meter.u64_gauge("ceyx_sessions_open").build(),
            of_0_3_0: InstrumentsOf030::new(meter),
            of_0_5_0: InstrumentsOf050::new(meter),
        }
    }
}

/// The handle that records the metrics of 0.1.0 to 0.5.0; a disabled one records nothing.
#[derive(Clone)]
pub struct Metrics(Option<Arc<Instruments>>);

impl Metrics {
    /// A handle that records nothing.
    #[must_use]
    pub fn disabled() -> Metrics {
        Metrics(None)
    }

    /// A handle whose instruments `meter` makes.
    pub(crate) fn recording(meter: &Meter) -> Metrics {
        Metrics(Some(Arc::new(Instruments::new(meter))))
    }

    /// A request through `door` on `route` ended with `outcome` after `seconds`:
    /// `ceyx_requests_total` + 1 and `ceyx_request_duration_seconds` records `seconds`.
    pub fn request_done(&self, door: Door, route: &'static str, outcome: Outcome, seconds: f64) {
        if let Some(instruments) = &self.0 {
            let door = KeyValue::new("door", door.name());
            let route = KeyValue::new("route", route);
            let outcome = KeyValue::new("outcome", outcome.name());
            instruments
                .requests
                .add(1, &[door.clone(), route.clone(), outcome]);
            instruments.request_duration.record(seconds, &[door, route]);
        }
    }

    /// Counts one more request in `ceyx_requests_in_progress`, for as long as what it gives
    /// lives.
    pub fn request_started(&self) -> RequestInProgress {
        let count = self
            .0
            .as_ref()
            .map(|instruments| Arc::clone(&instruments.requests_in_progress));
        if let Some(count) = &count {
            count.fetch_add(1, Ordering::SeqCst);
        }
        RequestInProgress(count)
    }

    /// A storage request of `operation` ended with `outcome` after `seconds`:
    /// `ceyx_storage_requests_total` + 1 and `ceyx_storage_request_duration_seconds` records
    /// `seconds`.
    pub fn storage_request_done(
        &self,
        operation: StorageOperation,
        outcome: Outcome,
        seconds: f64,
    ) {
        if let Some(instruments) = &self.0 {
            let operation = KeyValue::new("operation", operation.name());
            let outcome = KeyValue::new("outcome", outcome.name());
            instruments
                .storage_requests
                .add(1, &[operation.clone(), outcome]);
            instruments
                .storage_request_duration
                .record(seconds, &[operation]);
        }
    }

    /// `ceyx_storage_conflicts_total` + 1.
    pub fn storage_conflict(&self) {
        if let Some(instruments) = &self.0 {
            instruments.storage_conflicts.add(1, &[]);
        }
    }

    /// `ceyx_storage_void_steps_total` + 1.
    pub fn storage_void_step(&self) {
        if let Some(instruments) = &self.0 {
            instruments.storage_void_steps.add(1, &[]);
        }
    }

    /// `ceyx_feeds_round_age_seconds` is `seconds`.
    pub fn feeds_round_age(&self, seconds: f64) {
        if let Some(instruments) = &self.0 {
            instruments.feeds_round_age.record(seconds, &[]);
        }
    }

    /// `ceyx_index_entries` is `count`.
    pub fn index_entries(&self, count: u64) {
        if let Some(instruments) = &self.0 {
            instruments.index_entries.record(count, &[]);
        }
    }

    /// `ceyx_servers_alive` is `count`.
    pub fn servers_alive(&self, count: u64) {
        if let Some(instruments) = &self.0 {
            instruments.servers_alive.record(count, &[]);
        }
    }

    /// A sign-in ended with `outcome`: `ceyx_sign_ins_total` + 1.
    pub fn sign_in_done(&self, outcome: Outcome) {
        if let Some(instruments) = &self.0 {
            instruments
                .sign_ins
                .add(1, &[KeyValue::new("outcome", outcome.name())]);
        }
    }

    /// `ceyx_sessions_open` is `count`.
    pub fn sessions_open(&self, count: u64) {
        if let Some(instruments) = &self.0 {
            instruments.sessions_open.record(count, &[]);
        }
    }
}

/// One request in progress, counted until it is dropped (`ceyx_requests_in_progress`).
#[must_use]
pub struct RequestInProgress(Option<Arc<AtomicU64>>);

impl Drop for RequestInProgress {
    fn drop(&mut self) {
        if let Some(count) = &self.0 {
            count.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

/// The drop count of one signal that has a destination, read when the metrics are collected.
pub(crate) type DropCount = (Signal, Arc<dyn Fn() -> u64 + Send + Sync>);

/// Registers `ceyx_telemetry_dropped_total` on `meter`: for each of `counts`, the drop count of
/// its signal, with the label `signal` (ADM-6.10). The meter keeps the callback.
pub(crate) fn observe_dropped(meter: &Meter, counts: Vec<DropCount>) {
    meter
        .u64_observable_counter("ceyx_telemetry_dropped_total")
        .with_callback(move |observer| {
            for (signal, count) in &counts {
                observer.observe(count(), &[KeyValue::new("signal", signal.name())]);
            }
        })
        .build();
}
