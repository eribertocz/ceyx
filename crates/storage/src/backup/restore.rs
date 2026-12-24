//! Writing a verified archive into an empty store (STO-11.10, STO-11.18), a few objects at a time
//! (STO-11.17).

use std::collections::BTreeSet;

use ceyx_contracts::error::{ErrorCode, Failure};

use super::objects::OBJECTS_AT_ONCE;
use super::{ArchiveCounts, ArchiveFailure, VerifiedArchive};
use crate::sequence::{ContentName, SequenceName, StepNumber, step_in, write_content};
use crate::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, unavailable};
use crate::tree::{ReadFuture, Several};

/// The sends of one create at most: the first and two repeats (STO-3.8).
const MOST_SENDS: u32 = 3;

/// Restores `archive` into `store` (STO-11.10, STO-11.18) and answers what it wrote. It
/// refuses a store that lists any name, writing nothing. It creates every content object, then the
/// steps of each sequence in the order of their numbers, with "create". Each object is read from
/// the archive when it is written, verified again, for the file may have changed since, and let go:
/// a few contents go at once, then a few sequences (STO-11.17). It registers no feed identity. The
/// first create that fails stops it; what was written stays written.
///
/// A content "create" answered "exists" is a success (STO-3.1); a step's is another writer's
/// step (STO-3.3). After an answer that is not clear the object is read: present with the same
/// bytes is a success; absent, the same bytes are sent again, at most three sends in all
/// (STO-3.8).
///
/// # Errors
///
/// `CYX_STO_NOT_EMPTY` when the store lists a name; `CYX_STO_ARCHIVE_INVALID` with the name of an
/// object the file no longer holds as it was verified; otherwise the failure of the create that
/// failed, with its object name: `CYX_STO_CONFLICT` when a step exists, `CYX_STO_UNAVAILABLE`
/// when the store fails or the third answer is still not clear, or the failure of the store.
pub async fn restore_archive(
    archive: &VerifiedArchive,
    store: &dyn ObjectStore,
) -> Result<ArchiveCounts, ArchiveFailure> {
    let listed = store.list("").await.map_err(ArchiveFailure::unnamed)?;
    if !listed.is_empty() {
        return Err(ArchiveFailure::unnamed(Failure::new(
            ErrorCode::STO_NOT_EMPTY,
        )));
    }
    let contents = archive.contents.iter();
    let writes = contents.map(|(object, content)| -> ReadFuture<'_, _> {
        Box::pin(async move { Ok(restore_content(archive, store, object, content).await) })
    });
    run(writes).await?;
    let sequences = archive.sequences.iter();
    let writes = sequences.map(|(sequence, numbers)| -> ReadFuture<'_, _> {
        Box::pin(async move { Ok(restore_sequence(archive, store, sequence, numbers).await) })
    });
    run(writes).await?;
    Ok(archive.counts())
}

/// Runs `writes`, a few at once, to the first that fails in their order.
async fn run<'a>(
    writes: impl Iterator<Item = ReadFuture<'a, Result<(), ArchiveFailure>>>,
) -> Result<(), ArchiveFailure> {
    let mut writes = Several::at_most(OBJECTS_AT_ONCE, writes);
    while let Some(written) = writes.next().await {
        written.map_err(ArchiveFailure::unnamed)??;
    }
    Ok(())
}

/// Creates the content `content`, the object `object` of `archive`, verified against its name.
async fn restore_content(
    archive: &VerifiedArchive,
    store: &dyn ObjectStore,
    object: &ObjectName,
    content: &ContentName,
) -> Result<(), ArchiveFailure> {
    let bytes = archive.objects.bytes(object)?;
    if ceyx_crypto::sha256(&bytes) != content.digest() {
        return Err(ArchiveFailure::invalid(Some(object.as_str())));
    }
    write_content(store, bytes, content.generation())
        .await
        .map(|_| ())
        .map_err(|failure| ArchiveFailure::named(failure, object.as_str()))
}

/// Creates the steps `numbers` of `sequence`, one after another, each checked (CON-37.3).
async fn restore_sequence(
    archive: &VerifiedArchive,
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    numbers: &BTreeSet<StepNumber>,
) -> Result<(), ArchiveFailure> {
    for number in numbers {
        let object = sequence
            .step_object(*number)
            .map_err(ArchiveFailure::unnamed)?;
        let bytes = archive.objects.bytes(&object)?;
        if step_in(&bytes, sequence, *number).is_none() {
            return Err(ArchiveFailure::invalid(Some(object.as_str())));
        }
        create_step(store, &object, &bytes)
            .await
            .map_err(|failure| ArchiveFailure::named(failure, object.as_str()))?;
    }
    Ok(())
}

/// Creates the step `object` holding `bytes` in `store`, as [`restore_archive`] says.
async fn create_step(
    store: &dyn ObjectStore,
    object: &ObjectName,
    bytes: &[u8],
) -> Result<(), Failure> {
    let length = u64::try_from(bytes.len()).map_err(|_| Failure::internal())?;
    for _ in 0..MOST_SENDS {
        match store.create(object, bytes.to_vec()).await? {
            CreateOutcome::Created => return Ok(()),
            CreateOutcome::Exists => return Err(Failure::new(ErrorCode::STO_CONFLICT)),
            CreateOutcome::Unclear => match store.read(object, length).await? {
                ReadOutcome::Found(found) if found == bytes => return Ok(()),
                ReadOutcome::Found(_) => return Err(Failure::new(ErrorCode::STO_CONFLICT)),
                ReadOutcome::Absent => {}
            },
        }
    }
    Err(unavailable())
}
