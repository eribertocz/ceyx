//! The consistent cut of a store (STO-11.9).

use std::collections::BTreeMap;

use super::ArchiveFailure;
use super::names::{Kept, MOST_CONTENT_BYTES, MOST_STEP_BYTES, kept_of};
use super::objects::ArchiveObjects;
use crate::named::{first_gap, named_contents};
use crate::sequence::{ContentName, SequenceName, StepNumber, StepRead, read_content, read_step};
use crate::store::{ObjectName, ObjectStore, ReadOutcome, corrupt};

/// The consistent cut of `store` (STO-11.9): the store is listed once and the last step listed
/// of every kept sequence is noted (STO-11.16); each sequence is read from its start (STO-11.13)
/// up to that step, then each content those steps name. Steps a writer adds after the list are not part
/// of it. Nothing is written.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` with the object name when a step on the way or a named content is absent
/// or damaged; the failure of the store otherwise, with the object name when a read fails.
pub(super) async fn cut_of(store: &dyn ObjectStore) -> Result<ArchiveObjects, ArchiveFailure> {
    let listed = store.list("").await.map_err(ArchiveFailure::unnamed)?;
    let mut sequences: BTreeMap<SequenceName, Vec<StepNumber>> = BTreeMap::new();
    for name in listed {
        if let Some((_, Kept::Step(sequence, number))) = kept_of(name.as_str()) {
            sequences.entry(sequence).or_default().push(number);
        }
    }
    let mut objects = ArchiveObjects::default();
    let mut named = BTreeMap::new();
    for (sequence, numbers) in &mut sequences {
        numbers.sort_unstable();
        copy_sequence(store, sequence, numbers, &mut objects, &mut named).await?;
    }
    for (object, content) in named {
        copy_content(store, object, &content, &mut objects).await?;
    }
    Ok(objects)
}

/// Copies the steps `numbers`, in increasing order, of `sequence` into `objects`, each checked as
/// a step (CON-37.3), and adds the contents they name to `named`, by object name.
async fn copy_sequence(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    numbers: &[StepNumber],
    objects: &mut ArchiveObjects,
    named: &mut BTreeMap<ObjectName, ContentName>,
) -> Result<(), ArchiveFailure> {
    let mut last = None;
    for number in numbers {
        let object = sequence
            .step_object(*number)
            .map_err(ArchiveFailure::unnamed)?;
        let failed = |failure| ArchiveFailure::named(failure, object.as_str());
        let ReadOutcome::Found(bytes) =
            store.read(&object, MOST_STEP_BYTES).await.map_err(failed)?
        else {
            return Err(failed(corrupt()));
        };
        objects.insert(object.clone(), bytes);
        let StepRead::Found(step) = read_step(objects, sequence, *number)
            .await
            .map_err(failed)?
        else {
            return Err(failed(corrupt()));
        };
        for content in named_contents(store, &step).await.map_err(failed)? {
            named.insert(content.object_name().map_err(failed)?, content);
        }
        last = Some(step);
    }
    match first_gap(sequence, numbers, last.as_ref()) {
        None => Ok(()),
        Some(gap) => {
            let absent = sequence.step_object(gap).map_err(ArchiveFailure::unnamed)?;
            Err(ArchiveFailure::named(corrupt(), absent.as_str()))
        }
    }
}

/// Copies the content `name`, of the object `object`, into `objects`, verified against its
/// name (STO-3.1).
async fn copy_content(
    store: &dyn ObjectStore,
    object: ObjectName,
    name: &ContentName,
    objects: &mut ArchiveObjects,
) -> Result<(), ArchiveFailure> {
    let failed = |failure| ArchiveFailure::named(failure, object.as_str());
    match read_content(store, name, MOST_CONTENT_BYTES)
        .await
        .map_err(failed)?
    {
        ReadOutcome::Found(bytes) => {
            objects.insert(object, bytes);
            Ok(())
        }
        ReadOutcome::Absent => Err(failed(corrupt())),
    }
}
