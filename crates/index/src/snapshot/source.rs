//! The index as a snapshot reads it out (CON-54.3): the names of its sequences a page at a time,
//! then each sequence by its name, so that the index is held for no more than a page, whatever
//! its size, and a person who asks it meanwhile is answered (STO-5.5).

use ceyx_contracts::error::Failure;
use ceyx_storage::sequence::{SequenceName, StepPlace};

use super::content::{Positions, SnapshotSequence};
use crate::library::LibraryIndex;

/// What a snapshot is taken of. It may change while it is read out: what it held is then given
/// again by the feeds after the positions, which a server that loads the snapshot reads
/// (STO-5.8).
pub trait SnapshotSource: Send + Sync {
    /// The positions the index reflected before it was read out.
    fn positions(&self) -> &Positions;

    /// The names of the sequences held after `after`, or from the first, in increasing byte
    /// order: `most` of them at most, and none after the last.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of the index is broken.
    fn names_after(
        &self,
        after: Option<&SequenceName>,
        most: usize,
    ) -> Result<Vec<SequenceName>, Failure>;

    /// The sequence `name` as the index holds it now, or `None` when it no longer does.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of the index is broken.
    fn sequence(&self, name: &SequenceName) -> Result<Option<SnapshotSequence>, Failure>;
}

/// The index of a server as a snapshot holds it (CON-54.3): every sequence `library` holds, with
/// the body of its state, and the live `sessions`, each with the last step the index knows.
pub struct IndexToSnapshot<'a> {
    /// The library in the index.
    library: &'a LibraryIndex,
    /// The live sessions, in increasing byte order of name.
    sessions: Vec<StepPlace>,
    /// The positions the index reflects.
    pub positions: Positions,
}

impl<'a> IndexToSnapshot<'a> {
    /// The index of `library` with the live `sessions`, in any order, at `positions`.
    #[must_use]
    pub fn new(
        library: &'a LibraryIndex,
        mut sessions: Vec<StepPlace>,
        positions: Positions,
    ) -> Self {
        sessions.sort_unstable_by(|left, right| left.sequence.cmp(&right.sequence));
        Self {
            library,
            sessions,
            positions,
        }
    }
}

impl SnapshotSource for IndexToSnapshot<'_> {
    fn positions(&self) -> &Positions {
        &self.positions
    }

    fn names_after(
        &self,
        after: Option<&SequenceName>,
        most: usize,
    ) -> Result<Vec<SequenceName>, Failure> {
        // `sessions/` comes after every name of the library in byte order (STO-2.3).
        let mut names = self.library.names_after(after, most)?;
        let first = after.map_or(0, |after| {
            self.sessions
                .partition_point(|place| place.sequence <= *after)
        });
        let left = most.saturating_sub(names.len());
        let sessions = self.sessions.iter().skip(first).take(left);
        names.extend(sessions.map(|place| place.sequence.clone()));
        Ok(names)
    }

    fn sequence(&self, name: &SequenceName) -> Result<Option<SnapshotSequence>, Failure> {
        let session = self
            .sessions
            .binary_search_by(|place| place.sequence.cmp(name));
        if let Some(place) = session.ok().and_then(|found| self.sessions.get(found)) {
            return Ok(Some(SnapshotSequence {
                sequence: place.sequence.clone(),
                number: place.number,
                body: None,
            }));
        }
        let state = self.library.state_of(name)?;
        Ok(state.map(|state| SnapshotSequence {
            sequence: name.clone(),
            number: state.number,
            body: Some(state.body),
        }))
    }
}
