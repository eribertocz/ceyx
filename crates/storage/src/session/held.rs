//! Sessions from memory (STO-7.7, SGN-4.10).

use std::collections::BTreeMap;
use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;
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
}

/// The sessions one server holds in memory (STO-7.7): copies it can build again from storage
/// (STO-1.3), by the name of their sequence.
#[derive(Default)]
pub struct HeldSessions {
    /// The sessions held.
    held: BTreeMap<SequenceName, Held>,
}

impl HeldSessions {
    /// No session held.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The last step of the sequence of `session` (STO-7.7). A session held, read less than 5
    /// minutes ago and named by no feed record since, is answered from memory, with no storage
    /// request. Otherwise it is read: forward from the step held, or as the end of its sequence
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
        let sequence = session.sequence()?;
        let now = steps.clock.monotonic();
        let known = match self.held.get(&sequence) {
            Some(held) if !held.stale && is_recent(held.since, now) => {
                return Ok(SealedRead::Found(held.step.clone()));
            }
            Some(held) => Some(held.step.clone()),
            None => None,
        };
        let read = steps.end(&sequence, known).await?;
        match &read {
            SealedRead::Found(step) => self.hold(step.clone(), now),
            SealedRead::Absent | SealedRead::NotOpened => {
                self.held.remove(&sequence);
            }
        }
        Ok(read)
    }

    /// Holds `step`, a step of a session this server read or wrote, as the last step of its
    /// sequence, from `now` (STO-7.7).
    pub fn hold(&mut self, step: Step, now: MonotonicInstant) {
        let held = Held {
            since: now,
            stale: false,
            step,
        };
        self.held.insert(held.step.sequence().clone(), held);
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
        if let Some(held) = self.held.get_mut(&session.sequence()?) {
            held.stale = true;
        }
        Ok(())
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
