//! The metrics of 0.3.0 (ADM-6.4, ADM-6.11): refusals without a session, requests over the
//! limit, the activity log, the turns of maintenance, the memory of the index and imports. Each
//! label value is a closed enum, never a text a client sends (ENG-3.8).

use opentelemetry::KeyValue;
use opentelemetry::metrics::{Counter, Gauge, Histogram, Meter};

use super::{Metrics, counter_from_zero, seconds_histogram};
use crate::trace_names::{Door, Outcome};

/// The outcome of an activity record, as stored (CON-15.2, CON-15.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityOutcome {
    /// The act was recorded before it is done.
    Attempted,
    /// The act was done.
    Done,
    /// The act was refused.
    Refused,
    /// The act failed.
    Failed,
}

impl ActivityOutcome {
    /// The name of the outcome: `attempted`, `done`, `refused` or `failed`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            ActivityOutcome::Attempted => "attempted",
            ActivityOutcome::Done => "done",
            ActivityOutcome::Refused => "refused",
            ActivityOutcome::Failed => "failed",
        }
    }
}

/// The work of a maintenance turn (CON-53.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaintenanceWork {
    /// A snapshot of the index.
    Snapshots,
    /// The close of a day of the activity log.
    DayClose,
    /// The cleaning of storage.
    Cleaning,
    /// The verification of storage.
    Verification,
}

impl MaintenanceWork {
    /// The name of the work: `snapshots`, `day_close`, `cleaning` or `verification`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            MaintenanceWork::Snapshots => "snapshots",
            MaintenanceWork::DayClose => "day_close",
            MaintenanceWork::Cleaning => "cleaning",
            MaintenanceWork::Verification => "verification",
        }
    }
}

/// The instruments of the metrics of 0.3.0.
pub(super) struct InstrumentsOf030 {
    /// `ceyx_refusals_without_session_total`.
    refusals_without_session: Counter<u64>,
    /// `ceyx_requests_over_limit_total`.
    requests_over_limit: Counter<u64>,
    /// `ceyx_activity_records_total`.
    activity_records: Counter<u64>,
    /// `ceyx_activity_days_closed_total`.
    activity_days_closed: Counter<u64>,
    /// `ceyx_maintenance_turns_total`.
    maintenance_turns: Counter<u64>,
    /// `ceyx_maintenance_turn_duration_seconds`.
    maintenance_turn_duration: Histogram<f64>,
    /// `ceyx_index_memory_bytes`.
    index_memory: Gauge<u64>,
    /// `ceyx_imports_total`.
    imports: Counter<u64>,
}

impl InstrumentsOf030 {
    /// The instruments made by `meter`.
    pub(super) fn new(meter: &Meter) -> Self {
        Self {
            refusals_without_session: counter_from_zero(
                meter,
                "ceyx_refusals_without_session_total",
            ),
            requests_over_limit: meter.u64_counter("ceyx_requests_over_limit_total").build(),
            activity_records: meter.u64_counter("ceyx_activity_records_total").build(),
            activity_days_closed: counter_from_zero(meter, "ceyx_activity_days_closed_total"),
            maintenance_turns: meter.u64_counter("ceyx_maintenance_turns_total").build(),
            maintenance_turn_duration: seconds_histogram(
                meter,
                "ceyx_maintenance_turn_duration_seconds",
            ),
            index_memory: meter.u64_gauge("ceyx_index_memory_bytes").build(),
            imports: meter.u64_counter("ceyx_imports_total").build(),
        }
    }
}

impl Metrics {
    /// The instruments of 0.3.0, when the handle records.
    fn of_0_3_0(&self) -> Option<&InstrumentsOf030> {
        self.0.as_deref().map(|instruments| &instruments.of_0_3_0)
    }

    /// A request without a session was refused: `ceyx_refusals_without_session_total` + 1.
    pub fn refusal_without_session(&self) {
        if let Some(instruments) = self.of_0_3_0() {
            instruments.refusals_without_session.add(1, &[]);
        }
    }

    /// A request through `door` was refused over its limit:
    /// `ceyx_requests_over_limit_total` + 1.
    pub fn request_over_limit(&self, door: Door) {
        if let Some(instruments) = self.of_0_3_0() {
            instruments
                .requests_over_limit
                .add(1, &[KeyValue::new("door", door.name())]);
        }
    }

    /// An activity record was stored with `outcome`: `ceyx_activity_records_total` + 1.
    pub fn activity_recorded(&self, outcome: ActivityOutcome) {
        if let Some(instruments) = self.of_0_3_0() {
            instruments
                .activity_records
                .add(1, &[KeyValue::new("outcome", outcome.name())]);
        }
    }

    /// A day of the activity log was closed: `ceyx_activity_days_closed_total` + 1.
    pub fn activity_day_closed(&self) {
        if let Some(instruments) = self.of_0_3_0() {
            instruments.activity_days_closed.add(1, &[]);
        }
    }

    /// A maintenance turn of `work` ended with `outcome` after `seconds`:
    /// `ceyx_maintenance_turns_total` + 1 and `ceyx_maintenance_turn_duration_seconds` records
    /// `seconds`.
    pub fn maintenance_turn_done(&self, work: MaintenanceWork, outcome: Outcome, seconds: f64) {
        if let Some(instruments) = self.of_0_3_0() {
            let work = KeyValue::new("work", work.name());
            let outcome = KeyValue::new("outcome", outcome.name());
            instruments
                .maintenance_turns
                .add(1, &[work.clone(), outcome]);
            instruments
                .maintenance_turn_duration
                .record(seconds, &[work]);
        }
    }

    /// `ceyx_index_memory_bytes` is `bytes`.
    pub fn index_memory(&self, bytes: u64) {
        if let Some(instruments) = self.of_0_3_0() {
            instruments.index_memory.record(bytes, &[]);
        }
    }

    /// An import ended with `outcome`: `ceyx_imports_total` + 1.
    pub fn import_done(&self, outcome: Outcome) {
        if let Some(instruments) = self.of_0_3_0() {
            instruments
                .imports
                .add(1, &[KeyValue::new("outcome", outcome.name())]);
        }
    }
}
