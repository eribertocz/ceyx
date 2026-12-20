//! The metrics of 0.3.0: their names, types, labels and closed label values (ADM-6.4,
//! ADM-6.10, ADM-6.11).

use ceyx_contracts::error::ErrorClass;

use super::{Answer, Harness, holds};
use crate::{ActivityOutcome, Door, MaintenanceWork, Outcome, Signal};

/// The field number of `gauge` in an OTLP `Metric`, as the key byte of its length-delimited
/// field.
const GAUGE: u8 = 0x2a;
/// The key byte of `sum` in an OTLP `Metric`: a counter.
const SUM: u8 = 0x3a;
/// The key byte of `histogram` in an OTLP `Metric`.
const HISTOGRAM: u8 = 0x4a;

/// Each metric of 0.3.0 and the key byte of its type (ADM-6.11).
const METRICS_OF_0_3_0: [(&str, u8); 8] = [
    ("ceyx_refusals_without_session_total", SUM),
    ("ceyx_requests_over_limit_total", SUM),
    ("ceyx_activity_records_total", SUM),
    ("ceyx_activity_days_closed_total", SUM),
    ("ceyx_maintenance_turns_total", SUM),
    ("ceyx_maintenance_turn_duration_seconds", HISTOGRAM),
    ("ceyx_index_memory_bytes", GAUGE),
    ("ceyx_imports_total", SUM),
];

/// The names of the metrics whose "From" is after 0.3.0 (ADM-6.11).
const LATER_NAMES: [&str; 8] = [
    "ceyx_requests_refused_total",
    "ceyx_event_streams_open",
    "ceyx_person_queue_length",
    "ceyx_accipiter_queries_total",
    "ceyx_accipiter_query_duration_seconds",
    "ceyx_accipiter_retries_total",
    "ceyx_receipts_refused_total",
    "ceyx_exports_running",
];

/// The bytes that open the OTLP `Metric` named `name` whose data is of `kind`: its name, then
/// its data, with no description and no unit.
fn metric_start(name: &str, kind: u8) -> Vec<u8> {
    let mut bytes = vec![0x0a, u8::try_from(name.len()).unwrap_or(u8::MAX)];
    bytes.extend_from_slice(name.as_bytes());
    bytes.push(kind);
    bytes
}

/// The bytes of the OTLP attribute `key` = `value`, a string.
fn label(key: &str, value: &str) -> Vec<u8> {
    let length = |text: &str| u8::try_from(text.len()).unwrap_or(u8::MAX);
    let mut bytes = vec![0x0a, length(key)];
    bytes.extend_from_slice(key.as_bytes());
    bytes.extend_from_slice(&[0x12, length(value) + 2, 0x0a, length(value)]);
    bytes.extend_from_slice(value.as_bytes());
    bytes
}

/// Every closed value of the label `outcome` of the activity log.
const ACTIVITY_OUTCOMES: [ActivityOutcome; 4] = [
    ActivityOutcome::Attempted,
    ActivityOutcome::Done,
    ActivityOutcome::Refused,
    ActivityOutcome::Failed,
];

/// Every closed value of the label `work`.
const WORKS: [MaintenanceWork; 4] = [
    MaintenanceWork::Snapshots,
    MaintenanceWork::DayClose,
    MaintenanceWork::Cleaning,
    MaintenanceWork::Verification,
];

/// The body of the one metrics call made after every method of 0.3.0 was called and 60 s
/// passed.
async fn body_of_every_method_of_0_3_0() -> Vec<u8> {
    let harness = Harness::metrics(&[]);
    let metrics = harness.export.metrics();
    metrics.refusal_without_session();
    metrics.request_over_limit(Door::Public);
    for outcome in ACTIVITY_OUTCOMES {
        metrics.activity_recorded(outcome);
    }
    metrics.activity_day_closed();
    for work in WORKS {
        metrics.maintenance_turn_done(work, Outcome::Ok, 0.4);
    }
    metrics.maintenance_turn_done(
        MaintenanceWork::Cleaning,
        Outcome::Error(ErrorClass::Unavailable),
        1.5,
    );
    metrics.index_memory(1_048_576);
    metrics.import_done(Outcome::Error(ErrorClass::InvalidDocument));
    harness.advance(60).await;
    let bodies = harness.metrics_bodies();
    assert_eq!(bodies.len(), 1);
    bodies[0].clone()
}

#[tokio::test]
async fn adm_6_4_every_metric_of_0_3_0_has_its_name_and_type() {
    let body = body_of_every_method_of_0_3_0().await;
    for (name, kind) in METRICS_OF_0_3_0 {
        assert!(holds(&body, &metric_start(name, kind)), "{name}");
    }
}

#[tokio::test]
async fn adm_6_4_the_labels_of_0_3_0_and_their_closed_values() {
    let body = body_of_every_method_of_0_3_0().await;
    let mut labels = vec![
        label("door", "public"),
        label("outcome", "ok"),
        label("outcome", "unavailable"),
        label("outcome", "invalid_document"),
    ];
    for outcome in ACTIVITY_OUTCOMES {
        labels.push(label("outcome", outcome.name()));
    }
    for work in WORKS {
        labels.push(label("work", work.name()));
    }
    for bytes in labels {
        assert!(holds(&body, &bytes), "{}", String::from_utf8_lossy(&bytes));
    }
}

#[test]
fn adm_6_4_the_closed_values_of_activity_outcome_and_work() {
    assert_eq!(
        ACTIVITY_OUTCOMES.map(ActivityOutcome::name),
        ["attempted", "done", "refused", "failed"]
    );
    assert_eq!(
        WORKS.map(MaintenanceWork::name),
        ["snapshots", "day_close", "cleaning", "verification"]
    );
}

#[tokio::test]
async fn adm_6_4_each_metric_of_0_3_0_carries_only_its_labels() {
    let harness = Harness::metrics(&[]);
    let metrics = harness.export.metrics();
    metrics.refusal_without_session();
    metrics.activity_day_closed();
    metrics.index_memory(10);
    harness.advance(60).await;
    let bodies = harness.metrics_bodies();
    assert_eq!(bodies.len(), 1);
    for key in ["door", "outcome", "work", "route", "operation"] {
        assert!(!holds(&bodies[0], &label_key(key)), "{key}");
    }
}

/// The bytes that open the OTLP attribute whose key is `key`.
fn label_key(key: &str) -> Vec<u8> {
    let mut bytes = vec![0x0a, u8::try_from(key.len()).unwrap_or(u8::MAX)];
    bytes.extend_from_slice(key.as_bytes());
    bytes.push(0x12);
    bytes
}

#[tokio::test]
async fn adm_6_4_the_duration_of_a_turn_is_labeled_by_work_alone() {
    let harness = Harness::metrics(&[]);
    harness
        .export
        .metrics()
        .maintenance_turn_done(MaintenanceWork::Snapshots, Outcome::Ok, 0.2);
    harness.advance(60).await;
    let bodies = harness.metrics_bodies();
    assert_eq!(bodies.len(), 1);
    assert_eq!(super::count(&bodies[0], &label("work", "snapshots")), 2);
    assert_eq!(super::count(&bodies[0], &label("outcome", "ok")), 1);
}

#[tokio::test]
async fn adm_6_4_no_metric_after_0_3_0_is_sent() {
    let body = body_of_every_method_of_0_3_0().await;
    for name in LATER_NAMES {
        assert!(!holds(&body, name.as_bytes()), "{name}");
    }
}

#[tokio::test]
async fn adm_6_10_recording_never_fails_and_a_refused_call_is_counted() {
    let harness = Harness::metrics(&[Answer::Status(503)]);
    let metrics = harness.export.metrics();
    metrics.refusal_without_session();
    metrics.request_over_limit(Door::Program);
    metrics.activity_recorded(ActivityOutcome::Done);
    metrics.import_done(Outcome::Ok);
    harness.advance(60).await;
    assert_eq!(harness.export.dropped(Signal::Metrics), 1);
    metrics.refusal_without_session();
    harness.advance(60).await;
    let bodies = harness.metrics_bodies();
    assert_eq!(bodies.len(), 2);
    assert!(holds(&bodies[1], b"ceyx_telemetry_dropped_total"));
}

#[test]
fn adm_6_4_a_disabled_handle_records_the_metrics_of_0_3_0_as_nothing() {
    let metrics = crate::Metrics::disabled();
    metrics.refusal_without_session();
    metrics.request_over_limit(Door::Web);
    metrics.activity_recorded(ActivityOutcome::Refused);
    metrics.activity_day_closed();
    metrics.maintenance_turn_done(MaintenanceWork::DayClose, Outcome::Ok, 0.1);
    metrics.index_memory(1);
    metrics.import_done(Outcome::Ok);
}
