//! The library in the index, built from the feeds (STO-5.2, STO-5.3, STO-5.8).

use std::collections::BTreeMap;
use std::ops::Bound;
use std::sync::{Arc, Mutex, MutexGuard};

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Uuid;
use ceyx_storage::feed::{FeedRecord, Outcome};
use ceyx_storage::removal::SequenceState;
use ceyx_storage::sequence::{SequenceName, StepNumber, StepPlace};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::{KeptTree, NameForm, ReadFuture, Several};
use ceyx_telemetry::Metrics;

use super::aside::aside;
use super::body::{StoredBody, corrupt};
use super::entries::Entries;
use super::folders::{FolderView, grants_of, map_bytes};
use super::sequences::{
    ENTRIES_PREFIX, FOLDERS, IndexedKind, IndexedState, entry_sequence, grants_sequence,
};
use super::taken::{Taken, ToRead, read_place, state_body, taken_of};
use crate::follow::FeedSink;

/// What the index holds, behind its lock.
#[derive(Default)]
pub(super) struct Held {
    /// The entries, each with its last step and its state (CON-54.3).
    pub(super) entries: Entries,
    /// Every other sequence held, with its last step and the body of its state (CON-54.3).
    others: BTreeMap<SequenceName, IndexedState>,
    /// The folder tree and the grants.
    pub(super) folders: FolderView,
    /// The steps the feeds named, to read, in the order they were named.
    to_read: ToRead,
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
    /// What the server keeps of the folder tree, for the index and for the acts (STO-3.13).
    kept: KeptTree,
}

impl LibraryIndex {
    /// An index that holds nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// What the server keeps of the folder tree: the index reads the tree through it, and so does
    /// whoever acts on the tree of the same server (STO-3.13).
    #[must_use]
    pub const fn kept_tree(&self) -> &KeptTree {
        &self.kept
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
        let places = std::mem::take(&mut self.lock()?.to_read).places;
        let reads = places
            .iter()
            .map(|place| -> ReadFuture<'_, _> { Box::pin(read_place(store, place)) });
        let mut reads = Several::new(reads);
        let (mut taken, mut damaged) = (0, false);
        let mut tree = None;
        let mut failed = None;
        while let Some(read) = reads.next().await {
            match read.and_then(|read| self.hold(read)) {
                Ok(true) => tree = Some(taken),
                Ok(false) => {}
                Err(failure) if is_corrupt(&failure) => damaged = true,
                Err(failure) => {
                    failed = Some(failure);
                    break;
                }
            }
            taken += 1;
        }
        drop(reads);
        // The tree is read whole, so once is enough for every step of it that was named.
        let mut again = places.get(taken..).unwrap_or_default().to_vec();
        if let Some(named) = tree {
            match self.take_tree(store, forms).await {
                Ok(()) => {}
                Err(failure) if is_corrupt(&failure) => damaged = true,
                Err(failure) => {
                    again.extend(places.get(named).cloned());
                    failed = failed.or(Some(failure));
                }
            }
        }
        if let Some(failure) = failed {
            let mut held = self.lock()?;
            let later = std::mem::take(&mut held.to_read).places;
            again
                .into_iter()
                .chain(later)
                .for_each(|place| held.to_read.add(place));
            return Err(failure);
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
        if self.hold(Taken::of(read)?)? {
            self.take_tree(store, forms).await?;
        }
        Ok(())
    }

    /// Keeps what a sequence read from storage gives, unless the index knows as late a step of
    /// it (STO-5.8). Answers whether it is the folder tree, which is left to be read.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the state is damaged: the state held before stays.
    /// [`Failure::internal`] when the lock is broken.
    pub(super) fn hold(&self, taken: Taken) -> Result<bool, Failure> {
        if matches!(taken, Taken::Tree) {
            return Ok(true);
        }
        self.lock()?.hold(taken).map(|()| false)
    }

    /// Reads the folder tree, with the parts that changed since the last time, and keeps it, with
    /// the body of its state (STO-3.13).
    pub(super) async fn take_tree(
        &self,
        store: &dyn ObjectStore,
        forms: &dyn NameForm,
    ) -> Result<(), Failure> {
        let tree = self.kept.read(store, forms).await?;
        let mut held = self.lock()?;
        let sequence = SequenceName::new(FOLDERS)?;
        match (tree.last(), tree.state()) {
            (Some(last), Some(state)) => {
                let body = StoredBody::of(state_body(state)?)?;
                held.others.insert(
                    sequence,
                    IndexedState {
                        number: last.number(),
                        body,
                    },
                );
            }
            _ => {
                held.others.remove(&sequence);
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
        let held = self.lock()?;
        let mut states = Vec::new();
        // `entries/` comes before every other name in byte order (STO-2.3).
        for entry in held.entries.every() {
            states.push((entry_sequence(&entry.head.id)?, entry.state()));
        }
        let others = held.others.iter();
        states.extend(others.map(|(name, state)| (name.clone(), state.clone())));
        Ok(states)
    }

    /// The names of the sequences held after `after`, or from the first, in increasing byte order,
    /// `most` of them at most: those of [`LibraryIndex::states`], a page at a time.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    pub fn names_after(
        &self,
        after: Option<&SequenceName>,
        most: usize,
    ) -> Result<Vec<SequenceName>, Failure> {
        let held = self.lock()?;
        // `entries/` comes before every other name in byte order (STO-2.3).
        let entry = after.map(|name| name.as_str().strip_prefix(ENTRIES_PREFIX));
        let mut names = match entry {
            Some(None) => Vec::new(),
            entry => held
                .entries
                .ids_after(entry.flatten())
                .take(most)
                .map(|id| SequenceName::new(&format!("{ENTRIES_PREFIX}{id}")))
                .collect::<Result<Vec<_>, _>>()?,
        };
        let left = most - names.len();
        let from = after.map_or(Bound::Unbounded, Bound::Excluded);
        let others = held.others.range((from, Bound::Unbounded));
        names.extend(others.take(left).map(|(name, _)| name.clone()));
        Ok(names)
    }

    /// The last step known of `sequence` and the body of its state, `None` when the index does
    /// not hold it.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    pub fn state_of(&self, sequence: &SequenceName) -> Result<Option<IndexedState>, Failure> {
        let held = self.lock()?;
        Ok(match IndexedKind::of(sequence) {
            Some(IndexedKind::Entry(id)) => {
                held.entries.get(id.as_str()).map(|entry| entry.state())
            }
            _ => held.others.get(sequence).cloned(),
        })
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
        let mut parts = Vec::with_capacity(states.len() / READ_AT_ONCE + 1);
        let mut states = states.into_iter();
        while states.len() > 0 {
            parts.push(states.by_ref().take(READ_AT_ONCE).collect::<Vec<_>>());
        }
        let reads = parts.into_iter().map(|part| -> ReadFuture<'_, _> {
            Box::pin(aside(move || part.into_iter().map(taken_of).collect()))
        });
        let mut reads = Several::new(reads);
        let mut loaded = Held::default();
        let mut tree = false;
        while let Some(part) = reads.next().await {
            let part: Vec<Taken> = part?;
            for taken in part {
                if matches!(taken, Taken::Tree) {
                    tree = true;
                } else {
                    loaded.hold(taken)?;
                }
            }
        }
        *self.lock()? = loaded;
        if tree {
            self.take_tree(store, forms).await?;
        }
        Ok(())
    }

    /// The bytes the index takes in memory, as `ceyx_index_memory_bytes` counts them: the sizes
    /// of the structures it holds, with the room they keep (STO-12.22).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    pub fn memory_bytes(&self) -> Result<u64, Failure> {
        let held = self.lock()?;
        let others: usize = held
            .others
            .iter()
            .map(|(name, state)| {
                map_bytes::<SequenceName, IndexedState>(1)
                    + name.as_str().len()
                    + state.body.bytes()
            })
            .sum();
        let total =
            held.entries.bytes() + others + held.folders.bytes() + self.kept.list_bytes()?;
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
    /// The last step the index knows of the sequence of `kind`.
    fn known(&self, kind: &IndexedKind) -> Result<Option<StepNumber>, Failure> {
        Ok(match kind {
            IndexedKind::Entry(id) => self.entries.get(id.as_str()).map(|entry| entry.last_step),
            IndexedKind::Grants(folder) => self
                .others
                .get(&grants_sequence(folder)?)
                .map(|state| state.number),
            IndexedKind::Folders => None,
        })
    }

    /// Keeps `taken`, unless the index knows as late a step of its sequence (STO-5.8): a step
    /// never changes, so the state of the same step is the one held.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the body is damaged: the state held before stays.
    fn hold(&mut self, taken: Taken) -> Result<(), Failure> {
        match taken {
            Taken::Entry(entry) => {
                let known = self.entries.get(entry.id().as_str());
                if known.is_none_or(|known| known.last_step < entry.last_step()) {
                    self.entries.keep(*entry)?;
                }
            }
            Taken::Grants(folder, state) => {
                let sequence = grants_sequence(&folder)?;
                let known = self.others.get(&sequence);
                if known.is_none_or(|known| known.number < state.number) {
                    let grants = grants_of(&state.body)?;
                    Arc::make_mut(&mut self.folders.grants)
                        .insert(folder.as_str().to_owned(), grants);
                    self.others.insert(sequence, state);
                }
            }
            Taken::Dropped(kind, number) => {
                if self.known(&kind)?.is_some_and(|known| known <= number) {
                    self.drop_sequence(&kind)?;
                }
            }
            Taken::Tree | Taken::Nothing => {}
        }
        Ok(())
    }

    /// Drops the sequence of `kind` and what it gave the index.
    fn drop_sequence(&mut self, kind: &IndexedKind) -> Result<(), Failure> {
        match kind {
            IndexedKind::Entry(id) => self.entries.drop_entry(id)?,
            IndexedKind::Grants(folder) => {
                Arc::make_mut(&mut self.folders.grants).remove(folder.as_str());
                self.others.remove(&grants_sequence(folder)?);
            }
            IndexedKind::Folders => {}
        }
        Ok(())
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
                held.to_read.add(StepPlace {
                    sequence: sequence.clone(),
                    number: *number,
                });
            }
        }
    }

    fn settled(&self, place: &StepPlace) {
        if IndexedKind::of(&place.sequence).is_some()
            && let Ok(mut held) = self.held.lock()
        {
            held.to_read.add(place.clone());
        }
    }
}

/// How many states are read together on a thread of their own while the index is loaded.
const READ_AT_ONCE: usize = 256;

/// Whether `failure` is `CYX_STO_CORRUPT`.
pub(super) fn is_corrupt(failure: &Failure) -> bool {
    failure.code_text() == ErrorCode::STO_CORRUPT.as_str()
}
