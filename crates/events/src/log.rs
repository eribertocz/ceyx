//! The steps of a session's sequence, read through the seal (STO-7.6): what the streams of a
//! session follow (CON-14.12).

use std::future::Future;
use std::pin::Pin;

use ceyx_contracts::error::Failure;
use ceyx_index::session::{SessionPerson, SessionState};
use ceyx_roles::{Groups, Role};
use ceyx_sign_in::session::SessionRecord;
use ceyx_storage::sequence::{SequenceName, StepNumber};
use ceyx_storage::session::{SealedRead, SealedSteps};

use crate::lifetimes::SessionTimes;
use crate::news::HeldOpening;

/// The future of a read of a session's sequence.
pub type LogFuture<'a> = Pin<Box<dyn Future<Output = Result<SealedRead, Failure>> + Send + 'a>>;

/// How the streams read the sequence of a session. [`SealedSteps`] is the real one; it never
/// writes, so a stream never moves "last used" (CON-33.5).
pub trait SessionLog: Send + Sync {
    /// The last step of `sequence` (STO-3.5).
    ///
    /// # Errors
    ///
    /// The failure of storage.
    fn end<'a>(&'a self, sequence: &'a SequenceName) -> LogFuture<'a>;

    /// Step `number` of `sequence`.
    ///
    /// # Errors
    ///
    /// The failure of storage.
    fn step<'a>(&'a self, sequence: &'a SequenceName, number: StepNumber) -> LogFuture<'a>;
}

impl SessionLog for SealedSteps<'_> {
    fn end<'a>(&'a self, sequence: &'a SequenceName) -> LogFuture<'a> {
        Box::pin(SealedSteps::end(self, sequence, None))
    }

    fn step<'a>(&'a self, sequence: &'a SequenceName, number: StepNumber) -> LogFuture<'a> {
        Box::pin(self.read(sequence, number))
    }
}

/// What the streams of a live session hold of it: the step reached, the role and groups the
/// server held, and its times.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldSession {
    /// The step of its sequence reached.
    pub number: StepNumber,
    /// The person of the session: the owner of a personal folder sees its events (CON-14.13).
    pub person: SessionPerson,
    /// The role.
    pub role: Role,
    /// The groups the role was worked out from.
    pub groups: Groups,
    /// When it started and was last used.
    pub times: SessionTimes,
    /// Its openings (CON-9.11), those of which something newer is told (CON-14.7).
    pub openings: Vec<HeldOpening>,
}

impl HeldSession {
    /// Whether `other` holds another role or other groups than this one (CON-14.12).
    #[must_use]
    pub fn grants_differ(&self, other: &Self) -> bool {
        self.role != other.role || self.groups != other.groups
    }
}

/// What a step of a session's sequence says of the session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionAt {
    /// No step has the number.
    Absent,
    /// The session is live, as the step holds it.
    Live(HeldSession),
    /// The session ended at this step: its step ends it, holds no session, never was, or does
    /// not open (SGN-4.2, SGN-4.3).
    Ended,
}

impl SessionAt {
    /// What `read`, a read of a step of a session's sequence, says of the session.
    #[must_use]
    pub fn of(read: SealedRead) -> Self {
        let step = match read {
            SealedRead::Found(step) => step,
            SealedRead::Absent => return Self::Absent,
            SealedRead::NotOpened => return Self::Ended,
        };
        let SessionState::Live(entry) = SessionState::of(&step) else {
            return Self::Ended;
        };
        let Some(record) = step.document().body.as_ref().and_then(SessionRecord::read) else {
            return Self::Ended;
        };
        Self::Live(HeldSession {
            number: step.number(),
            person: entry.person.clone(),
            role: record.role,
            groups: record.groups,
            times: SessionTimes {
                started: entry.started,
                last_used: record.last_used,
            },
            openings: record.openings.iter().map(HeldOpening::of).collect(),
        })
    }
}
