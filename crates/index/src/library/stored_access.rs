//! The folder tree and the grants read from storage, for a server that no longer trusts its index
//! because a feed cannot be followed (STO-5.17). The index itself is left as the feeds made it.

use std::collections::BTreeMap;
use std::sync::Arc;

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::GrantsGrantsItem;
use ceyx_storage::removal::{SequenceState, read_sequence, read_sequence_after};
use ceyx_storage::sequence::{SequenceName, Step, StepNumber, StepRead, end_after, read_step};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::{NameForm, ReadFuture, Several, read_tree};

use super::folders::{FolderView, grants_of};
use super::index::is_corrupt;
use super::rebuild::sequences_under;
use super::sequences::GRANTS_PREFIX;
use super::taken::Taken;

/// The grants of a folder as they were last read.
struct ReadGrants {
    /// The last step of their sequence.
    last: Step,
    /// The folder and its grants; `None` for a sequence without a state, or gone.
    held: Option<(String, Vec<GrantsGrantsItem>)>,
}

/// What a sequence of grants is read from.
enum Source {
    /// The last step read of it.
    Known(Step),
    /// The highest step a list gave.
    Listed(SequenceName, StepNumber),
}

/// The folder tree and the grants of storage, kept between readings: each reads again, by name,
/// the step after the last one known of each sequence, so a change is never missed, even by a
/// store whose lists are late (STO-3.6).
#[derive(Default)]
pub struct StoredAccess {
    /// The folder tree and the grants last read.
    view: FolderView,
    /// The grants of each sequence known.
    grants: BTreeMap<SequenceName, ReadGrants>,
}

impl StoredAccess {
    /// The folder tree and the grants storage holds now.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the folder tree is damaged; otherwise the failure of storage.
    pub async fn read(
        &mut self,
        store: &dyn ObjectStore,
        forms: &dyn NameForm,
    ) -> Result<FolderView, Failure> {
        self.read_folders(store, forms).await?;
        self.read_grants(store).await?;
        Ok(self.view.clone())
    }

    /// Reads the folder tree whole, unless no step follows the last one known (STO-3.13).
    async fn read_folders(
        &mut self,
        store: &dyn ObjectStore,
        forms: &dyn NameForm,
    ) -> Result<(), Failure> {
        let known = self.view.tree().and_then(|tree| tree.last().cloned());
        if let Some(known) = known {
            let number = known.number();
            if end_after(store, known).await?.number() == number {
                return Ok(());
            }
        }
        self.view.tree = Some(Arc::new(read_tree(store, forms).await?));
        Ok(())
    }

    /// Reads every sequence of grants, several at once, each after its last step known. A damaged
    /// one gives no access, and the others go on.
    async fn read_grants(&mut self, store: &dyn ObjectStore) -> Result<(), Failure> {
        let listed = sequences_under(store, GRANTS_PREFIX).await?;
        let unknown = listed
            .into_iter()
            .filter(|(sequence, _)| !self.grants.contains_key(sequence))
            .map(|(sequence, last)| Source::Listed(sequence, last));
        let known = self
            .grants
            .values()
            .map(|grants| Source::Known(grants.last.clone()));
        let sources: Vec<Source> = known.chain(unknown).collect();
        let reads = sources
            .into_iter()
            .map(|from| -> ReadFuture<'_, _> { Box::pin(read_or_damaged(store, from)) });
        let mut reads = Several::new(reads);
        let mut changed = false;
        while let Some(read) = reads.next().await {
            changed |= match read? {
                Ok(read) => self.keep(read)?,
                Err(damaged) => self.grants.remove(&damaged).is_some(),
            };
        }
        if changed {
            let held = self
                .grants
                .values()
                .filter_map(|grants| grants.held.clone());
            self.view.grants = Arc::new(held.collect());
        }
        Ok(())
    }

    /// Keeps `read`, a sequence of grants; tells whether it changed.
    fn keep(&mut self, read: SequenceState) -> Result<bool, Failure> {
        let (SequenceState::Gone { last, .. }
        | SequenceState::Open {
            last: Some(last), ..
        }) = &read
        else {
            return Ok(false);
        };
        let last = last.clone();
        let known = self.grants.get(last.sequence());
        if known.is_some_and(|known| known.last.number() == last.number()) {
            return Ok(false);
        }
        let held = match Taken::of(read)? {
            Taken::Grants(folder, state) => {
                Some((folder.as_str().to_owned(), grants_of(&state.body)?))
            }
            _ => None,
        };
        self.grants
            .insert(last.sequence().clone(), ReadGrants { last, held });
        Ok(true)
    }
}

/// The sequence of `from`, read to its end, or its name when a step of it is damaged.
///
/// # Errors
///
/// The failure of storage, other than a damaged step.
async fn read_or_damaged(
    store: &dyn ObjectStore,
    from: Source,
) -> Result<Result<SequenceState, SequenceName>, Failure> {
    let sequence = match &from {
        Source::Known(step) => step.sequence().clone(),
        Source::Listed(sequence, _) => sequence.clone(),
    };
    match read_from(store, from).await {
        Ok(read) => Ok(Ok(read)),
        Err(failure) if is_corrupt(&failure) => Ok(Err(sequence)),
        Err(failure) => Err(failure),
    }
}

/// The sequence of `from`, read to its end.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged; otherwise the failure of storage.
async fn read_from(store: &dyn ObjectStore, from: Source) -> Result<SequenceState, Failure> {
    let (sequence, number) = match from {
        Source::Known(step) => return read_sequence_after(store, step).await,
        Source::Listed(sequence, number) => (sequence, number),
    };
    match read_step(store, &sequence, number).await? {
        StepRead::Found(step) => read_sequence_after(store, step).await,
        // The list was not current: the sequence is listed again.
        StepRead::Absent => read_sequence(store, &sequence).await,
    }
}
