//! The sessions every server knows, built from the feeds (SGN-4.10, STO-5.2).

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Uuid;
use ceyx_storage::feed::{FeedRecord, Notice, Outcome};
use ceyx_storage::sequence::{SequenceName, StepNumber, StepPlace};
use ceyx_storage::session::{HeldSessions, SealedRead, SealedSteps};

use super::entry::{SessionEntry, SessionPerson, SessionState, is_session_sequence};
use crate::follow::FeedSink;

/// What the index holds, behind its lock.
#[derive(Default)]
struct Held {
    /// The live sessions, by the name of their sequence (SGN-4.2).
    entries: BTreeMap<SequenceName, SessionEntry>,
    /// The session steps to read, in the order the feeds named them.
    to_read: Vec<StepPlace>,
    /// The session steps named by a feed since the held sessions were last told.
    named: Vec<FeedRecord>,
}

/// The sessions every server knows (SGN-4.10): per live session, under the name of its sequence
/// (SGN-4.2), its person, its `sid`, its kind and when it started.
///
/// As a [`FeedSink`] it takes the records of the feeds: the `done` of the first step of a
/// session, the creation (STO-5.1), and the notice `session_step` of a later step, which may end
/// it (STO-7.1). Each names a step that [`SessionIndex::read_named`] then reads through the seal
/// (STO-7.6): a live session is held, an ended one dropped. The server that creates or ends a
/// session tells the index at once ([`SessionIndex::created`], [`SessionIndex::ended`],
/// STO-5.3).
#[derive(Default)]
pub struct SessionIndex {
    /// What the index holds.
    held: Mutex<Held>,
}

impl SessionIndex {
    /// An index with no session.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Holds `entry` for the session of `sequence`, which this server just created (STO-5.3).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of the index is broken.
    pub fn created(&self, sequence: SequenceName, entry: SessionEntry) -> Result<(), Failure> {
        self.lock()?.entries.insert(sequence, entry);
        Ok(())
    }

    /// Drops the session of `sequence`, which this server just ended (STO-5.3).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of the index is broken.
    pub fn ended(&self, sequence: &SequenceName) -> Result<(), Failure> {
        self.lock()?.entries.remove(sequence);
        Ok(())
    }

    /// The entry of the live session of `sequence`, or `None` when the index holds none.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of the index is broken.
    pub fn entry(&self, sequence: &SequenceName) -> Result<Option<SessionEntry>, Failure> {
        Ok(self.lock()?.entries.get(sequence).cloned())
    }

    /// The live sessions of `person`, by the name of their sequence, in the order of the names
    /// (SGN-4.6).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of the index is broken.
    pub fn of_person(&self, person: &SessionPerson) -> Result<Vec<SequenceName>, Failure> {
        self.matching(|entry| entry.person == *person)
    }

    /// The live sessions of the provider's session `sid`, by the name of their sequence, in the
    /// order of the names (SGN-7.2).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of the index is broken.
    pub fn of_sid(&self, sid: &str) -> Result<Vec<SequenceName>, Failure> {
        self.matching(|entry| entry.sid.as_deref() == Some(sid))
    }

    /// How many live sessions the index holds, for `ceyx_sessions_open` (ADM-6.11).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of the index is broken.
    pub fn open_sessions(&self) -> Result<u64, Failure> {
        u64::try_from(self.lock()?.entries.len()).map_err(|_| Failure::internal())
    }

    /// Reads, through the seal, every session step the feeds named since the last call, in the
    /// order they were named, and the steps after it (STO-7.6): the last step decides, so the
    /// feeds may be read in any order (STO-5.8). A live session is held with its entry; a
    /// session ended, never created, or whose step does not open, is dropped (SGN-4.3). An
    /// absent step is dropped from the steps to read.
    ///
    /// # Errors
    ///
    /// The failure of storage: the step that failed and those after it are read at the next
    /// call. [`Failure::internal`] when the lock of the index is broken.
    pub async fn read_named(&self, steps: &SealedSteps<'_>) -> Result<(), Failure> {
        let to_read = std::mem::take(&mut self.lock()?.to_read);
        let mut places = to_read.into_iter();
        while let Some(place) = places.next() {
            let read = match last_from(steps, &place).await {
                Ok(read) => read,
                Err(failure) => {
                    let mut held = self.lock()?;
                    let later = std::mem::take(&mut held.to_read);
                    held.to_read = std::iter::once(place).chain(places).chain(later).collect();
                    return Err(failure);
                }
            };
            let mut held = self.lock()?;
            match read {
                SealedRead::Found(step) => match SessionState::of(&step) {
                    SessionState::Live(entry) => {
                        held.entries.insert(place.sequence, entry);
                    }
                    SessionState::Never | SessionState::Ended => {
                        held.entries.remove(&place.sequence);
                    }
                },
                SealedRead::NotOpened => {
                    held.entries.remove(&place.sequence);
                }
                SealedRead::Absent => {}
            }
        }
        Ok(())
    }

    /// Tells `sessions`, the sessions this server holds, of every session step a feed named
    /// since the last call, so that each is read again at its next request (STO-7.7).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of the index is broken.
    pub fn tell(&self, sessions: &mut HeldSessions) -> Result<(), Failure> {
        for record in std::mem::take(&mut self.lock()?.named) {
            sessions.note(&record);
        }
        Ok(())
    }

    /// The names of the live sessions whose entry passes `test`, in their order.
    fn matching(&self, test: impl Fn(&SessionEntry) -> bool) -> Result<Vec<SequenceName>, Failure> {
        Ok(self
            .lock()?
            .entries
            .iter()
            .filter(|(_, entry)| test(entry))
            .map(|(sequence, _)| sequence.clone())
            .collect())
    }

    /// What the index holds, locked.
    fn lock(&self) -> Result<MutexGuard<'_, Held>, Failure> {
        self.held.lock().map_err(|_| Failure::internal())
    }
}

impl FeedSink for SessionIndex {
    fn record(&self, _: &Uuid, _: &StepPlace, records: &[FeedRecord]) {
        let Ok(mut held) = self.held.lock() else {
            return;
        };
        for record in records {
            match record {
                FeedRecord::Done {
                    sequence,
                    number,
                    outcome: Outcome::Done,
                } if *number == StepNumber::FIRST && is_session_sequence(sequence) => {
                    note(&mut held.to_read, sequence, *number);
                }
                FeedRecord::Notice(Notice::SessionStep { sequence, number }) => {
                    note(&mut held.to_read, sequence, *number);
                    held.named.push(record.clone());
                }
                _ => {}
            }
        }
    }

    fn settled(&self, place: &StepPlace) {
        if place.number == StepNumber::FIRST
            && is_session_sequence(&place.sequence)
            && let Ok(mut held) = self.held.lock()
        {
            note(&mut held.to_read, &place.sequence, place.number);
        }
    }
}

/// The last step of the sequence of `place`, read from step `place` on, through the seal.
///
/// # Errors
///
/// The failure of storage.
async fn last_from(steps: &SealedSteps<'_>, place: &StepPlace) -> Result<SealedRead, Failure> {
    match steps.read(&place.sequence, place.number).await? {
        SealedRead::Found(step) => steps.end(&place.sequence, Some(step)).await,
        other => Ok(other),
    }
}

/// Adds step `number` of `sequence` to `to_read`, unless it is there already.
fn note(to_read: &mut Vec<StepPlace>, sequence: &SequenceName, number: StepNumber) {
    let place = StepPlace {
        sequence: sequence.clone(),
        number,
    };
    if !to_read.contains(&place) {
        to_read.push(place);
    }
}
