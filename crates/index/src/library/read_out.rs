//! The library read out of the index, whole or a page at a time, as a snapshot holds it (CON-54.3).

use std::ops::Bound;

use ceyx_contracts::error::Failure;
use ceyx_storage::sequence::SequenceName;

use super::index::LibraryIndex;
use super::sequences::{ENTRIES_PREFIX, IndexedKind, IndexedState, entry_sequence};

impl LibraryIndex {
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
}
