//! A sequence read from storage or from a snapshot on its way into the index (STO-5.8,
//! CON-54.4): read and checked apart from what the index holds, so that many are read at once.

use std::collections::BTreeSet;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::StepKind;
use ceyx_storage::removal::{SequenceState, read_sequence_after};
use ceyx_storage::sequence::{SequenceName, Step, StepNumber, StepPlace, StepRead, read_step};
use ceyx_storage::store::ObjectStore;

use super::aside::aside;
use super::body::{StoredBody, corrupt};
use super::entries::ReadEntry;
use super::sequences::{FOLDERS, IndexedKind, IndexedState};

/// The steps the feeds named, to read, in the order they were named, each once.
#[derive(Default)]
pub(super) struct ToRead {
    /// The steps, in order.
    pub(super) places: Vec<StepPlace>,
    /// The same steps.
    named: BTreeSet<(SequenceName, u64)>,
}

impl ToRead {
    /// Adds `place`, unless it is there already.
    pub(super) fn add(&mut self, place: StepPlace) {
        if self
            .named
            .insert((place.sequence.clone(), place.number.get()))
        {
            self.places.push(place);
        }
    }
}

/// A sequence read from storage, on its way into the index.
pub(super) enum Taken {
    /// An entry, read from its state.
    Entry(Box<ReadEntry>),
    /// The grants of a folder.
    Grants(Identifier, IndexedState),
    /// The folder tree, which is read whole apart (STO-3.13).
    Tree,
    /// A sequence without a state, or gone (CON-61.3).
    Dropped(IndexedKind, StepNumber),
    /// A sequence the library does not index, or one with no step.
    Nothing,
}

impl Taken {
    /// What `state` of the sequence of `kind` gives.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the body is damaged, or an entry's `id` is not its sequence's
    /// (CON-48.2).
    pub(super) fn of_state(kind: IndexedKind, state: IndexedState) -> Result<Self, Failure> {
        Ok(match kind {
            IndexedKind::Entry(id) => {
                let entry = ReadEntry::of(&state)?;
                if *entry.id() != id {
                    return Err(corrupt());
                }
                Self::Entry(Box::new(entry))
            }
            IndexedKind::Grants(folder) => Self::Grants(folder, state),
            IndexedKind::Folders => Self::Tree,
        })
    }

    /// What `read`, a sequence read from storage, gives.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when its state is damaged.
    pub(super) fn of(read: SequenceState) -> Result<Self, Failure> {
        let (last, state) = match read {
            SequenceState::Gone { last, .. } => (last, None),
            SequenceState::Open { last: None, .. } => return Ok(Self::Nothing),
            SequenceState::Open {
                last: Some(last),
                state,
            } => (last, state),
        };
        let Some(kind) = IndexedKind::of(last.sequence()) else {
            return Ok(Self::Nothing);
        };
        if kind == IndexedKind::Folders {
            return Ok(Self::Tree);
        }
        let number = last.number();
        match state {
            Some(state) => {
                let body = StoredBody::of(state_body(&state)?)?;
                Self::of_state(kind, IndexedState { number, body })
            }
            None => Ok(Self::Dropped(kind, number)),
        }
    }
}

/// What a sequence of a snapshot gives the library.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when its state is damaged.
pub(super) fn taken_of((sequence, state): (SequenceName, IndexedState)) -> Result<Taken, Failure> {
    IndexedKind::of(&sequence).map_or(Ok(Taken::Nothing), |kind| Taken::of_state(kind, state))
}

/// What the sequence of `place`, read from its step on, gives; nothing when the step is absent.
/// The folder tree is not read here: it is read whole, once (STO-3.13).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged; otherwise the failure of storage.
pub(super) async fn read_place(
    store: &dyn ObjectStore,
    place: &StepPlace,
) -> Result<Taken, Failure> {
    match read_step(store, &place.sequence, place.number).await? {
        StepRead::Found(_) if place.sequence.as_str() == FOLDERS => Ok(Taken::Tree),
        StepRead::Found(step) => {
            let read = read_sequence_after(store, step).await?;
            aside(move || Taken::of(read)).await
        }
        StepRead::Absent => Ok(Taken::Nothing),
    }
}

/// The body of the state step `state`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is not a `state` with a body.
pub(super) fn state_body(state: &Step) -> Result<ceyx_contracts::generated::StepBody, Failure> {
    let document = state.document();
    if document.kind != StepKind::State {
        return Err(corrupt());
    }
    document.body.clone().ok_or_else(corrupt)
}
