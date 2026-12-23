//! The rhythm of the metrics, their cumulative values, their drops and the last call
//! (ADM-6.10, ADM-6.12).

use std::sync::atomic::{AtomicU64, Ordering};

use tracing::info;

use super::{Answer, Harness, holds};
use crate::{OtlpDestinations, Signal};

/// The bytes of a data point whose integer value is `value`: field 6 of `NumberDataPoint`,
/// `as_int`, a fixed 64-bit integer.
fn integer_point(value: u64) -> Vec<u8> {
    let mut bytes = vec![0x31];
    bytes.extend_from_slice(&value.to_le_bytes());
    bytes
}

#[tokio::test]
async fn adm_6_12_metrics_leave_every_sixty_seconds() {
    let harness = Harness::metrics(&[]);
    harness.export.metrics().storage_conflict();
    harness.advance(59).await;
    assert!(harness.calls().is_empty());
    harness.advance(1).await;
    assert_eq!(harness.calls().len(), 1);
}

#[tokio::test]
async fn adm_6_12_values_are_cumulative() {
    let harness = Harness::metrics(&[]);
    let metrics = harness.export.metrics();
    metrics.storage_conflict();
    harness.advance(60).await;
    metrics.storage_conflict();
    harness.advance(60).await;
    let bodies = harness.metrics_bodies();
    assert_eq!(bodies.len(), 2);
    assert!(holds(&bodies[0], &integer_point(1)));
    assert!(holds(&bodies[1], &integer_point(2)));
}

#[tokio::test]
async fn adm_6_12_a_refused_call_is_dropped_and_not_sent_again() {
    let harness = Harness::metrics(&[Answer::Status(500)]);
    let metrics = harness.export.metrics();
    metrics.storage_void_step();
    harness.advance(60).await;
    assert_eq!(harness.export.dropped(Signal::Metrics), 1);
    metrics.storage_void_step();
    harness.advance(60).await;
    let bodies = harness.metrics_bodies();
    assert_eq!(bodies.len(), 2);
    assert!(holds(&bodies[1], &integer_point(2)));
    assert_eq!(harness.export.dropped(Signal::Metrics), 1);
}

#[tokio::test]
async fn adm_6_12_a_failed_call_is_dropped() {
    let harness = Harness::metrics(&[Answer::Failure]);
    harness.advance(60).await;
    assert_eq!(harness.metrics_bodies().len(), 1);
    assert_eq!(harness.export.dropped(Signal::Metrics), 1);
}

#[tokio::test]
async fn adm_6_12_stop_sends_one_last_call() {
    let harness = Harness::metrics(&[]);
    harness.export.metrics().index_entries(7);
    harness.export.stop().await;
    let bodies = harness.metrics_bodies();
    assert_eq!(bodies.len(), 1);
    assert!(holds(&bodies[0], b"ceyx_index_entries"));
}

#[tokio::test]
async fn adm_6_10_the_last_call_counts_the_logs_dropped() {
    let harness = Harness::start(
        OtlpDestinations {
            logs: Some("https://collector.test".to_owned()),
            traces: None,
            metrics: Some("https://collector.test".to_owned()),
        },
        &[Answer::Failure],
        Vec::new(),
    );
    harness.emit(|| {
        info!(event = "x");
        info!(event = "x");
    });
    harness.advance(5).await;
    assert_eq!(harness.export.dropped(Signal::Logs), 2);
    harness.export.stop().await;
    let bodies = harness.metrics_bodies();
    assert_eq!(bodies.len(), 1);
    let body = &bodies[0];
    assert!(holds(body, b"ceyx_telemetry_dropped_total"));
    assert!(holds(body, b"\x0a\x06signal\x12\x06\x0a\x04logs"));
    assert!(holds(body, &integer_point(2)));
    assert!(!holds(body, b"traces"));
}

#[tokio::test]
async fn adm_6_11_the_requests_in_progress_are_counted_while_they_live() {
    let harness = Harness::metrics(&[]);
    let metrics = harness.export.metrics();
    let started: Vec<_> = (0..5).map(|_| metrics.request_started()).collect();
    harness.advance(60).await;
    drop(started);
    harness.advance(60).await;
    let bodies = harness.metrics_bodies();
    assert!(holds(&bodies[0], b"ceyx_requests_in_progress"));
    assert!(holds(&bodies[0], &integer_point(5)));
    assert!(!holds(&bodies[1], &integer_point(5)));
}

#[tokio::test]
async fn adm_6_11_a_counter_without_a_label_is_sent_from_the_start_with_the_value_0() {
    let harness = Harness::metrics(&[]);
    harness.export.stop().await;
    let bodies = harness.metrics_bodies();
    for name in [
        "ceyx_storage_conflicts_total",
        "ceyx_storage_void_steps_total",
        "ceyx_refusals_without_session_total",
        "ceyx_activity_days_closed_total",
    ] {
        assert!(holds(&bodies[0], name.as_bytes()), "{name}");
    }
    assert!(!holds(&bodies[0], b"ceyx_imports_total"));
}

#[tokio::test]
async fn adm_6_11_adm_6_12_the_gauges_are_read_just_before_each_call() {
    let harness = Harness::metrics(&[]);
    let read = AtomicU64::new(40);
    harness.export.read_gauges(move |metrics| {
        metrics.servers_alive(read.fetch_add(1, Ordering::SeqCst));
    });
    harness.advance(60).await;
    harness.export.stop().await;
    let bodies = harness.metrics_bodies();
    assert!(holds(&bodies[0], &integer_point(40)));
    assert!(holds(&bodies[1], &integer_point(41)));
    // Without a destination nothing reads them.
    Harness::logs(&[])
        .export
        .read_gauges(|_| panic!("read for nobody"));
}
