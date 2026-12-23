//! The sessions whose access tokens this server keeps renewed: each one met on a request, with
//! what its renewal waits for and when it is looked at again (SGN-5.3 to SGN-5.5).

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Duration;

use ceyx_clock_and_randomness::{MonotonicInstant, WallTime};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::SessionsSessionKind;
use ceyx_events::{SessionLifetimes, SessionTimes, has_come};
use ceyx_sign_in::renewal::{HeldClaim, KeptRenewal, Renewal, WatchedClaim};
use ceyx_sign_in::session::SessionRecord;
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::session::SessionIdentifier;

/// How often a session is looked at while its renewal is not due, or another server holds its
/// claim: once a second, so that a renewal starts at most a second after it is due (SGN-5.3)
/// and a watched claim is read at every round (STO-7.2).
pub(crate) const LOOK_EVERY: Duration = Duration::from_secs(1);

/// What the renewal of a session waits for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Waiting {
    /// The access token to be due (SGN-5.3).
    Due,
    /// The result of the claim another server holds (SGN-5.4).
    Watching(WatchedClaim),
    /// The pause after a try that could not reach the provider (SGN-5.5).
    Unreachable(HeldClaim),
    /// The end of the read-only mode, which refused the step of the renewal (ADM-6.6).
    Unwritten(KeptRenewal),
}

/// A session this server keeps renewed.
struct Tracked {
    /// Its identifier, as its cookie carries it (SGN-4.1); never written anywhere (SGN-1.3).
    identifier: SessionIdentifier,
    /// Its issuer, which says whose provider renews it (REL-5.6).
    issuer: String,
    /// Its kind and its times, as the last request or renewal that met it read them.
    times: (SessionsSessionKind, SessionTimes),
    /// What its renewal waits for.
    waiting: Waiting,
    /// When it is looked at again, on the server's monotonic clock (STO-1.8).
    next: MonotonicInstant,
}

/// One session to look at now: its identifier, its issuer and what its renewal waits for.
pub(crate) struct Looked {
    /// The identifier.
    pub(crate) identifier: SessionIdentifier,
    /// The issuer.
    pub(crate) issuer: String,
    /// What its renewal waits for.
    pub(crate) waiting: Waiting,
}

/// The sessions this server keeps renewed, by the name of their sequence (SGN-4.2).
#[derive(Default)]
pub(crate) struct RenewedSessions {
    /// The sessions.
    tracked: Mutex<BTreeMap<SequenceName, Tracked>>,
}

/// The kind and the times of `record`.
fn times_of(record: &SessionRecord) -> (SessionsSessionKind, SessionTimes) {
    (
        record.entry.kind,
        SessionTimes {
            started: record.entry.started,
            last_used: record.last_used,
        },
    )
}

/// Whether a session of `times` has ended by time at `now` (SGN-4.3): a session of a person,
/// at its idle end or its longest life, whichever comes first (SGN-2.10).
fn ended_by_time(
    times: &(SessionsSessionKind, SessionTimes),
    lifetimes: &SessionLifetimes,
    now: WallTime,
) -> bool {
    match times.0 {
        SessionsSessionKind::Person => has_come(now, lifetimes.first_end(times.1).at),
        SessionsSessionKind::Screen => false,
    }
}

impl RenewedSessions {
    /// Keeps renewed the session `identifier`, found valid with `record` at `now`: a session
    /// met for the first time is looked at at once; one already kept takes the times of
    /// `record`.
    pub(crate) fn track(
        &self,
        identifier: &SessionIdentifier,
        record: &SessionRecord,
        now: MonotonicInstant,
    ) -> Result<(), Failure> {
        let sequence = identifier.sequence()?;
        let mut tracked = self.tracked.lock().map_err(|_| Failure::internal())?;
        let times = times_of(record);
        if let Some(kept) = tracked.get_mut(&sequence) {
            kept.times = times;
        } else {
            let kept = Tracked {
                identifier: identifier.clone(),
                issuer: record.entry.person.issuer().to_owned(),
                times,
                waiting: Waiting::Due,
                next: now,
            };
            tracked.insert(sequence, kept);
        }
        Ok(())
    }

    /// The sessions to look at at `now`, the monotonic instant, and `wall`, the wall time: those
    /// whose instant has come. A session that ended by time is no longer kept, and never
    /// renewed (SGN-1.2).
    pub(crate) fn due(
        &self,
        now: MonotonicInstant,
        wall: WallTime,
        lifetimes: &SessionLifetimes,
    ) -> Vec<Looked> {
        let Ok(mut tracked) = self.tracked.lock() else {
            return Vec::new();
        };
        tracked.retain(|_, kept| !ended_by_time(&kept.times, lifetimes, wall));
        tracked
            .values()
            .filter(|kept| now.duration_since(kept.next).is_some())
            .map(|kept| Looked {
                identifier: kept.identifier.clone(),
                issuer: kept.issuer.clone(),
                waiting: kept.waiting.clone(),
            })
            .collect()
    }

    /// Takes in `outcome`, the answer of the renewal of `looked` at `now`: a session that ended,
    /// or that no server gave, is no longer kept; a session renewed or not due is looked at
    /// again after [`LOOK_EVERY`], as is a watched claim; a try that could not reach the
    /// provider is made again after its pause (SGN-5.5). After any other failure the session
    /// waits as it did, and is looked at again after [`LOOK_EVERY`].
    pub(crate) fn answered(
        &self,
        looked: Looked,
        outcome: Result<Renewal, Failure>,
        now: MonotonicInstant,
    ) -> Result<(), Failure> {
        let sequence = looked.identifier.sequence()?;
        let mut tracked = self.tracked.lock().map_err(|_| Failure::internal())?;
        let (waiting, after, times) = match outcome {
            Ok(Renewal::NotDue) => (Waiting::Due, LOOK_EVERY, None),
            Ok(Renewal::Renewed(record)) => (Waiting::Due, LOOK_EVERY, Some(times_of(&record))),
            Ok(Renewal::Watching(watched)) => (Waiting::Watching(watched), LOOK_EVERY, None),
            Ok(Renewal::Unreachable(held)) => {
                let pause = held.pause();
                (Waiting::Unreachable(held), pause, None)
            }
            Ok(Renewal::Unwritten(kept)) => (Waiting::Unwritten(kept), LOOK_EVERY, None),
            Ok(Renewal::Ended) => {
                tracked.remove(&sequence);
                return Ok(());
            }
            Err(failure) if failure == Failure::new(ErrorCode::SIGN_REQUIRED) => {
                tracked.remove(&sequence);
                return Ok(());
            }
            Err(_) => (looked.waiting, LOOK_EVERY, None),
        };
        if let Some(kept) = tracked.get_mut(&sequence) {
            kept.waiting = waiting;
            kept.next = now.checked_add(after).unwrap_or(now);
            if let Some((kind, mut times)) = times {
                // A use kept in memory by the read-only mode is later than the one written.
                times.last_used = times.last_used.max(kept.times.1.last_used);
                kept.times = (kind, times);
            }
        }
        Ok(())
    }

    /// How many sessions are kept.
    #[cfg(test)]
    pub(crate) fn count(&self) -> usize {
        self.tracked.lock().map_or(0, |tracked| tracked.len())
    }
}
