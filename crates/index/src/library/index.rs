//! The library in the index, built from the feeds (STO-5.2, STO-5.3, STO-5.8).

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{StepKind, Uuid};
use ceyx_storage::feed::{FeedRecord, Outcome};
use ceyx_storage::removal::{SequenceState, read_sequence_after};
use ceyx_storage::sequence::{SequenceName, Step, StepPlace, StepRead, read_step, state_of};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::{NameForm, read_tree};
use ceyx_telemetry::Metrics;

use super::body::corrupt;
use super::entry::IndexedEntry;
use super::folders::{FolderView, grants_of};
use super::search::TrigramIndex;
use super::sequences::{IndexedKind, IndexedState};
use crate::follow::FeedSink;

/// What the index holds, behind its lock.
#[derive(Default)]
pub(super) struct Held {
    /// Every sequence held, with its last step and the body of its state (CON-54.3).
    pub(super) states: BTreeMap<SequenceName, IndexedState>,
    /// The entries, by `id`.
    pub(super) entries: BTreeMap<String, IndexedEntry>,
    /// The trigrams of the texts of the entries.
    pub(super) trigrams: TrigramIndex,
    /// The folder tree and the grants.
    pub(super) folders: FolderView,
    /// The steps the feeds named, to read, in the order they were named.
    to_read: Vec<StepPlace>,
}

/// The library in the index (STO-5.2): per entry its name, folder, tags, state and last step,
/// the catalog items it uses and its texts for search; the folder tree and each folder's
/// grants. It holds every sequence of `entries/…` and `grants/…`, and `folders`, with the last
/// step it knows and the body of its state (CON-54.3).
///
/// As a [`FeedSink`] it takes the `done` of each act on those sequences and each announcement
/// settled (STO-5.8); [`LibraryIndex::read_named`] then reads the steps they name, and the state
/// with the highest step is kept, so the feeds may be read in any order and more than once.
/// The server that made a change hands its read at once ([`LibraryIndex::take`], STO-5.3).
#[derive(Default)]
pub struct LibraryIndex {
    /// What the index holds.
    pub(super) held: Mutex<Held>,
}

impl LibraryIndex {
    /// An index that holds nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads every step the feeds named since the last call, in the order they were named,
    /// and the steps after each, and keeps the state found (STO-5.8). An absent step is
    /// dropped; it is named again when its announcement is settled.
    ///
    /// # Errors
    ///
    /// The failure of storage: the step that failed and those after it are read at the next
    /// call. `CYX_STO_CORRUPT`, once every step was read, when one was damaged: its sequence
    /// keeps the state held before (STO-3.7). [`Failure::internal`] when the lock is broken.
    pub async fn read_named(
        &self,
        store: &dyn ObjectStore,
        forms: &dyn NameForm,
    ) -> Result<(), Failure> {
        let to_read = std::mem::take(&mut self.lock()?.to_read);
        let mut places = to_read.into_iter();
        let mut damaged = false;
        while let Some(place) = places.next() {
            match read_place(store, &place).await {
                Ok(Some(read)) => match self.take(store, forms, read).await {
                    Ok(()) => {}
                    Err(failure) if is_corrupt(&failure) => damaged = true,
                    Err(failure) => return Err(failure),
                },
                Ok(None) => {}
                Err(failure) if is_corrupt(&failure) => damaged = true,
                Err(failure) => {
                    let mut held = self.lock()?;
                    let later = std::mem::take(&mut held.to_read);
                    held.to_read = std::iter::once(place).chain(places).chain(later).collect();
                    return Err(failure);
                }
            }
        }
        if damaged { Err(corrupt()) } else { Ok(()) }
    }

    /// Keeps `read`, a sequence read from storage, unless the index knows a later step of it
    /// (STO-5.8): a state is held, a sequence without one or gone is dropped (CON-61.3). The
    /// folder tree is read whole, with its parts (STO-3.13). A sequence the library does not
    /// index is ignored.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the state is damaged: the state held before stays. The failure of
    /// storage while the tree is read. [`Failure::internal`] when the lock is broken.
    pub async fn take(
        &self,
        store: &dyn ObjectStore,
        forms: &dyn NameForm,
        read: SequenceState,
    ) -> Result<(), Failure> {
        let (sequence, last, state) = match read {
            SequenceState::Gone { last, .. } => (last.sequence().clone(), Some(last), None),
            SequenceState::Open { last: None, .. } => return Ok(()),
            SequenceState::Open {
                last: Some(last),
                state,
            } => (last.sequence().clone(), Some(last), state),
        };
        let Some(kind) = IndexedKind::of(&sequence) else {
            return Ok(());
        };
        if kind == IndexedKind::Folders {
            return self.take_tree(store, forms).await;
        }
        let number = last
            .as_ref()
            .map(Step::number)
            .ok_or_else(Failure::internal)?;
        let mut held = self.lock()?;
        if held
            .states
            .get(&sequence)
            .is_some_and(|known| known.number > number)
        {
            return Ok(());
        }
        if let Some(body) = state.map(|state| state_body(&state)).transpose()? {
            held.keep(&sequence, &kind, IndexedState { number, body })
        } else {
            held.drop_sequence(&sequence, &kind);
            Ok(())
        }
    }

    /// Reads the folder tree whole and keeps it, with the body of its state (STO-3.13).
    async fn take_tree(
        &self,
        store: &dyn ObjectStore,
        forms: &dyn NameForm,
    ) -> Result<(), Failure> {
        let tree = read_tree(store, forms).await?;
        let state = state_of(store, tree.last().cloned()).await?;
        let mut held = self.lock()?;
        let sequence = SequenceName::new(super::sequences::FOLDERS)?;
        match (tree.last(), state) {
            (Some(last), Some(state)) => {
                let body = state_body(&state)?;
                held.states.insert(
                    sequence,
                    IndexedState {
                        number: last.number(),
                        body,
                    },
                );
            }
            _ => {
                held.states.remove(&sequence);
            }
        }
        held.folders.tree = Some(tree);
        Ok(())
    }

    /// Every sequence held, with its last step and the body of its state, in increasing byte
    /// order of name: what a snapshot holds of the library (CON-54.3).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    pub fn states(&self) -> Result<Vec<(SequenceName, IndexedState)>, Failure> {
        Ok(self
            .lock()?
            .states
            .iter()
            .map(|(name, state)| (name.clone(), state.clone()))
            .collect())
    }

    /// Holds `states`, the sequences of a snapshot (CON-54.4), in place of what the index held,
    /// and reads the folder tree whole when they hold `folders`. A sequence the library does not
    /// index is left to its owner.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when a state is damaged; the failure of storage while the tree is read;
    /// [`Failure::internal`] when the lock is broken.
    pub async fn load(
        &self,
        store: &dyn ObjectStore,
        forms: &dyn NameForm,
        states: Vec<(SequenceName, IndexedState)>,
    ) -> Result<(), Failure> {
        let mut loaded = Held::default();
        let mut tree = false;
        for (sequence, state) in states {
            match IndexedKind::of(&sequence) {
                Some(IndexedKind::Folders) => tree = true,
                Some(kind) => loaded.keep(&sequence, &kind, state)?,
                None => {}
            }
        }
        *self.lock()? = loaded;
        if tree {
            self.take_tree(store, forms).await?;
        }
        Ok(())
    }

    /// The bytes the index takes in memory, as `ceyx_index_memory_bytes` counts them: the
    /// entries, their texts and trigrams, the folders and grants, and the bodies held.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    pub fn memory_bytes(&self) -> Result<u64, Failure> {
        let held = self.lock()?;
        let entries: usize = held.entries.values().map(IndexedEntry::bytes).sum();
        let bodies: usize = held
            .states
            .iter()
            .map(|(name, state)| name.as_str().len() + canonical_bytes(&state.body.as_read).len())
            .sum();
        let total = entries + bodies + held.trigrams.bytes() + held.folders.bytes();
        u64::try_from(total).map_err(|_| Failure::internal())
    }

    /// Records [`LibraryIndex::memory_bytes`] as `ceyx_index_memory_bytes`.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    pub fn report_memory(&self, metrics: &Metrics) -> Result<(), Failure> {
        metrics.index_memory(self.memory_bytes()?);
        Ok(())
    }

    /// What the index holds, locked.
    pub(super) fn lock(&self) -> Result<MutexGuard<'_, Held>, Failure> {
        self.held.lock().map_err(|_| Failure::internal())
    }
}

impl Held {
    /// Keeps `state` for `sequence`, of `kind`, with what it gives the index.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the body is damaged, or an entry's `id` is not its sequence's
    /// (CON-48.2): the state held before stays.
    fn keep(
        &mut self,
        sequence: &SequenceName,
        kind: &IndexedKind,
        state: IndexedState,
    ) -> Result<(), Failure> {
        match kind {
            IndexedKind::Entry(id) => {
                let entry = IndexedEntry::read(&state.body, state.number)?;
                if entry.id != *id {
                    return Err(corrupt());
                }
                if let Some(before) = self.entries.remove(id.as_str()) {
                    self.trigrams.remove(id.as_str(), &before.texts);
                }
                self.trigrams.add(id.as_str(), &entry.texts);
                self.entries.insert(id.as_str().to_owned(), entry);
            }
            IndexedKind::Grants(folder) => {
                let grants = grants_of(&state.body)?;
                self.folders
                    .grants
                    .insert(folder.as_str().to_owned(), grants);
            }
            IndexedKind::Folders => {}
        }
        self.states.insert(sequence.clone(), state);
        Ok(())
    }

    /// Drops `sequence`, of `kind`, and what it gave the index.
    fn drop_sequence(&mut self, sequence: &SequenceName, kind: &IndexedKind) {
        match kind {
            IndexedKind::Entry(id) => {
                if let Some(before) = self.entries.remove(id.as_str()) {
                    self.trigrams.remove(id.as_str(), &before.texts);
                }
            }
            IndexedKind::Grants(folder) => {
                self.folders.grants.remove(folder.as_str());
            }
            IndexedKind::Folders => {}
        }
        self.states.remove(sequence);
    }
}

impl FeedSink for LibraryIndex {
    fn record(&self, _: &Uuid, _: &StepPlace, records: &[FeedRecord]) {
        let Ok(mut held) = self.held.lock() else {
            return;
        };
        for record in records {
            if let FeedRecord::Done {
                sequence,
                number,
                outcome: Outcome::Done,
            } = record
                && IndexedKind::of(sequence).is_some()
            {
                note(
                    &mut held.to_read,
                    StepPlace {
                        sequence: sequence.clone(),
                        number: *number,
                    },
                );
            }
        }
    }

    fn settled(&self, place: &StepPlace) {
        if IndexedKind::of(&place.sequence).is_some()
            && let Ok(mut held) = self.held.lock()
        {
            note(&mut held.to_read, place.clone());
        }
    }
}

/// The sequence of `place`, read from its step on, or `None` when the step is absent.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged; otherwise the failure of storage.
async fn read_place(
    store: &dyn ObjectStore,
    place: &StepPlace,
) -> Result<Option<SequenceState>, Failure> {
    match read_step(store, &place.sequence, place.number).await? {
        StepRead::Found(step) => read_sequence_after(store, step).await.map(Some),
        StepRead::Absent => Ok(None),
    }
}

/// The body of the state step `state`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is not a `state` with a body.
fn state_body(state: &Step) -> Result<ceyx_contracts::generated::StepBody, Failure> {
    let document = state.document();
    if document.kind != StepKind::State {
        return Err(corrupt());
    }
    document.body.clone().ok_or_else(corrupt)
}

/// Whether `failure` is `CYX_STO_CORRUPT`.
fn is_corrupt(failure: &Failure) -> bool {
    failure.code_text() == ErrorCode::STO_CORRUPT.as_str()
}

/// Adds `place` to `to_read`, unless it is there already.
fn note(to_read: &mut Vec<StepPlace>, place: StepPlace) {
    if !to_read.contains(&place) {
        to_read.push(place);
    }
}
