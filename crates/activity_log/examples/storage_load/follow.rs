//! The follower of a server (STO-5.3): a round every 2 seconds on its own grid, each followed by
//! one read of the next step of the layout sequence (STO-11.2), into a test index; and, while a
//! row asks, the check of fail closed every 100 ms (STO-5.10).

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Period, every};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Uuid;
use ceyx_index::follow::{FeedSink, Follower};
use ceyx_storage::feed::{FeedRecord, Outcome};
use ceyx_storage::layout::LAYOUT_SEQUENCE;
use ceyx_storage::sequence::{SequenceName, StepNumber, StepPlace, StepRead, read_step};
use tokio::sync::watch;

use crate::delayed_store::{DelayedStore, Requests};
use crate::servers::Ports;

/// The time between two rounds (STO-5.3).
const ROUND_PERIOD: Duration = Duration::from_secs(2);

/// The time between two checks of fail closed.
const CHECK_PERIOD: Duration = Duration::from_millis(100);

/// The age of the last complete round past which the index must not answer (STO-5.10).
const BEHIND_AFTER: Duration = Duration::from_secs(10);

/// The prefix of the sequences of the items of the measurement.
pub(crate) const ITEM_PREFIX: &str = "items/";

/// Locks `mutex`, taking its value even when a task panicked while holding it.
fn lock<Value>(mutex: &Mutex<Value>) -> std::sync::MutexGuard<'_, Value> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the test index holds of the items.
#[derive(Default)]
struct Held {
    /// Per item sequence, the highest step number settled.
    highest: BTreeMap<String, u64>,
    /// Per item sequence, for each step from 1, the end of the first round after which the
    /// index held it.
    held_at: BTreeMap<String, Vec<MonotonicInstant>>,
}

/// The test index (STO-5.2): per item sequence, the highest step number settled, by `settled`
/// or by a `done` with outcome done. Records of drafts and signs of life change nothing.
#[derive(Default)]
pub(crate) struct TestIndex {
    /// What it holds.
    held: Mutex<Held>,
    /// The feed steps the follower handed to it.
    steps_found: AtomicU64,
}

impl TestIndex {
    /// Notes that step `number` of `sequence` is settled, when `sequence` is an item.
    fn raise(&self, sequence: &SequenceName, number: StepNumber) {
        if sequence.as_str().starts_with(ITEM_PREFIX) {
            let mut held = lock(&self.held);
            let highest = held
                .highest
                .entry(sequence.as_str().to_owned())
                .or_default();
            *highest = (*highest).max(number.get());
        }
    }

    /// Notes that a round ended at `ended`: every step held for the first time is held from
    /// then.
    fn round_ended(&self, ended: MonotonicInstant) {
        let mut held = lock(&self.held);
        let Held { highest, held_at } = &mut *held;
        for (sequence, highest) in highest.iter() {
            let times = held_at.entry(sequence.clone()).or_default();
            let count = usize::try_from(*highest).unwrap_or(usize::MAX);
            times.resize(count.max(times.len()), ended);
        }
    }

    /// The end of the first round after which the index held step `place`, or `None`.
    pub(crate) fn held_at(&self, place: &StepPlace) -> Option<MonotonicInstant> {
        let index = usize::try_from(place.number.get()).ok()?.checked_sub(1)?;
        lock(&self.held)
            .held_at
            .get(place.sequence.as_str())?
            .get(index)
            .copied()
    }
}

impl FeedSink for TestIndex {
    fn record(&self, _feed: &Uuid, _place: &StepPlace, records: &[FeedRecord]) {
        self.steps_found.fetch_add(1, Ordering::SeqCst);
        for record in records {
            if let FeedRecord::Done {
                sequence,
                number,
                outcome: Outcome::Done,
            } = record
            {
                self.raise(sequence, *number);
            }
        }
    }

    fn settled(&self, place: &StepPlace) {
        self.raise(&place.sequence, place.number);
    }
}

/// The start of a round, and the requests of its server until then.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RoundStart {
    /// When the round started.
    pub(crate) at: MonotonicInstant,
    /// The requests of the server before it.
    pub(crate) requests: Requests,
    /// The feed steps the rounds of the server found before it.
    pub(crate) steps_found: u64,
}

/// What the follower of a server shares with the rows.
#[derive(Default)]
pub(crate) struct FollowState {
    /// The test index.
    pub(crate) index: TestIndex,
    /// The start of every round, in order.
    rounds: Mutex<Vec<RoundStart>>,
    /// The start of the last complete round, as the program notes it.
    last_complete: Mutex<Option<MonotonicInstant>>,
    /// Whether fail closed is checked.
    checking: AtomicBool,
    /// The answers `Ok` of `Follower::behind` against STO-5.10.
    violations: AtomicU64,
}

impl FollowState {
    /// Starts or stops the check of fail closed.
    pub(crate) fn set_checking(&self, checking: bool) {
        self.checking.store(checking, Ordering::SeqCst);
    }

    /// The violations of STO-5.10 found so far.
    pub(crate) fn violations(&self) -> u64 {
        self.violations.load(Ordering::SeqCst)
    }

    /// The start of every round so far.
    pub(crate) fn rounds(&self) -> Vec<RoundStart> {
        lock(&self.rounds).clone()
    }

    /// Checks fail closed: a violation when `follower` answers `Ok` while the last complete
    /// round started more than 10 seconds before.
    fn check(&self, follower: &Follower<'_>, clock: &dyn Clock) {
        if !self.checking.load(Ordering::SeqCst) {
            return;
        }
        let behind = lock(&self.last_complete).is_none_or(|started| {
            clock
                .monotonic()
                .duration_since(started)
                .is_some_and(|age| age > BEHIND_AFTER)
        });
        if behind && follower.behind().is_ok() {
            self.violations.fetch_add(1, Ordering::SeqCst);
        }
    }
}

/// The round and the layout read of one server.
struct Rounds<'a> {
    /// The follower.
    follower: Follower<'a>,
    /// The store of the server.
    store: &'a DelayedStore,
    /// The clock.
    clock: &'a dyn Clock,
    /// The layout sequence.
    layout: SequenceName,
    /// The next step of the layout sequence to read.
    next_layout: StepNumber,
}

impl Rounds<'_> {
    /// One round, then the read of the next step of the layout sequence: notes its start, and,
    /// when both answered, its start as that of the last complete round (STO-5.3).
    async fn one(&mut self, state: &FollowState) {
        let started = self.clock.monotonic();
        lock(&state.rounds).push(RoundStart {
            at: started,
            requests: self.store.requests(),
            steps_found: state.index.steps_found.load(Ordering::SeqCst),
        });
        let round = self.follower.round(&state.index).await;
        let layout = read_step(self.store, &self.layout, self.next_layout).await;
        if let Ok(StepRead::Found(_)) = layout
            && let Some(next) = self.next_layout.next()
        {
            self.next_layout = next;
        }
        state.index.round_ended(self.clock.monotonic());
        if complete(&round) && layout.is_ok() {
            *lock(&state.last_complete) = Some(started);
        }
    }
}

/// Whether a round that answered `round` completed: every step answered, even a damaged one.
fn complete(round: &Result<(), Failure>) -> bool {
    match round {
        Ok(()) => true,
        Err(failure) => failure.code_text() == ErrorCode::STO_CORRUPT.as_str(),
    }
}

/// Runs the follower of the server of `store` and feed identity `own` into `state`: a round at
/// once and then on a grid of 2 seconds, the check of fail closed on a grid of 100 ms, until
/// `stop` changes.
pub(crate) async fn run_follower(
    store: Arc<DelayedStore>,
    ports: Ports,
    own: Uuid,
    state: Arc<FollowState>,
    mut stop: watch::Receiver<bool>,
) -> Result<(), Failure> {
    let clock = &*ports.clock;
    let mut rounds = Rounds {
        follower: Follower::new(&*store, clock, &*ports.randomness, own),
        store: &store,
        clock,
        layout: SequenceName::new(LAYOUT_SEQUENCE)?,
        next_layout: StepNumber::FIRST,
    };
    let round_period = Period::new(ROUND_PERIOD).ok_or_else(Failure::internal)?;
    let check_period = Period::new(CHECK_PERIOD).ok_or_else(Failure::internal)?;
    let mut round_grid = every(clock, round_period);
    let mut check_grid = every(clock, check_period);
    rounds.one(&state).await;
    loop {
        tokio::select! {
            biased;
            _ = stop.changed() => return Ok(()),
            () = round_grid.tick() => rounds.one(&state).await,
            () = check_grid.tick() => state.check(&rounds.follower, clock),
        }
    }
}
