//! A server's index at its start (STO-5.5, STO-5.16, CON-54.4): from the last snapshot it can
//! verify, or built from storage without one; not ready until it is loaded.

use std::sync::{Mutex, MutexGuard};

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_storage::sequence::{ContentName, StepPlace};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::NameForm;

use super::content::{IndexContent, Positions, SESSIONS_PREFIX, SnapshotSequence};
use super::read::read_snapshot_content;
use crate::library::{IndexedState, LibraryIndex};

/// Where the index of a server is at its start (STO-5.16, ADM-6.1): the server is not ready
/// until it is [`Readiness::Ready`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Readiness {
    /// Loading the last snapshot and the feeds after it.
    LoadingSnapshot,
    /// Building the index from storage, with no snapshot it can verify: Health says
    /// "rebuilding the index" (STO-5.16).
    RebuildingIndex,
    /// Loaded: the server may report ready.
    Ready,
}

/// What a snapshot gave a server that loaded it (CON-54.4): the positions after which it reads
/// the registry and the feeds, holding each unsettled announcement as just read, and the live
/// sessions, each to be read from its sealed step (CON-54.3, STO-7.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedSnapshot {
    /// The positions the snapshot reflects.
    pub positions: Positions,
    /// Each session of the snapshot, by its sequence and the last step the index knew.
    pub sessions: Vec<StepPlace>,
}

/// How the index of a server started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Started {
    /// From a snapshot it verified.
    FromSnapshot(LoadedSnapshot),
    /// Without one: built from storage (STO-5.16). The feeds are read from the ends noted
    /// before.
    WithoutSnapshot,
}

/// The start of a server's index, and where it is (STO-5.16).
pub struct IndexStart(Mutex<Readiness>);

impl Default for IndexStart {
    fn default() -> Self {
        Self(Mutex::new(Readiness::LoadingSnapshot))
    }
}

impl IndexStart {
    /// A start not yet made: loading.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Where the index is.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    pub fn readiness(&self) -> Result<Readiness, Failure> {
        Ok(*self.lock()?)
    }

    /// Notes that the feeds after the start were read: the index is loaded (STO-5.16).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    pub fn loaded(&self) -> Result<(), Failure> {
        *self.lock()? = Readiness::Ready;
        Ok(())
    }

    /// Starts `library` from the snapshot `snapshot`, the one the last step of
    /// `work/snapshots` names, when it can be verified (CON-54.4); otherwise, or with none,
    /// builds it from storage (STO-5.16). The index stays not ready until [`Self::loaded`].
    ///
    /// # Errors
    ///
    /// The failure of storage; `CYX_STO_CORRUPT` when storage is damaged while the index is
    /// built without a snapshot; [`Failure::internal`] when the lock is broken.
    pub async fn start(
        &self,
        store: &dyn ObjectStore,
        forms: &dyn NameForm,
        library: &LibraryIndex,
        snapshot: Option<&ContentName>,
    ) -> Result<Started, Failure> {
        *self.lock()? = Readiness::LoadingSnapshot;
        if let Some(name) = snapshot {
            match load_snapshot(store, forms, library, name).await {
                Ok(loaded) => return Ok(Started::FromSnapshot(loaded)),
                Err(failure) if failure.code_text() != ErrorCode::STO_CORRUPT.as_str() => {
                    return Err(failure);
                }
                Err(_) => {}
            }
        }
        *self.lock()? = Readiness::RebuildingIndex;
        library.rebuild(store, forms).await?;
        Ok(Started::WithoutSnapshot)
    }

    /// Where the index is, locked.
    fn lock(&self) -> Result<MutexGuard<'_, Readiness>, Failure> {
        self.0.lock().map_err(|_| Failure::internal())
    }
}

/// Reads the snapshot `name` and holds its sequences in `library` (CON-54.4).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the snapshot, a part or a body is damaged; otherwise the failure of
/// storage.
pub async fn load_snapshot(
    store: &dyn ObjectStore,
    forms: &dyn NameForm,
    library: &LibraryIndex,
    name: &ContentName,
) -> Result<LoadedSnapshot, Failure> {
    let content = read_snapshot_content(store, name).await?;
    let mut states = Vec::new();
    let mut sessions = Vec::new();
    for sequence in content.sequences {
        match sequence.body {
            Some(body) => states.push((
                sequence.sequence,
                IndexedState {
                    number: sequence.number,
                    body,
                },
            )),
            None if sequence.sequence.as_str().starts_with(SESSIONS_PREFIX) => {
                sessions.push(StepPlace {
                    sequence: sequence.sequence,
                    number: sequence.number,
                });
            }
            None => {}
        }
    }
    library.load(store, forms, states).await?;
    Ok(LoadedSnapshot {
        positions: content.positions,
        sessions,
    })
}

/// The index as a snapshot holds it (CON-54.3): every sequence `library` holds, with the body of
/// its state, and the live `sessions`, each with the last step the index knows, at `positions`.
///
/// # Errors
///
/// [`Failure::internal`] when the lock of the library is broken.
pub fn index_content(
    library: &LibraryIndex,
    sessions: &[StepPlace],
    positions: Positions,
) -> Result<IndexContent, Failure> {
    let mut sequences: Vec<SnapshotSequence> = library
        .states()?
        .into_iter()
        .map(|(sequence, state)| SnapshotSequence {
            sequence,
            number: state.number,
            body: Some(state.body),
        })
        .collect();
    sequences.extend(sessions.iter().map(|place| SnapshotSequence {
        sequence: place.sequence.clone(),
        number: place.number,
        body: None,
    }));
    Ok(IndexContent {
        positions,
        sequences,
    })
}
