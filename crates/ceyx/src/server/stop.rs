//! Stopping a server (ADM-8.6, ADM-7.14): the signal to stop, then "not ready", the requests in
//! course given up to `server.drain` to finish, "leaving" written as the last record of the feed
//! (STO-7.8), the event streams ended (CON-33.4), the chain of the activity log closed (STO-8.3),
//! and the telemetry sent (ADM-6.12).

use std::sync::atomic::Ordering;
use std::time::Duration;

use ceyx_http_server::ServedConnections;
use tokio::sync::Notify;
use tokio::task::JoinSet;

use super::left_feed::leave;
use super::observability::Observability;
use super::shared::Shared;

/// How often the requests in course are counted while they finish.
const COUNT_EVERY: Duration = Duration::from_millis(50);

/// How long the end of the feed and of the chain may take after the drain: with the 30 seconds of
/// `server.drain` and the end of the process, within the 60 seconds of REL-4.5.
const END_LIMIT: Duration = Duration::from_secs(20);

/// How long a client may take to read the end of its answers, its event stream included.
const CLOSE_LIMIT: Duration = Duration::from_secs(5);

/// How long after the drain the telemetry waits for the last writes, so as to count them: what is
/// left of [`END_LIMIT`] is enough for a call in course and the last one of each signal.
const WRITE_LIMIT: Duration = Duration::from_secs(8);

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

/// What still runs of a server that accepts no more connections; by default nothing.
#[derive(Default)]
pub(crate) struct Running {
    /// The connections left open.
    pub(crate) connections: ServedConnections,
    /// The works the server does on its own, which end by themselves once it is stopping.
    pub(crate) works: JoinSet<()>,
}

/// Stops the server of `shared`, which already answers "not ready" and accepts no connection:
/// the requests in course finish for up to `server.drain`; then the event streams end with the
/// comment `: closing` (CON-33.4) and `running` ends; the feed, once no request holds
/// it, ends with "leaving", after which no request writes it; then the chain of the activity
/// log is closed by its one writer, the recorder. What cannot be done within the drain is left:
/// the other servers close a silent feed (STO-5.9), and the day-close work a chain left open
/// (STO-8.3). `observability` sends what it holds last, with the counts of all of it (ADM-6.12).
/// After the drain, what the store, a client or a destination does not answer within
/// [`END_LIMIT`] is left too, so that the process ends in the time of REL-4.5.
pub(crate) async fn stop(shared: &'static Shared, observability: &Observability, running: Running) {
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
    shared.streams.close();
    let Running {
        connections,
        mut works,
    } = running;
    let is_written = Notify::new();
    let writing = async {
        let ending = async { while works.join_next().await.is_some() {} };
        tokio::join!(end_writing(shared, remaining), ending);
        is_written.notify_one();
    };
    let closing = async {
        tokio::select! {
            () = connections.close() => {}
            () = shared.clock.sleep(CLOSE_LIMIT) => {}
        }
    };
    let sending = async {
        tokio::select! {
            () = is_written.notified() => {}
            () = shared.clock.sleep(remaining + WRITE_LIMIT) => {}
        }
        observability.stop().await;
    };
    tokio::select! {
        ((), (), ()) = async { tokio::join!(writing, closing, sending) } => {}
        () = shared.clock.sleep(remaining + END_LIMIT) => {}
    }
}

/// Ends what the server writes: its feed, taken within `remaining` once no request holds it, with
/// "leaving", then the chain of the activity log.
async fn end_writing(shared: &'static Shared, remaining: Duration) {
    let feed = tokio::select! {
        mut held = shared.feed.write() => held.take(),
        () = shared.clock.sleep(remaining) => None,
    };
    if let Some(feed) = feed {
        let _ = leave(shared, feed).await;
    }
    let _ = shared.recorder.close().await;
}
