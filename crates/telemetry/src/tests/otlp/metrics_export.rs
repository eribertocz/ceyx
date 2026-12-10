//! The rhythm of the metrics, their cumulative values, their drops and the last call
//! (ADM-6.10, ADM-6.12).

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
