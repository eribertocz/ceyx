//! Sessions from memory (STO-7.7, SGN-4.10).

use std::collections::BTreeMap;
use std::time::Duration;

use ceyx_clock_and_randomness::{MonotonicInstant, WallTime};
use ceyx_contracts::error::Failure;

use super::names::SessionIdentifier;
use super::sealed::{SealedRead, SealedSteps};
use crate::feed::{FeedRecord, Notice};
use crate::sequence::{SequenceName, Step};

/// The longest a held session is served from memory before it is read again (STO-7.7).
pub const HELD_SESSION_PERIOD: Duration = Duration::from_mins(5);

/// A session a server holds: the last step of its sequence it knows.
struct Held {
    /// The last step known.
    step: Step,
    /// When it was last read or written, on the server's monotonic clock (STO-1.8).
    since: MonotonicInstant,
    /// Whether a feed record named it, or the server must read it again before it renews.
    stale: bool,
    /// The last use a server in read-only mode could not write (ADM-6.6), if any.
    unwritten_use: Option<WallTime>,
}

/// The sessions one server holds in memory (STO-7.7): copies it can build again from storage
/// (STO-1.3), by the name of their sequence.
#[derive(Default)]
pub struct HeldSessions {
    /// The sessions held.
    held: BTreeMap<SequenceName, Held>,
    /// Whether every session is read again at every request: a feed cannot be followed, so a
    /// session that ended may not be told of (STO-5.17).
    read_every_time: bool,
}

impl HeldSessions {
    /// No session held.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads every session again at every request while `every_time` (STO-5.17): a feed cannot be
    /// followed. Otherwise a session held is served from memory (STO-7.7).
    pub fn read_every_time(&mut self, every_time: bool) {
        self.read_every_time = every_time;
    }

    /// The last step of the sequence of `session` (STO-7.7). A session held, read less than 5
    /// minutes ago and named by no feed record since, is answered from memory, with no storage
    /// request, unless every one is read again ([`HeldSessions::read_every_time`]). Otherwise it
    /// is read: forward from the step held, or as the end of its sequence
    /// when none is held, at most 3 reads when the list of the store is current (STO-3.5). A
    /// session absent, or whose step does not open, is no longer held.
    ///
    /// # Errors
    ///
    /// Those of [`SealedSteps::end`]; [`Failure::internal`] when the session's name is not a
    /// sequence name, which its form excludes. The session held stays as it was.
    pub async fn session(
        &mut self,
        steps: &SealedSteps<'_>,
        session: &SessionIdentifier,
    ) -> Result<SealedRead, Failure> {
        self.session_named(steps, &session.sequence()?).await
    }

    /// The last step of `sequence`, that of a session known by its name alone, as
    /// [`HeldSessions::session`] gives it.
    ///
    /// # Errors
    ///
    /// Those of [`SealedSteps::end`]. The session held stays as it was.
    pub async fn session_named(
        &mut self,
        steps: &SealedSteps<'_>,
        sequence: &SequenceName,
    ) -> Result<SealedRead, Failure> {
        let now = steps.clock.monotonic();
        let known = match self.held.get(sequence) {
            Some(held) if !self.read_every_time && !held.stale && is_recent(held.since, now) => {
                return Ok(SealedRead::Found(held.step.clone()));
            }
            Some(held) => Some(held.step.clone()),
            None => None,
        };
        let read = steps.end(sequence, known).await?;
        match &read {
            SealedRead::Found(step) => self.hold(step.clone(), now),
            SealedRead::Absent | SealedRead::NotOpened => {
                self.held.remove(sequence);
            }
        }
        Ok(read)
    }

    /// Holds `step`, a step of a session this server read or wrote, as the last step of its
    /// sequence, from `now` (STO-7.7). A use kept in memory stays kept.
    pub fn hold(&mut self, step: Step, now: MonotonicInstant) {
        let before = self.held.get(step.sequence());
        let held = Held {
            since: now,
            stale: false,
            unwritten_use: before.and_then(|held| held.unwritten_use),
            step,
        };
        self.held.insert(held.step.sequence().clone(), held);
    }

    /// Keeps in memory that `session`, a session held, was used at `at`: a server in read-only
    /// mode counts idle time so (ADM-6.6). The first act after the mode writes its own, later
    /// use.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the session's name is not a sequence name, which its form
    /// excludes.
    pub fn keep_use(&mut self, session: &SessionIdentifier, at: WallTime) -> Result<(), Failure> {
        if let Some(held) = self.held.get_mut(&session.sequence()?) {
            held.unwritten_use = Some(at);
        }
        Ok(())
    }

    /// The last use of `session` this server kept in memory ([`HeldSessions::keep_use`]), if
    /// any; the use its step records may be later.
    ///
    /// # Errors
    ///
    /// Those of [`HeldSessions::keep_use`].
    pub fn kept_use(&self, session: &SessionIdentifier) -> Result<Option<WallTime>, Failure> {
        Ok(self.kept_use_named(&session.sequence()?))
    }

    /// Takes in a record of a feed (STO-7.7): a notice `session_step` makes the session it
    /// names read again at its next request.
    pub fn note(&mut self, record: &FeedRecord) {
        if let FeedRecord::Notice(Notice::SessionStep { sequence, .. }) = record
            && let Some(held) = self.held.get_mut(sequence)
        {
            held.stale = true;
        }
    }

    /// Makes `session` read again at its next request: a server about to renew its tokens
    /// reads the session again first (STO-7.7).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the session's name is not a sequence name, which its form
    /// excludes.
    pub fn read_again(&mut self, session: &SessionIdentifier) -> Result<(), Failure> {
        self.read_again_named(&session.sequence()?);
        Ok(())
    }

    /// Makes the session of `sequence` read again at its next request: a server that does not know
    /// an `open` of it reads the session before it answers `not_found` (STO-7.9).
    pub fn read_again_named(&mut self, sequence: &SequenceName) {
        if let Some(held) = self.held.get_mut(sequence) {
            held.stale = true;
        }
    }

    /// The last use of the session of `sequence` this server kept in memory, as
    /// [`HeldSessions::kept_use`] gives it.
    #[must_use]
    pub fn kept_use_named(&self, sequence: &SequenceName) -> Option<WallTime> {
        self.held.get(sequence).and_then(|held| held.unwritten_use)
    }

    /// Stops holding `session`, an ended one.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the session's name is not a sequence name, which its form
    /// excludes.
    pub fn forget(&mut self, session: &SessionIdentifier) -> Result<(), Failure> {
        self.held.remove(&session.sequence()?);
        Ok(())
    }
}

/// Whether `since` is less than 5 minutes before `now` (STO-7.7).
fn is_recent(since: MonotonicInstant, now: MonotonicInstant) -> bool {
    now.duration_since(since)
        .is_some_and(|held| held < HELD_SESSION_PERIOD)
}
