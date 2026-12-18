//! Stopping a server (ADM-8.6, ADM-7.14): the signal to stop, then "not ready", the requests in
//! course given up to `server.drain` to finish, "leaving" written as the last record of the feed
//! (STO-7.8), and the chain of the activity log closed (STO-8.3).

use std::sync::atomic::Ordering;
use std::time::Duration;

use ceyx_activity_log::chain::ChainWriter;
use ceyx_storage::sequence::StepWriter;

use super::shared::Shared;

/// How often the requests in course are counted while they finish.
const COUNT_EVERY: Duration = Duration::from_millis(50);

/// Waits for the signal to stop: `SIGTERM` or `SIGINT` (ADM-7.14). When they cannot be
/// listened to, `SIGINT` alone, as the runtime gives it.
#[cfg(unix)]
pub(crate) async fn signal_to_stop() {
    use tokio::signal::unix::{SignalKind, signal};
    match (
        signal(SignalKind::terminate()),
        signal(SignalKind::interrupt()),
    ) {
        (Ok(mut terminate), Ok(mut interrupt)) => {
            tokio::select! {
                _ = terminate.recv() => {}
                _ = interrupt.recv() => {}
            }
        }
        _ => {
            let _ = tokio::signal::ctrl_c().await;
        }
    }
}

/// Waits for the signal to stop: Ctrl-C or Ctrl-Break (ADM-7.14). When they cannot be listened
/// to, Ctrl-C alone, as the runtime gives it.
#[cfg(windows)]
pub(crate) async fn signal_to_stop() {
    use tokio::signal::windows::{ctrl_break, ctrl_c};
    match (ctrl_c(), ctrl_break()) {
        (Ok(mut control_c), Ok(mut control_break)) => {
            tokio::select! {
                _ = control_c.recv() => {}
                _ = control_break.recv() => {}
            }
        }
        _ => {
            let _ = tokio::signal::ctrl_c().await;
        }
    }
}

/// Stops the server of `shared`, which already answers "not ready" and accepts no connection:
/// the requests in course finish for up to `server.drain`; then the feed, once no request holds
/// it, ends with "leaving", after which no request writes it; then the chain of the activity
/// log is closed. What cannot be done within the drain is left: the other servers close a
/// silent feed (STO-5.9), and the day-close work a chain left open (STO-8.3).
pub(crate) async fn stop(shared: &'static Shared) {
    let drain = shared.values.drain;
    let started = shared.clock.monotonic();
    let elapsed = || {
        shared
            .clock
            .monotonic()
            .duration_since(started)
            .unwrap_or_default()
    };
    while shared.in_course.load(Ordering::SeqCst) > 0 && elapsed() < drain {
        shared.clock.sleep(COUNT_EVERY).await;
    }
    let remaining = drain.saturating_sub(elapsed());
    let feed = tokio::select! {
        mut held = shared.feed.write() => held.take(),
        () = shared.clock.sleep(remaining) => None,
    };
    if let Some(feed) = feed {
        let _ = feed.into_inner().leave().await;
    }
    let mut chain = ChainWriter::new(StepWriter {
        store: shared.store,
        clock: shared.clock,
        randomness: shared.randomness,
        server: shared.server.clone(),
    });
    let _ = chain.close().await;
}
