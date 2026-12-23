//! The queue, the batches, the drops and the last call (ADM-6.10, ADM-6.12).

use tracing::info;

use super::{Answer, Harness, settle};
use crate::Signal;

/// Emits `count` events through the export of `harness`.
fn emit_events(harness: &Harness, count: usize) {
    harness.emit(|| {
        for _ in 0..count {
            info!(event = "x");
        }
    });
}

/// How many log records a body of the export carries: one `message` attribute each.
fn records(body: &[u8]) -> usize {
    super::count(body, b"message")
}

#[tokio::test]
async fn adm_6_12_a_batch_leaves_every_five_seconds() {
    let harness = Harness::logs(&[]);
    emit_events(&harness, 511);
    settle().await;
    assert!(harness.calls().is_empty());
    harness.advance_five_seconds().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(records(&calls[0].1), 511);
}

#[tokio::test]
async fn adm_6_12_a_batch_leaves_at_once_when_512_wait() {
    let harness = Harness::logs(&[]);
    emit_events(&harness, 512);
    settle().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(records(&calls[0].1), 512);
}

#[tokio::test]
async fn adm_6_12_the_513th_waits_for_the_tick() {
    let harness = Harness::logs(&[]);
    emit_events(&harness, 513);
    settle().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(records(&calls[0].1), 512);
    harness.advance_five_seconds().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(records(&calls[1].1), 1);
}

#[tokio::test]
async fn adm_6_10_a_full_queue_drops_and_counts() {
    let harness = Harness::logs(&[Answer::Never]);
    emit_events(&harness, 512);
    settle().await;
    assert_eq!(harness.calls().len(), 1);
    emit_events(&harness, 2_048);
    assert_eq!(harness.export.dropped(Signal::Logs), 0);
    emit_events(&harness, 1);
    assert_eq!(harness.export.dropped(Signal::Logs), 1);
    assert_eq!(harness.export.dropped(Signal::Traces), 0);
    settle().await;
    assert_eq!(harness.calls().len(), 1);
}

#[tokio::test]
async fn adm_6_12_a_status_other_than_2xx_drops_what_it_carried() {
    let harness = Harness::logs(&[Answer::Status(500), Answer::Status(200)]);
    emit_events(&harness, 3);
    harness.advance_five_seconds().await;
    assert_eq!(harness.export.dropped(Signal::Logs), 3);
    harness.advance_five_seconds().await;
    assert_eq!(harness.calls().len(), 1);
}

#[tokio::test]
async fn adm_6_12_a_failed_call_drops_what_it_carried() {
    let harness = Harness::logs(&[Answer::Failure]);
    emit_events(&harness, 2);
    harness.advance_five_seconds().await;
    assert_eq!(harness.calls().len(), 1);
    assert_eq!(harness.export.dropped(Signal::Logs), 2);
}

#[tokio::test]
async fn adm_6_12_stop_sends_what_waits_in_one_last_call() {
    let harness = Harness::logs(&[]);
    emit_events(&harness, 3);
    harness.export.stop().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(records(&calls[0].1), 3);
    emit_events(&harness, 1);
    assert_eq!(harness.export.dropped(Signal::Logs), 1);
}

#[tokio::test]
async fn adm_6_12_the_last_call_carries_everything_that_waits() {
    let harness = Harness::logs(&[]);
    emit_events(&harness, 600);
    settle().await;
    assert_eq!(harness.calls().len(), 1);
    emit_events(&harness, 700);
    harness.export.stop().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(records(&calls[1].1), 788);
}

#[tokio::test]
async fn adm_6_12_stop_lets_the_call_in_progress_finish_first() {
    let harness = Harness::logs(&[Answer::Held]);
    emit_events(&harness, 512);
    settle().await;
    emit_events(&harness, 3);
    let stop = harness.export.stop();
    tokio::pin!(stop);
    let stopped = tokio::select! {
        biased;
        () = &mut stop => true,
        () = settle() => false,
    };
    assert!(!stopped);
    assert_eq!(harness.calls().len(), 1);
    harness.release();
    stop.await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(records(&calls[0].1), 512);
    assert_eq!(records(&calls[1].1), 3);
    assert_eq!(harness.export.dropped(Signal::Logs), 0);
}

#[tokio::test]
async fn adm_6_12_a_stop_during_a_call_sends_everything_in_one_last_call() {
    let harness = Harness::logs(&[Answer::Held]);
    emit_events(&harness, 512);
    settle().await;
    emit_events(&harness, 1_300);
    let stop = harness.export.stop();
    harness.release();
    stop.await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(records(&calls[0].1), 512);
    assert_eq!(records(&calls[1].1), 1_300);
}
