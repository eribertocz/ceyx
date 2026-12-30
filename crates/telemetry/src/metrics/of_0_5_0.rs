//! The metrics of 0.5.0 (PRF-6.14, ADM-6.11, ADM-6.14): the requests refused by class, the event
//! streams, the queues of queries, the queries to Accipiter with their retries, and the receipts
//! refused. Each label value is closed, and none holds a name (ENG-3.8, ADM-6.4).

use opentelemetry::KeyValue;
use opentelemetry::metrics::{Counter, Gauge, Histogram, Meter};

use super::{Metrics, counter_from_zero, seconds_histogram};
use crate::trace_names::Outcome;

/// The upper bounds of `ceyx_person_queue_length` (ADM-6.14).
const QUEUE_BOUNDS: [f64; 8] = [0.0, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0];

/// The names of the classes of work of PRF-6.5: their order numbers.
const CLASS_NAMES: [&str; 6] = ["1", "2", "3", "4", "5", "6"];

/// A class of work refused under overload, by its order number in PRF-6.5: `1` to `6`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RefusedClass(&'static str);

impl RefusedClass {
    /// The class of the order number `order`, or `None` when it is not from 1 to 6.
    #[must_use]
    pub fn new(order: usize) -> Option<Self> {
        let place = order.checked_sub(1)?;
        CLASS_NAMES.get(place).copied().map(Self)
    }
}

/// What was decided of a retry of a call to Accipiter (PRF-5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetryDecision {
    /// It was made.
    Made,
    /// It was refused.
    Refused,
}

impl RetryDecision {
    /// The name of the decision: `made` or `refused`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            RetryDecision::Made => "made",
            RetryDecision::Refused => "refused",
        }
    }
}

/// The instruments of the metrics of 0.5.0.
pub(super) struct InstrumentsOf050 {
    /// `ceyx_requests_refused_total`.
    requests_refused: Counter<u64>,
    /// `ceyx_event_streams_open`.
    event_streams_open: Gauge<u64>,
    /// `ceyx_person_queue_length`.
    person_queue_length: Histogram<u64>,
    /// `ceyx_accipiter_queries_total`.
    accipiter_queries: Counter<u64>,
    /// `ceyx_accipiter_query_duration_seconds`.
    accipiter_query_duration: Histogram<f64>,
    /// `ceyx_accipiter_retries_total`.
    accipiter_retries: Counter<u64>,
    /// `ceyx_accipiter_queries_defective_total`.
    accipiter_queries_defective: Counter<u64>,
    /// `ceyx_receipts_refused_total`.
    receipts_refused: Counter<u64>,
}

impl InstrumentsOf050 {
    /// The instruments made by `meter`.
    pub(super) fn new(meter: &Meter) -> Self {
        Self {
            requests_refused: meter.u64_counter("ceyx_requests_refused_total").build(),
            event_streams_open: meter.u64_gauge("ceyx_event_streams_open").build(),
            person_queue_length: meter
                .u64_histogram("ceyx_person_queue_length")
                .with_boundaries(QUEUE_BOUNDS.to_vec())
                .build(),
            accipiter_queries: meter.u64_counter("ceyx_accipiter_queries_total").build(),
            accipiter_query_duration: seconds_histogram(
                meter,
                "ceyx_accipiter_query_duration_seconds",
            ),
            accipiter_retries: meter.u64_counter("ceyx_accipiter_retries_total").build(),
            accipiter_queries_defective: counter_from_zero(
                meter,
                "ceyx_accipiter_queries_defective_total",
            ),
            receipts_refused: counter_from_zero(meter, "ceyx_receipts_refused_total"),
        }
    }
}

impl Metrics {
    /// The instruments of 0.5.0, when the handle records.
    fn of_0_5_0(&self) -> Option<&InstrumentsOf050> {
        self.0.as_deref().map(|instruments| &instruments.of_0_5_0)
    }

    /// Work of `class` was refused under overload: `ceyx_requests_refused_total` + 1.
    pub fn request_refused(&self, class: RefusedClass) {
        if let Some(instruments) = self.of_0_5_0() {
            instruments
                .requests_refused
                .add(1, &[KeyValue::new("class", class.0)]);
        }
    }

    /// `ceyx_event_streams_open` is `count`.
    pub fn event_streams_open(&self, count: u64) {
        if let Some(instruments) = self.of_0_5_0() {
            instruments.event_streams_open.record(count, &[]);
        }
    }

    /// `length` queries wait in the queue of a person: `ceyx_person_queue_length` records it.
    pub fn person_queue_length(&self, length: u64) {
        if let Some(instruments) = self.of_0_5_0() {
            instruments.person_queue_length.record(length, &[]);
        }
    }

    /// A query to Accipiter ended with `outcome` after `seconds`: `ceyx_accipiter_queries_total`
    /// + 1 and `ceyx_accipiter_query_duration_seconds` records `seconds`.
    pub fn accipiter_query_done(&self, outcome: Outcome, seconds: f64) {
        if let Some(instruments) = self.of_0_5_0() {
            instruments
                .accipiter_queries
                .add(1, &[KeyValue::new("outcome", outcome.name())]);
            instruments.accipiter_query_duration.record(seconds, &[]);
        }
    }

    /// `count` retries of a call to Accipiter had `decision`: `ceyx_accipiter_retries_total` +
    /// `count`; none says nothing.
    pub fn accipiter_retries(&self, decision: RetryDecision, count: u32) {
        if let Some(instruments) = self.of_0_5_0().filter(|_| count > 0) {
            instruments.accipiter_retries.add(
                u64::from(count),
                &[KeyValue::new("decision", decision.name())],
            );
        }
    }

    /// A query was refused by a defect of Ceyx (ERR-3.2): `ceyx_accipiter_queries_defective_total`
    /// + 1.
    pub fn accipiter_query_defective(&self) {
        if let Some(instruments) = self.of_0_5_0() {
            instruments.accipiter_queries_defective.add(1, &[]);
        }
    }

    /// A receipt was refused: `ceyx_receipts_refused_total` + 1.
    pub fn receipt_refused(&self) {
        if let Some(instruments) = self.of_0_5_0() {
            instruments.receipts_refused.add(1, &[]);
        }
    }
}
