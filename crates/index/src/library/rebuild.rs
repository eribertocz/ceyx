//! The library built from storage alone, for a server with no snapshot it can verify
//! (STO-5.16): every sequence of `entries/…` and `grants/…` listed and read, and the folder
//! tree.

use std::collections::BTreeMap;

use ceyx_contracts::error::Failure;
use ceyx_storage::removal::{read_sequence, read_sequence_after};
use ceyx_storage::sequence::{SequenceName, StepNumber, StepRead, read_step};
use ceyx_storage::store::{ObjectName, ObjectStore};
use ceyx_storage::tree::{NameForm, ReadFuture, Several};

use super::aside::aside;
use super::index::LibraryIndex;
use super::sequences::{ENTRIES_PREFIX, GRANTS_PREFIX};
use super::taken::Taken;

impl LibraryIndex {
    /// Lists every sequence of `entries/…` and `grants/…`, reads each, several at once, and
    /// keeps its state, then reads the folder tree (STO-5.16). What the index held is replaced.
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
            let sequences = sequences_under(store, prefix).await?;
            let reads = sequences
                .iter()
                .map(|(sequence, last)| -> ReadFuture<'_, _> {
                    Box::pin(read_listed(store, sequence, *last))
                });
            let mut reads = Several::new(reads);
            while let Some(taken) = reads.next().await {
                self.hold(taken?)?;
            }
        }
        self.take_tree(store, forms).await
    }
}

/// The sequences whose steps are listed under `prefix`, in increasing byte order of name, each
/// with the highest step listed.
///
/// # Errors
///
/// The failure of storage.
pub(super) async fn sequences_under(
    store: &dyn ObjectStore,
    prefix: &str,
) -> Result<BTreeMap<SequenceName, StepNumber>, Failure> {
    let mut sequences = BTreeMap::new();
    for (sequence, number) in store.list(prefix).await?.iter().filter_map(step_of) {
        let last = sequences.entry(sequence).or_insert(number);
        *last = number.max(*last);
    }
    Ok(sequences)
}

/// What the sequence `sequence` gives, read forward from the highest step listed, `last`, as a
/// server that knows no step of it does (STO-3.5): the list of every sequence stands for its
/// own.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged; otherwise the failure of storage.
async fn read_listed(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    last: StepNumber,
) -> Result<Taken, Failure> {
    let read = match read_step(store, sequence, last).await? {
        StepRead::Found(step) => read_sequence_after(store, step).await?,
        // The list was not current: the sequence is listed again.
        StepRead::Absent => read_sequence(store, sequence).await?,
    };
    aside(move || Taken::of(read)).await
}

/// The sequence `name` is a step of and its number, or `None` when it is no step.
fn step_of(name: &ObjectName) -> Option<(SequenceName, StepNumber)> {
    let mut parts = name.as_str().rsplitn(3, '/');
    let _number = parts.next()?;
    let _block = parts.next()?;
    let sequence = SequenceName::new(parts.next()?).ok()?;
    let number = sequence.step_number_of(name)?;
    Some((sequence, number))
}
