//! The tests of the OTLP export (ADM-6.8 to ADM-6.15, ENG-4.2): a manual clock, scripted
//! randomness and a sender that keeps each call and answers what its script says.

mod batches;
mod logs;
mod metrics;
mod metrics_export;
mod metrics_of_0_3_0;
mod metrics_of_0_5_0;
mod traces;

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};

use crate::{OtlpDestinations, OtlpExport, OtlpSendFailure, OtlpSendFuture, OtlpSender};

/// 2026-12-10T09:00:00.123Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_200_123_000_000;
/// The version given to the export.
const VERSION: &str = "0.1.0";

/// What the sender answers to one call.
#[derive(Clone, Copy)]
enum Answer {
    /// This status.
    Status(u16),
    /// No answer: [`OtlpSendFailure`].
    Failure,
    /// A future that never ends.
    Never,
    /// A status 200 once the test releases the call.
    Held,
}

/// A sender that keeps each `(address, body)` and answers its script, then 200.
#[derive(Default)]
struct ScriptedSender {
    /// The calls received, in order.
    calls: Mutex<Vec<(String, Vec<u8>)>>,
    /// The answers not given yet.
    answers: Mutex<VecDeque<Answer>>,
    /// Releases a held call.
    release: Arc<tokio::sync::Notify>,
}

impl OtlpSender for ScriptedSender {
    fn send(&self, address: String, body: Vec<u8>) -> OtlpSendFuture {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((address, body));
        let answer = self
            .answers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front()
            .unwrap_or(Answer::Status(200));
        let release = Arc::clone(&self.release);
        Box::pin(async move {
            match answer {
                Answer::Held => {
                    release.notified().await;
                    Ok(200)
                }
                Answer::Status(status) => Ok(status),
                Answer::Failure => Err(OtlpSendFailure),
                Answer::Never => std::future::pending().await,
            }
        })
    }
}

/// A running export with its clock and its sender.
struct Harness {
    /// The clock of the export.
    clock: ManualClock,
    /// The sender of the export.
    sender: Arc<ScriptedSender>,
    /// The export.
    export: OtlpExport,
}

impl Harness {
    /// Starts an export to `destinations`, whose sender answers `answers` and whose randomness
    /// gives `random`.
    fn start(destinations: OtlpDestinations, answers: &[Answer], random: Vec<u8>) -> Harness {
        let clock = ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS));
        let sender = Arc::new(ScriptedSender::default());
        sender
            .answers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend(answers.iter().copied());
        let export = OtlpExport::start(
            Arc::new(clock.clone()),
            Arc::new(ScriptedRandomness::new(random)),
            Arc::clone(&sender) as Arc<dyn OtlpSender>,
            destinations,
            VERSION,
        )
        .expect("export");
        Harness {
            clock,
            sender,
            export,
        }
    }

    /// An export of logs only, to `https://collector.test`.
    fn logs(answers: &[Answer]) -> Harness {
        Harness::start(
            OtlpDestinations {
                logs: Some("https://collector.test".to_owned()),
                traces: None,
                metrics: None,
            },
            answers,
            Vec::new(),
        )
    }

    /// An export of traces only, to `https://collector.test`, with `random` as randomness.
    fn traces(random: Vec<u8>) -> Harness {
        Harness::start(
            OtlpDestinations {
                logs: None,
                traces: Some("https://collector.test".to_owned()),
                metrics: None,
            },
            &[],
            random,
        )
    }

    /// An export of metrics only, to `https://collector.test`, whose sender answers `answers`.
    fn metrics(answers: &[Answer]) -> Harness {
        Harness::start(
            OtlpDestinations {
                logs: None,
                traces: None,
                metrics: Some("https://collector.test".to_owned()),
            },
            answers,
            Vec::new(),
        )
    }

    /// Lets the tasks run until they wait, advances the clock by `seconds` and lets them run
    /// again.
    async fn advance(&self, seconds: u64) {
        settle().await;
        self.clock.advance(Duration::from_secs(seconds));
        settle().await;
    }

    /// The bodies of the calls to `/v1/metrics`, in order.
    fn metrics_bodies(&self) -> Vec<Vec<u8>> {
        self.calls()
            .into_iter()
            .filter(|(address, _)| address == "https://collector.test/v1/metrics")
            .map(|(_, body)| body)
            .collect()
    }

    /// Runs `emit` with the log lines of the export as subscriber.
    fn emit(&self, emit: impl FnOnce()) {
        let log_lines = self.export.log_lines().expect("log lines");
        tracing::subscriber::with_default(log_lines, emit);
    }

    /// Lets the tasks run until they wait, advances the clock by 5 s and lets them run again.
    async fn advance_five_seconds(&self) {
        settle().await;
        self.clock.advance(Duration::from_secs(5));
        settle().await;
    }

    /// Releases the call that is held.
    fn release(&self) {
        self.sender.release.notify_one();
    }

    /// The calls received so far.
    fn calls(&self) -> Vec<(String, Vec<u8>)> {
        self.sender
            .calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// Lets the other tasks run until they wait.
async fn settle() {
    for _ in 0..50 {
        tokio::task::yield_now().await;
    }
}

/// Whether `body` holds `bytes` as a run.
fn holds(body: &[u8], bytes: &[u8]) -> bool {
    body.windows(bytes.len()).any(|window| window == bytes)
}

/// How many times `body` holds `bytes` as a run.
fn count(body: &[u8], bytes: &[u8]) -> usize {
    body.windows(bytes.len())
        .filter(|window| *window == bytes)
        .count()
}
