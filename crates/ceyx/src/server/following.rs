//! Where the rounds of the feeds are, for whoever asks the index while they run (STO-5.8,
//! STO-5.10): the start of the last complete round, the servers alive, the announcements not
//! settled, and what a snapshot needs of them: the positions, the last step of each session and
//! the records read since the last snapshot (STO-5.5, CON-54.2, CON-54.3).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::Uuid;
use ceyx_index::follow::{AliveServer, FeedSink, Follower, StoppedFeed};
use ceyx_index::session::{SessionIndex, is_session_sequence};
use ceyx_index::snapshot::Positions;
use ceyx_storage::feed::{FeedRecord, Notice};
use ceyx_storage::sequence::{SequenceName, StepNumber, StepPlace};
use ceyx_storage::work::Work;

/// How long after the start of the last complete round the index still answers (STO-5.10).
pub(crate) const BEHIND_AFTER: Duration = Duration::from_secs(10);

/// The wait of `CYX_STO_INDEX_BEHIND`, in seconds (STO-4.16).
const BEHIND_WAIT: u32 = 2;

/// What the last rounds reached.
#[derive(Default)]
struct Reached {
    /// The start of the last complete round, `None` before the first.
    complete: Option<MonotonicInstant>,
    /// The servers alive after the last round.
    alive: Vec<AliveServer>,
    /// The positions after the last round whose steps the index holds, `None` before the first.
    positions: Option<Positions>,
    /// The sequences with an announcement not settled.
    unsettled: BTreeSet<SequenceName>,
    /// The last step known of each session the feeds named.
    sessions: BTreeMap<SequenceName, StepNumber>,
    /// The records read since the last snapshot.
    records: u64,
    /// The feeds the last round could not follow past a step (STO-5.17).
    stopped: Vec<StoppedFeed>,
}

/// Where the rounds of the feeds are.
#[derive(Default)]
pub(crate) struct Following(Mutex<Reached>);

impl Following {
    /// Notes what `follower` reached after a round.
    pub(crate) fn reached(&self, follower: &Follower<'_>) {
        let positions = follower.positions();
        let stopped = follower.stopped_feeds().unwrap_or_default();
        let mut held = self.lock();
        held.stopped = stopped;
        held.alive = follower.alive();
        held.unsettled = positions
            .unsettled
            .iter()
            .map(|place| place.sequence.clone())
            .collect();
        drop(held);
    }

    /// Notes a complete round started at `started`, after which the index holds what the feeds
    /// give up to `positions`.
    pub(crate) fn completed(&self, started: MonotonicInstant, positions: Positions) {
        let mut held = self.lock();
        held.complete = Some(started);
        held.positions = Some(positions);
    }

    /// Notes a complete round started at `started`, its positions left as they were.
    #[cfg(test)]
    pub(crate) fn completed_at(&self, started: MonotonicInstant) {
        self.lock().complete = Some(started);
    }

    /// The start of the last complete round, `None` before the first.
    pub(crate) fn last_complete(&self) -> Option<MonotonicInstant> {
        self.lock().complete
    }

    /// Whether the index may answer at `now` (STO-5.10).
    ///
    /// # Errors
    ///
    /// `CYX_STO_INDEX_BEHIND`, with a wait of 2 seconds, before the first complete round and
    /// when the last one started more than 10 seconds ago.
    pub(crate) fn behind(&self, now: MonotonicInstant) -> Result<(), Failure> {
        let current = self
            .last_complete()
            .is_some_and(|started| now.duration_since(started).unwrap_or_default() <= BEHIND_AFTER);
        if current {
            return Ok(());
        }
        Err(behind())
    }

    /// Whether an announcement of `sequence` was not settled after the last round (STO-5.8).
    pub(crate) fn is_unsettled(&self, sequence: &SequenceName) -> bool {
        self.lock().unsettled.contains(sequence)
    }

    /// The servers alive after the last round, this one included once its sign of life was read
    /// (STO-7.5).
    pub(crate) fn alive(&self) -> Vec<AliveServer> {
        self.lock().alive.clone()
    }

    /// The feeds the last round could not follow past a step, from the first round that finds it.
    pub(crate) fn stopped(&self) -> Vec<StoppedFeed> {
        self.lock().stopped.clone()
    }

    /// The steps at which a feed has stood for more than the time of STO-5.10 at `now`: while there
    /// is one, the index is not trusted for what must fail closed (STO-5.17).
    pub(crate) fn not_followed(&self, now: MonotonicInstant) -> Vec<StepPlace> {
        self.lock()
            .stopped
            .iter()
            .filter(|feed| now.duration_since(feed.since).unwrap_or_default() > BEHIND_AFTER)
            .map(|feed| feed.place.clone())
            .collect()
    }

    /// The records read since the last snapshot (STO-5.5).
    pub(crate) fn records_after(&self) -> u64 {
        self.lock().records
    }

    /// The positions reached and the live sessions of `index`, each with its last step known,
    /// for a snapshot (CON-54.2, CON-54.3); `None` before the first complete round. The
    /// sessions that ended are forgotten.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of `index` is broken.
    pub(crate) fn for_snapshot(
        &self,
        index: &SessionIndex,
    ) -> Result<Option<(Positions, Vec<StepPlace>)>, Failure> {
        let mut held = self.lock();
        let Some(positions) = held.positions.clone() else {
            return Ok(None);
        };
        let mut live = BTreeMap::new();
        for (sequence, number) in std::mem::take(&mut held.sessions) {
            if index.entry(&sequence)?.is_some() {
                live.insert(sequence, number);
            }
        }
        held.sessions = live;
        let sessions = held
            .sessions
            .iter()
            .map(|(sequence, number)| StepPlace {
                sequence: sequence.clone(),
                number: *number,
            })
            .collect();
        Ok(Some((positions, sessions)))
    }

    /// What was reached, locked.
    fn lock(&self) -> MutexGuard<'_, Reached> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// `CYX_STO_INDEX_BEHIND`, with a wait of 2 seconds (STO-5.10, STO-4.16).
pub(super) fn behind() -> Failure {
    RetryAfterSeconds::new(BEHIND_WAIT).map_or_else(Failure::internal, |wait| {
        Failure::retry_after(RetryAfterErrorCode::STO_INDEX_BEHIND, wait)
    })
}

impl FeedSink for Following {
    fn record(&self, _: &Uuid, _: &StepPlace, records: &[FeedRecord]) {
        let snapshots = Work::Snapshots.sequence().ok();
        let mut held = self.lock();
        for record in records {
            held.records = held.records.saturating_add(1);
            match record {
                FeedRecord::Done {
                    sequence, number, ..
                }
                | FeedRecord::Notice(Notice::SessionStep { sequence, number })
                    if is_session_sequence(sequence) =>
                {
                    let last = held.sessions.entry(sequence.clone()).or_insert(*number);
                    *last = (*last).max(*number);
                }
                FeedRecord::Notice(Notice::WorkStep { sequence, .. })
                    if Some(sequence) == snapshots.as_ref() =>
                {
                    held.records = 0;
                }
                _ => {}
            }
        }
    }

    fn settled(&self, _: &StepPlace) {}
}
