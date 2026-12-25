//! The metrics of 0.1.0 and 0.2.0, their labels and their buckets (ADM-6.4, ADM-6.11, ADM-6.14).

use ceyx_contracts::error::ErrorClass;

use super::{Answer, Harness, holds};
use crate::{Door, Outcome, StorageOperation};

/// The names of the metrics of 0.1.0 (ADM-6.11).
const NAMES_OF_0_1_0: [&str; 11] = [
    "ceyx_requests_total",
    "ceyx_request_duration_seconds",
    "ceyx_requests_in_progress",
    "ceyx_storage_requests_total",
    "ceyx_storage_request_duration_seconds",
    "ceyx_storage_conflicts_total",
    "ceyx_storage_void_steps_total",
    "ceyx_feeds_round_age_seconds",
    "ceyx_index_entries",
    "ceyx_servers_alive",
    "ceyx_telemetry_dropped_total",
];

/// The names of the metrics of 0.2.0 (ADM-6.11).
const NAMES_OF_0_2_0: [&str; 2] = ["ceyx_sign_ins_total", "ceyx_sessions_open"];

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

/// The upper bounds of a histogram in seconds (ADM-6.14).
const BOUNDS: [f64; 13] = [
    0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0, 30.0, 60.0,
];

/// The body of the one metrics call made after every method was called once and 60 s passed.
async fn body_of_every_method() -> Vec<u8> {
    let harness = Harness::metrics(&[]);
    let metrics = harness.export.metrics();
    metrics.request_done(Door::Program, "GET /folders/{folder}", Outcome::Ok, 0.2);
    let _in_progress = metrics.request_started();
    metrics.storage_request_done(
        StorageOperation::Read,
        Outcome::Error(ErrorClass::Internal),
        0.03,
    );
    metrics.storage_conflict();
    metrics.storage_void_step();
    metrics.feeds_round_age(12.5);
    metrics.index_entries(42);
    metrics.servers_alive(2);
    metrics.sign_in_done(Outcome::Error(ErrorClass::NotSignedIn));
    metrics.sessions_open(5);
    harness.advance(60).await;
    let bodies = harness.metrics_bodies();
    assert_eq!(bodies.len(), 1);
    bodies[0].clone()
}

#[tokio::test]
async fn adm_6_11_a_request_and_its_labels() {
    let harness = Harness::metrics(&[]);
    harness
        .export
        .metrics()
        .request_done(Door::Web, "GET /folders/{folder}", Outcome::Ok, 0.2);
    harness.advance(60).await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "https://collector.test/v1/metrics");
    let body = &calls[0].1;
    for bytes in [
        &b"ceyx_requests_total"[..],
        b"ceyx_request_duration_seconds",
        b"door",
        b"web",
        b"route",
        b"GET /folders/{folder}",
        b"outcome",
        b"ok",
        b"service.name",
    ] {
        assert!(holds(body, bytes), "{}", String::from_utf8_lossy(bytes));
    }
}

#[tokio::test]
async fn adm_6_11_every_metric_of_0_1_0_is_sent() {
    let body = body_of_every_method().await;
    for name in NAMES_OF_0_1_0 {
        assert!(holds(&body, name.as_bytes()), "{name}");
    }
    for bytes in [
        &b"operation"[..],
        b"read",
        b"internal",
        b"signal",
        b"metrics",
    ] {
        assert!(holds(&body, bytes), "{}", String::from_utf8_lossy(bytes));
    }
}

#[tokio::test]
async fn adm_6_11_every_metric_of_0_2_0_is_sent() {
    let body = body_of_every_method().await;
    for name in NAMES_OF_0_2_0 {
        assert!(holds(&body, name.as_bytes()), "{name}");
    }
    assert!(holds(&body, b"not_signed_in"));
}

#[tokio::test]
async fn adm_6_11_a_sign_in_and_its_outcome() {
    let harness = Harness::metrics(&[]);
    harness.export.metrics().sign_in_done(Outcome::Ok);
    harness.advance(60).await;
    let bodies = harness.metrics_bodies();
    assert_eq!(bodies.len(), 1);
    for bytes in [&b"ceyx_sign_ins_total"[..], b"outcome", b"ok"] {
        assert!(
            holds(&bodies[0], bytes),
            "{}",
            String::from_utf8_lossy(bytes)
        );
    }
    assert!(!holds(&bodies[0], b"door"));
    assert!(!holds(&bodies[0], b"ceyx_sessions_open"));
}

#[tokio::test]
async fn adm_6_11_the_sessions_open() {
    let harness = Harness::metrics(&[]);
    harness.export.metrics().sessions_open(7);
    harness.advance(60).await;
    let bodies = harness.metrics_bodies();
    assert_eq!(bodies.len(), 1);
    assert!(holds(&bodies[0], b"ceyx_sessions_open"));
    assert!(!holds(&bodies[0], b"ceyx_sign_ins_total"));
}

#[tokio::test]
async fn adm_6_11_no_metric_of_a_later_version_is_sent() {
    let body = body_of_every_method().await;
    for name in LATER_NAMES {
        assert!(!holds(&body, name.as_bytes()), "{name}");
    }
}

#[tokio::test]
async fn adm_6_11_storage_operations_are_named() {
    let names = [
        StorageOperation::Read,
        StorageOperation::Create,
        StorageOperation::List,
        StorageOperation::Delete,
    ]
    .map(StorageOperation::name);
    assert_eq!(names, ["read", "create", "list", "delete"]);
}

#[tokio::test]
async fn adm_6_14_the_bounds_of_a_histogram_in_seconds() {
    let harness = Harness::metrics(&[]);
    harness
        .export
        .metrics()
        .storage_request_done(StorageOperation::List, Outcome::Ok, 0.07);
    harness.advance(60).await;
    let bodies = harness.metrics_bodies();
    assert_eq!(bodies.len(), 1);
    let bounds: Vec<u8> = BOUNDS
        .iter()
        .flat_map(|bound| bound.to_le_bytes())
        .collect();
    assert!(holds(&bodies[0], &bounds));
}

#[tokio::test]
async fn adm_6_11_nothing_is_recorded_without_a_metrics_destination() {
    let harness = Harness::logs(&[]);
    let metrics = harness.export.metrics();
    metrics.request_done(Door::Web, "GET /folders/{folder}", Outcome::Ok, 0.2);
    metrics.storage_conflict();
    harness.advance(60).await;
    harness.export.stop().await;
    assert!(harness.metrics_bodies().is_empty());
    assert!(harness.calls().is_empty());
}

#[tokio::test]
async fn adm_6_11_a_disabled_handle_records_nothing() {
    let metrics = crate::Metrics::disabled();
    metrics.request_done(Door::Host, "GET /folders/{folder}", Outcome::Ok, 0.2);
    metrics.servers_alive(1);
    metrics.sign_in_done(Outcome::Ok);
    metrics.sessions_open(1);
    let harness = Harness::metrics(&[Answer::Status(200)]);
    harness.advance(60).await;
    let bodies = harness.metrics_bodies();
    assert_eq!(bodies.len(), 1);
    assert!(!holds(&bodies[0], b"ceyx_requests_total"));
    assert!(!holds(&bodies[0], b"ceyx_servers_alive"));
    assert!(!holds(&bodies[0], b"ceyx_sign_ins_total"));
    assert!(!holds(&bodies[0], b"ceyx_sessions_open"));
}

/// The keys of every label the code of the metrics writes.
fn label_keys(source: &str) -> Vec<&str> {
    source
        .split("KeyValue::new(\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

#[test]
fn adm_6_4_no_label_holds_a_name() {
    let source = include_str!("../../metrics.rs");
    let of_0_3_0 = include_str!("../../metrics/of_0_3_0.rs");
    let keys: Vec<&str> = label_keys(source)
        .into_iter()
        .chain(label_keys(of_0_3_0))
        .collect();
    assert!(!keys.is_empty());
    for key in keys {
        assert!(
            ["door", "route", "outcome", "operation", "signal", "work"].contains(&key),
            "{key}"
        );
    }
    assert!(source.contains("route: &'static str"));
    assert!(!source.contains("route: &str"));
    assert!(!source.contains("route: String"));
}
