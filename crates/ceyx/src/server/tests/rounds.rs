//! The rounds the server runs while it serves (ADM-6.1, ADM-7.13): following the feeds notes a
//! complete round, keeping the issuer loads it, and both end once the server is stopping; the
//! signal to stop is `SIGTERM` (ADM-7.14); and stopping gives the requests in course up to
//! `server.drain` before "leaving" (ADM-8.6).

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, Randomness, WallTime};
use ceyx_crypto::SystemRandomness;

use super::{built, configuration, folder, free_port, provider};
use crate::server::observability::Observability;
use crate::server::rounds::{follow_feeds, keep_issuers};
use crate::server::shared::Shared;
use crate::server::stop::{Running, stop};

/// A server state of the store folder `name`, and its manual clock.
fn state(name: &str) -> (&'static Shared, Arc<ManualClock>) {
    let folder = folder(name);
    let text = std::fs::read_to_string(configuration(&folder, free_port())).unwrap();
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
        1_796_893_200_000_000_000,
    )));
    let randomness: &'static dyn Randomness = Box::leak(Box::new(SystemRandomness));
    let (shared, _) = built(&folder, &text, &clock, randomness, provider());
    (shared, clock)
}

/// Runs `future` to its end on a runtime of its own.
fn block_on<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(future)
}

/// Lets `rounds` run until `done` holds of `shared`, then stops it and waits for its end.
fn run_until(
    shared: &'static Shared,
    clock: &ManualClock,
    rounds: impl std::future::Future<Output = ()>,
    done: impl Fn(&Shared) -> bool,
) {
    let finished = std::sync::atomic::AtomicBool::new(false);
    block_on(async {
        let rounds = async {
            rounds.await;
            finished.store(true, Ordering::SeqCst);
        };
        let watch = async {
            while !done(shared) {
                tokio::task::yield_now().await;
            }
            shared.begin_stopping();
            while !finished.load(Ordering::SeqCst) {
                clock.advance(Duration::from_mins(1));
                tokio::task::yield_now().await;
            }
        };
        tokio::join!(rounds, watch);
    });
}

#[test]
fn adm_6_1_following_the_feeds_notes_a_complete_round_until_stopping() {
    let (shared, clock) = state("rounds-follow");
    assert!(shared.last_complete_round().is_none());
    run_until(shared, &clock, follow_feeds(shared, false), |shared| {
        shared.last_complete_round().is_some()
    });
    assert!(shared.last_complete_round().is_some());
}

#[test]
fn adm_6_1_keeping_the_issuer_loads_it_until_stopping() {
    let (shared, clock) = state("rounds-issuer");
    run_until(shared, &clock, keep_issuers(shared), |shared| {
        shared.issuers.is_loaded()
    });
    assert!(shared.issuers.is_loaded());
}

#[test]
fn adm_8_6_stopping_waits_for_the_request_in_course_then_leaves() {
    let (shared, clock) = state("rounds-drain");
    shared.in_course.store(1, Ordering::SeqCst);
    block_on(async {
        let advance = async {
            for step in 0..13 {
                if step == 10 {
                    shared.in_course.store(0, Ordering::SeqCst);
                }
                tokio::task::yield_now().await;
                clock.advance(Duration::from_millis(50));
            }
        };
        let log = Observability::default();
        tokio::join!(stop(shared, &log, Running::default()), advance);
    });
    assert!(block_on(shared.feed.read()).is_none());
}

#[cfg(unix)]
#[test]
fn adm_7_14_sigterm_is_the_signal_to_stop() {
    use crate::server::stop::signal_to_stop;
    block_on(async {
        let mut signal = Box::pin(signal_to_stop());
        tokio::select! {
            biased;
            () = &mut signal => panic!("no signal was sent yet"),
            () = std::future::ready(()) => {}
        }
        let sent = std::process::Command::new("kill")
            .arg("-TERM")
            .arg(std::process::id().to_string())
            .status()
            .unwrap();
        assert!(sent.success());
        signal.await;
    });
}
