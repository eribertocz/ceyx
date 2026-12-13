//! Writing and reading the steps of sealed sequences (STO-7.6): the steps of STO-3, sealed.

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Uuid;

use super::key::SessionKeys;
use super::sealed_store::SealedStore;
use crate::sequence::{
    NewStep, SequenceName, Step, StepNumber, StepRead, StepWriter, WriteOutcome, end_after, end_of,
    read_step,
};
use crate::store::ObjectStore;

/// What reading a step of a sealed sequence found (STO-7.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SealedRead {
    /// The step opened and is a `ceyx.step` that passes every check of CON-37.3.
    Found(Step),
    /// No step has the name.
    Absent,
    /// The step does not open (STO-7.6): its length, its key identifier or its tag. A session
    /// step that does not open ends the session; an attempt step, the attempt; a renewal claim
    /// step, its session. The cause is never said.
    NotOpened,
}

/// The steps of the sealed sequences of one server: its store, its keys of `keys.sessions`, its
/// ports and its feed identity.
pub struct SealedSteps<'a> {
    /// The store.
    pub store: &'a dyn ObjectStore,
    /// The keys of `keys.sessions` (SGN-4.12).
    pub keys: &'a SessionKeys,
    /// The clock port.
    pub clock: &'a dyn Clock,
    /// The randomness port, for write identifiers and nonces.
    pub randomness: &'a dyn Randomness,
    /// The feed identity of the server (STO-5.1).
    pub server: Uuid,
}

impl SealedSteps<'_> {
    /// Writes `step` in the sealed `sequence` after `after`, as [`StepWriter::write`] does
    /// (STO-3.8, STO-3.9), its `ceyx.step` sealed under the first key (STO-7.6, SGN-4.12). The
    /// bytes sent again after an unclear create are the same bytes. A step another writer took
    /// that does not open answers [`SealedRead::NotOpened`] in the place of the step.
    ///
    /// # Errors
    ///
    /// Those of [`StepWriter::write`].
    pub async fn write(
        &self,
        sequence: &SequenceName,
        after: Option<&Step>,
        step: NewStep,
    ) -> Result<Result<WriteOutcome, SealedRead>, Failure> {
        let view = SealedStore::new(self.store, self.keys, self.randomness);
        let writer = StepWriter {
            store: &view,
            clock: self.clock,
            randomness: self.randomness,
            server: self.server.clone(),
        };
        let written = writer.write(sequence, after, step).await;
        unopened_or(&view, written)
    }

    /// Reads step `number` of the sealed `sequence` (STO-7.6): one read of the store.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the step opens and is damaged (CON-37.3); otherwise the failure
    /// of the store.
    pub async fn read(
        &self,
        sequence: &SequenceName,
        number: StepNumber,
    ) -> Result<SealedRead, Failure> {
        let view = SealedStore::new(self.store, self.keys, self.randomness);
        let read = read_step(&view, sequence, number).await;
        match unopened_or(&view, read)? {
            Ok(StepRead::Found(step)) => Ok(SealedRead::Found(step)),
            Ok(StepRead::Absent) => Ok(SealedRead::Absent),
            Err(unopened) => Ok(unopened),
        }
    }

    /// The last step of the sealed `sequence` (STO-3.5): found as [`end_of`] finds it, or after
    /// `known`, as [`end_after`] does, when a step of it is known. [`SealedRead::Absent`] when
    /// it has no step.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when a step read opens and is damaged (CON-37.3); otherwise the
    /// failure of the store.
    pub async fn end(
        &self,
        sequence: &SequenceName,
        known: Option<Step>,
    ) -> Result<SealedRead, Failure> {
        let view = SealedStore::new(self.store, self.keys, self.randomness);
        let end = match known {
            Some(step) => end_after(&view, step).await.map(Some),
            None => end_of(&view, sequence).await,
        };
        match unopened_or(&view, end)? {
            Ok(Some(step)) => Ok(SealedRead::Found(step)),
            Ok(None) => Ok(SealedRead::Absent),
            Err(unopened) => Ok(unopened),
        }
    }
}

/// The answer `answer` of an act over `view`: [`SealedRead::NotOpened`] in its place when the
/// act failed on a step that did not open (STO-7.6).
fn unopened_or<T>(
    view: &SealedStore<'_>,
    answer: Result<T, Failure>,
) -> Result<Result<T, SealedRead>, Failure> {
    match answer {
        Ok(value) => Ok(Ok(value)),
        Err(_) if view.met_unopened() => Ok(Err(SealedRead::NotOpened)),
        Err(failure) => Err(failure),
    }
}
