//! The consistent cut of a store (STO-11.9): the names of what an archive holds, then its objects
//! a few at a time (STO-11.17).

use std::collections::{BTreeMap, BTreeSet};

use super::ArchiveFailure;
use super::names::{Kept, MOST_CONTENT_BYTES, MOST_STEP_BYTES, kept_of};
use super::objects::OBJECTS_AT_ONCE;
use crate::sequence::{
    ContentName, SequenceName, StepNumber, StepRead, first_gap, named_contents, read_content,
    read_step,
};
use crate::store::{ObjectName, ObjectStore, ReadOutcome, corrupt};
use crate::tree::{ReadFuture, Several};

/// What is read at once of the steps: each may be in memory with one content that names others.
const SEQUENCES_AT_ONCE: usize = OBJECTS_AT_ONCE;

/// The names of the consistent cut of a store, sorted (STO-3.6), each content with its name.
pub(super) struct Cut(BTreeMap<ObjectName, Option<ContentName>>);

/// What reading a sequence gave: its steps and the contents they name, by object name.
type SequenceCut = (Vec<ObjectName>, BTreeMap<ObjectName, ContentName>);

/// The consistent cut of `store` (STO-11.9): the store is listed once and the last step listed
/// of every kept sequence is noted (STO-11.16); each sequence is read from its start (STO-11.13)
/// up to that step, and what its steps name is noted. Steps a writer adds after the list are not
/// part of it. Only names are kept. Nothing is written.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` with the object name when a step on the way is absent or damaged; the failure
/// of the store otherwise, with the object name when a read fails.
pub(super) async fn cut_of(store: &dyn ObjectStore) -> Result<Cut, ArchiveFailure> {
    let listed = store.list("").await.map_err(ArchiveFailure::unnamed)?;
    let mut sequences: BTreeMap<SequenceName, BTreeSet<StepNumber>> = BTreeMap::new();
    for name in listed {
        if let Some((_, Kept::Step(sequence, number))) = kept_of(name.as_str()) {
            sequences.entry(sequence).or_default().insert(number);
        }
    }
    let reads = sequences
        .iter()
        .map(|(sequence, numbers)| -> ReadFuture<'_, _> {
            Box::pin(async move { Ok(cut_of_sequence(store, sequence, numbers).await) })
        });
    let mut reads = Several::at_most(SEQUENCES_AT_ONCE, reads);
    let mut objects = BTreeMap::new();
    while let Some(read) = reads.next().await {
        let (steps, named) = read.map_err(ArchiveFailure::unnamed)??;
        objects.extend(steps.into_iter().map(|step| (step, None)));
        objects.extend(
            named
                .into_iter()
                .map(|(name, content)| (name, Some(content))),
        );
    }
    Ok(Cut(objects))
}

/// Reads the steps `numbers` of `sequence`, each checked as a step (CON-37.3).
async fn cut_of_sequence(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    numbers: &BTreeSet<StepNumber>,
) -> Result<SequenceCut, ArchiveFailure> {
    let mut steps = Vec::with_capacity(numbers.len());
    let mut named = BTreeMap::new();
    let mut last = None;
    for number in numbers {
        let object = sequence
            .step_object(*number)
            .map_err(ArchiveFailure::unnamed)?;
        let failed = |failure| ArchiveFailure::named(failure, object.as_str());
        let StepRead::Found(step) = read_step(store, sequence, *number).await.map_err(failed)?
        else {
            return Err(failed(corrupt()));
        };
        for content in named_contents(store, &step).await.map_err(failed)? {
            named.insert(content.object_name().map_err(failed)?, content);
        }
        steps.push(object);
        last = Some(step);
    }
    let numbers: Vec<StepNumber> = numbers.iter().copied().collect();
    match first_gap(sequence, &numbers, last.as_ref()) {
        None => Ok((steps, named)),
        Some(gap) => {
            let absent = sequence.step_object(gap).map_err(ArchiveFailure::unnamed)?;
            Err(ArchiveFailure::named(corrupt(), absent.as_str()))
        }
    }
}

impl Cut {
    /// Gives each object of the cut to `take`, with its bytes, in the order of the names. At most
    /// [`OBJECTS_AT_ONCE`] are read ahead.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` with the object name when a content does not match its name (STO-3.1), or
    /// an object is no longer there; the failure of the store, with the object name; that of
    /// `take`.
    pub(super) async fn copy(
        &self,
        store: &dyn ObjectStore,
        mut take: impl FnMut(&ObjectName, Vec<u8>) -> Result<(), ArchiveFailure>,
    ) -> Result<(), ArchiveFailure> {
        let reads = self.0.iter().map(|(object, content)| -> ReadFuture<'_, _> {
            Box::pin(async move { Ok((object, read_object(store, object, *content).await)) })
        });
        let mut reads = Several::at_most(OBJECTS_AT_ONCE, reads);
        while let Some(read) = reads.next().await {
            let (object, bytes) = read.map_err(ArchiveFailure::unnamed)?;
            take(object, bytes?)?;
        }
        Ok(())
    }
}

/// The bytes of `object`, verified against its name when it is the content `content`. A step was
/// checked by the cut, and is checked again in the archive.
async fn read_object(
    store: &dyn ObjectStore,
    object: &ObjectName,
    content: Option<ContentName>,
) -> Result<Vec<u8>, ArchiveFailure> {
    let failed = |failure| ArchiveFailure::named(failure, object.as_str());
    let read = match content {
        Some(name) => read_content(store, &name, MOST_CONTENT_BYTES).await,
        None => store.read(object, MOST_STEP_BYTES).await,
    };
    match read.map_err(failed)? {
        ReadOutcome::Found(bytes) => Ok(bytes),
        ReadOutcome::Absent => Err(failed(corrupt())),
    }
}
