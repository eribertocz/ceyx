//! The sequences the library in the index holds (STO-5.2, CON-54.3), and what it keeps of each:
//! the last step it knows and the body of its state.

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::StepBody;
use ceyx_storage::sequence::{SequenceName, StepNumber};

use super::body::StoredBody;

/// The prefix of the sequences of entries (STO-2.3).
pub(super) const ENTRIES_PREFIX: &str = "entries/";

/// The prefix of the sequences of the grants of a folder (STO-2.3).
pub(super) const GRANTS_PREFIX: &str = "grants/";

/// The sequence of the folder tree (STO-2.3).
pub(super) const FOLDERS: &str = "folders";

/// What a sequence the library indexes is of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum IndexedKind {
    /// `entries/<id>`: an entry.
    Entry(Identifier),
    /// `grants/<id>`: the grants of a folder.
    Grants(Identifier),
    /// `folders`: the folder tree.
    Folders,
}

impl IndexedKind {
    /// What `sequence` is of, or `None` when the library does not index it.
    pub(super) fn of(sequence: &SequenceName) -> Option<Self> {
        let name = sequence.as_str();
        if name == FOLDERS {
            return Some(Self::Folders);
        }
        if let Some(id) = name.strip_prefix(ENTRIES_PREFIX) {
            return Identifier::parse(id).map(Self::Entry);
        }
        name.strip_prefix(GRANTS_PREFIX)
            .and_then(Identifier::parse)
            .map(Self::Grants)
    }
}

/// The sequence `entries/<id>` of the entry `id`.
pub(super) fn entry_sequence(id: &Identifier) -> Result<SequenceName, Failure> {
    SequenceName::new(&format!("{ENTRIES_PREFIX}{}", id.as_str()))
}

/// The sequence `grants/<id>` of the folder `id`.
pub(super) fn grants_sequence(id: &Identifier) -> Result<SequenceName, Failure> {
    SequenceName::new(&format!("{GRANTS_PREFIX}{}", id.as_str()))
}

/// What the index keeps of a sequence it holds (CON-54.3): the last step it knows and the body
/// of its state, whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexedState {
    /// The last step of the sequence the index knows.
    pub number: StepNumber,
    /// The body of its state (STO-3.2), whole.
    pub body: StoredBody,
}

/// The state of an entry the index answers with (CON-48.1): its last step and its body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnsweredState {
    /// The last step of its sequence the index knows.
    pub number: StepNumber,
    /// The body of its state (STO-3.2), as the step holds it.
    pub body: StepBody,
}
