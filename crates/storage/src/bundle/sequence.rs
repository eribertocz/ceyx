//! Reading `bundles` and the files of a version, writing the files of this server's version,
//! and writing the next step of `bundles` (CON-59, CON-60).

use ceyx_contracts::error::Failure;

use super::body::{FILES_LIMITS, bundles_body, files_bytes, files_of, versions_of};
use super::{BUNDLES_SEQUENCE, MOST_FILE_BYTES, StoredFile, StoredVersion, Version};
use crate::removal::{CondemnedContent, save_content};
use crate::sequence::{
    ContentName, NewStep, SequenceName, Step, StepHolding, StepWriter, WriteOutcome, end_of,
    read_content, state_of,
};
use crate::store::{ObjectStore, ReadOutcome, corrupt};
use crate::tree::{ReadFuture, Several};

/// The most times a step of `bundles` is written again after another server took it first.
const MOST_TURNS: usize = 10;

/// The most files of the application written at once: enough that a start is not the sum of its
/// writes (PRF-8.4), and few enough that a start asks little of the store and of the memory, as each
/// write holds a copy of its file.
pub(super) const FILES_AT_ONCE: usize = 16;

/// What `bundles` holds: its last step and the versions its state lists, none before its
/// first step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldBundles {
    /// The last step, the one the next step follows.
    last: Option<Step>,
    /// The versions the state lists, in increasing order.
    versions: Vec<StoredVersion>,
}

impl HeldBundles {
    /// The versions the state lists, in increasing order.
    #[must_use]
    pub fn versions(&self) -> &[StoredVersion] {
        &self.versions
    }

    /// The last step, `None` before the first.
    #[must_use]
    pub const fn last(&self) -> Option<&Step> {
        self.last.as_ref()
    }
}

/// The sequence `bundles`.
fn bundles_sequence() -> Result<SequenceName, Failure> {
    SequenceName::new(BUNDLES_SEQUENCE)
}

/// Reads `bundles` (STO-11.7): its end, then its state.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step read is damaged, or its state does not hold a `ceyx.bundles`
/// (CON-59); otherwise the failure of the store.
pub async fn read_bundles(store: &dyn ObjectStore) -> Result<HeldBundles, Failure> {
    let last = end_of(store, &bundles_sequence()?).await?;
    let versions = match state_of(store, last.clone()).await? {
        Some(state) => versions_of(&state)?,
        None => Vec::new(),
    };
    Ok(HeldBundles { last, versions })
}

/// The versions the state step `state` of `bundles` lists, such as an older step the cleaning
/// reads (CON-59).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it does not hold a `ceyx.bundles` in increasing order of version.
pub fn versions_at(state: &Step) -> Result<Vec<StoredVersion>, Failure> {
    versions_of(state)
}

/// The files the `ceyx.bundle_files` `files` names, of `version`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is absent, damaged, of another version, or out of order (CON-60.3);
/// otherwise the failure of the store.
pub async fn read_files(
    store: &dyn ObjectStore,
    version: &Version,
    files: &ContentName,
) -> Result<Vec<StoredFile>, Failure> {
    let ReadOutcome::Found(bytes) = read_content(store, files, FILES_LIMITS.bytes).await? else {
        return Err(corrupt());
    };
    let (named, files) = files_of(&bytes)?;
    if named != *version {
        return Err(corrupt());
    }
    Ok(files)
}

/// The bytes of the file `file`, read from storage once and checked against its name.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is absent or damaged: a damaged object is never served
/// (STO-11.6); otherwise the failure of the store.
pub async fn read_file(store: &dyn ObjectStore, file: &StoredFile) -> Result<Vec<u8>, Failure> {
    match read_content(store, &file.content, MOST_FILE_BYTES).await? {
        ReadOutcome::Found(bytes) => Ok(bytes),
        ReadOutcome::Absent => Err(corrupt()),
    }
}

/// Stores each of `files` as content, at most [`FILES_AT_ONCE`] at once, and answers them in the
/// order of `files`, whichever was stored first (ENG-4.1).
///
/// # Errors
///
/// The failure of the first of `files` that could not be stored; the writes in flight are then
/// given up.
async fn save_files(
    store: &dyn ObjectStore,
    condemned: &dyn CondemnedContent,
    files: &[(String, Vec<u8>)],
) -> Result<Vec<StoredFile>, Failure> {
    let writes = files
        .iter()
        .map(|(path, bytes)| -> ReadFuture<'_, StoredFile> {
            Box::pin(async move {
                let content = save_content(store, bytes.clone(), condemned).await?;
                Ok(StoredFile {
                    path: path.clone(),
                    content,
                })
            })
        });
    let mut writes = Several::at_most(FILES_AT_ONCE, writes);
    let mut stored = Vec::with_capacity(files.len());
    while let Some(file) = writes.next().await {
        stored.push(file?);
    }
    Ok(stored)
}

/// Stores the browser application of `version`, the files `files` (path and bytes), at start
/// and before the server serves (CON-59.3): the files as content, several at once, then their
/// `ceyx.bundle_files`, then, unless `bundles` holds `version` with those files and no
/// `last_seen`, the next step of `bundles` with them and without `last_seen`. It answers what
/// `bundles` holds after.
///
/// # Errors
///
/// [`Failure::internal`] for no file, more than 10 000, or a path twice; the failures of
/// `condemned`, of the store and of [`StepWriter::write`].
pub async fn store_application(
    writer: &StepWriter<'_>,
    condemned: &dyn CondemnedContent,
    version: Version,
    files: &[(String, Vec<u8>)],
) -> Result<HeldBundles, Failure> {
    let stored = save_files(writer.store, condemned, files).await?;
    let listed = files_bytes(version, &stored)?;
    let files = save_content(writer.store, listed, condemned).await?;
    let own = StoredVersion {
        version,
        files,
        last_seen: None,
    };
    for _ in 0..MOST_TURNS {
        let held = read_bundles(writer.store).await?;
        if held.versions.contains(&own) {
            return Ok(held);
        }
        let mut versions: Vec<StoredVersion> = held
            .versions
            .iter()
            .filter(|stored| stored.version != own.version)
            .cloned()
            .collect();
        versions.push(own.clone());
        if let Some(written) = write_bundles(writer, &held, &versions).await? {
            return Ok(written);
        }
    }
    Err(Failure::new(ceyx_contracts::error::ErrorCode::STO_CONFLICT))
}

/// Writes the next step of `bundles` after `held`, listing `versions` (CON-59.3); `None` when
/// another server created that step first.
///
/// # Errors
///
/// [`Failure::internal`] for no version, more than 64 or one twice; the failures of
/// [`StepWriter::write`].
pub async fn write_bundles(
    writer: &StepWriter<'_>,
    held: &HeldBundles,
    versions: &[StoredVersion],
) -> Result<Option<HeldBundles>, Failure> {
    let step = NewStep {
        holding: StepHolding::State(bundles_body(versions)?),
        record_id: None,
        claim: None,
    };
    match writer
        .write(&bundles_sequence()?, held.last.as_ref(), step)
        .await?
    {
        WriteOutcome::Written(step) => {
            let mut sorted = versions.to_vec();
            sorted.sort_by_key(|stored| stored.version);
            Ok(Some(HeldBundles {
                last: Some(step),
                versions: sorted,
            }))
        }
        WriteOutcome::Taken(_) => Ok(None),
    }
}
