//! The rhythm of the metrics, their cumulative values, their drops and the last call
//! (ADM-6.10, ADM-6.12).

use std::sync::atomic::{AtomicU64, Ordering};

use tracing::info;

use super::{Answer, Harness, holds};
use crate::{
    ActivityOutcome, Door, MaintenanceWork, OtlpDestinations, Outcome, Signal, StorageOperation,
};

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
async fn rel_4_9_adm_6_11_a_counter_without_a_label_is_sent_from_the_start_with_the_value_0() {
    let harness = Harness::metrics(&[]);
    harness.export.stop().await;
    let bodies = harness.metrics_bodies();
    for name in [
        "ceyx_storage_conflicts_total",
        "ceyx_storage_void_steps_total",
        "ceyx_refusals_without_session_total",
        "ceyx_activity_days_closed_total",
    ] {
        let place = bodies[0]
            .windows(name.len())
            .position(|window| window == name.as_bytes())
            .unwrap_or_else(|| panic!("{name}"));
        let end = bodies[0].len().min(place + name.len() + 40);
        let after = &bodies[0][place..end];
        assert!(holds(after, &integer_point(0)), "{name}");
    }
}

#[tokio::test]
async fn rel_4_9_what_is_dropped_is_sent_as_0_for_each_signal_with_a_destination() {
    let to = Some("https://collector.test".to_owned());
    let every = OtlpDestinations {
        logs: to.clone(),
        traces: to.clone(),
        metrics: to,
    };
    let metrics_alone = OtlpDestinations {
        logs: None,
        traces: None,
        ..every.clone()
    };
    for (destinations, signals) in [
        (every, &["logs", "traces", "metrics"][..]),
        (metrics_alone, &["metrics"]),
    ] {
        let harness = Harness::start(destinations, &[], Vec::new());
        harness.export.stop().await;
        let body = &harness.metrics_bodies()[0];
        for signal in ["logs", "traces", "metrics"] {
            let length = u8::try_from(signal.len()).unwrap();
            let mut point = integer_point(0);
            point.extend([0x3a, length + 12, 0x0a, 6]);
            point.extend(b"signal");
            point.extend([0x12, length + 2, 0x0a, length]);
            point.extend(signal.as_bytes());
            assert_eq!(holds(body, &point), signals.contains(&signal), "{signal}");
        }
    }
}

#[tokio::test]
async fn rel_4_9_a_counter_with_a_label_is_sent_from_its_first_event() {
    let harness = Harness::metrics(&[]);
    harness.advance(60).await;
    let metrics = harness.export.metrics();
    metrics.request_done(Door::Web, "GET /", Outcome::Ok, 0.1);
    metrics.storage_request_done(StorageOperation::Read, Outcome::Ok, 0.1);
    metrics.sign_in_done(Outcome::Ok);
    metrics.request_over_limit(Door::Web);
    metrics.activity_recorded(ActivityOutcome::Done);
    metrics.maintenance_turn_done(MaintenanceWork::Cleaning, Outcome::Ok, 0.1);
    metrics.import_done(Outcome::Ok);
    harness.advance(60).await;
    let bodies = harness.metrics_bodies();
    for name in [
        "ceyx_requests_total",
        "ceyx_storage_requests_total",
        "ceyx_sign_ins_total",
        "ceyx_requests_over_limit_total",
        "ceyx_activity_records_total",
        "ceyx_maintenance_turns_total",
        "ceyx_imports_total",
    ] {
        assert!(!holds(&bodies[0], name.as_bytes()), "{name}");
        assert!(holds(&bodies[1], name.as_bytes()), "{name}");
    }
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
