//! The library built from storage alone, for a server with no snapshot it can verify
//! (STO-5.16): every sequence of `entries/…` and `grants/…` listed and read, and the folder
//! tree.

use std::collections::BTreeSet;

use ceyx_contracts::error::Failure;
use ceyx_storage::removal::read_sequence;
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::store::{ObjectName, ObjectStore};
use ceyx_storage::tree::NameForm;

use super::index::LibraryIndex;
use super::sequences::{ENTRIES_PREFIX, FOLDERS, GRANTS_PREFIX};

impl LibraryIndex {
    /// Lists every sequence of `entries/…` and `grants/…`, reads each and keeps its state, then
    /// reads the folder tree (STO-5.16). What the index held is replaced.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when a sequence is damaged; otherwise the failure of storage, or
    /// [`Failure::internal`] when the lock is broken.
    pub async fn rebuild(
        &self,
        store: &dyn ObjectStore,
        forms: &dyn NameForm,
    ) -> Result<(), Failure> {
        self.load(store, forms, Vec::new()).await?;
        for prefix in [ENTRIES_PREFIX, GRANTS_PREFIX] {
            for sequence in sequences_under(store, prefix).await? {
                let read = read_sequence(store, &sequence).await?;
                self.take(store, forms, read).await?;
            }
        }
        let folders = SequenceName::new(FOLDERS)?;
        let read = read_sequence(store, &folders).await?;
        self.take(store, forms, read).await
    }
}

/// The sequences whose steps are listed under `prefix`, in increasing byte order of name.
///
/// # Errors
///
/// The failure of storage.
async fn sequences_under(
    store: &dyn ObjectStore,
    prefix: &str,
) -> Result<BTreeSet<SequenceName>, Failure> {
    Ok(store
        .list(prefix)
        .await?
        .iter()
        .filter_map(sequence_of)
        .collect())
}

/// The sequence `name` is a step of, or `None` when it is no step.
fn sequence_of(name: &ObjectName) -> Option<SequenceName> {
    let mut parts = name.as_str().rsplitn(3, '/');
    let _number = parts.next()?;
    let _block = parts.next()?;
    let sequence = SequenceName::new(parts.next()?).ok()?;
    sequence.step_number_of(name).map(|_| sequence)
}
