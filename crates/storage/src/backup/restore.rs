//! Writing a verified archive into an empty store (STO-11.10, STO-11.18).

use ceyx_contracts::error::{ErrorCode, Failure};

use super::{ArchiveCounts, ArchiveFailure, VerifiedArchive};
use crate::sequence::write_content;
use crate::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, unavailable};

/// The sends of one create at most: the first and two repeats (STO-3.8).
const MOST_SENDS: u32 = 3;

/// Restores `archive` into `store` (STO-11.10, STO-11.18) and answers what it wrote. It
/// refuses a store that lists any name, writing nothing. It creates every content object, in
/// the order of their names, then the steps of each sequence in the order of their numbers,
/// with "create". It registers no feed identity. The first create that fails stops it; what
/// was written stays written.
///
/// A content "create" answered "exists" is a success (STO-3.1); a step's is another writer's
/// step (STO-3.3). After an answer that is not clear the object is read: present with the same
/// bytes is a success; absent, the same bytes are sent again, at most three sends in all
/// (STO-3.8).
///
/// # Errors
///
/// `CYX_STO_NOT_EMPTY` when the store lists a name; otherwise the failure of the create that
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
    for (object, content) in &archive.contents {
        let failed = |failure| ArchiveFailure::named(failure, object.as_str());
        let bytes = archive
            .objects
            .bytes(object)
            .ok_or_else(|| failed(Failure::internal()))?;
        write_content(store, bytes.to_vec(), content.generation())
            .await
            .map_err(failed)?;
    }
    for object in &archive.steps {
        let failed = |failure| ArchiveFailure::named(failure, object.as_str());
        let bytes = archive
            .objects
            .bytes(object)
            .ok_or_else(|| failed(Failure::internal()))?;
        create_step(store, object, bytes).await.map_err(failed)?;
    }
    Ok(archive.counts())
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
