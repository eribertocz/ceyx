//! The acts on an existing entry as a caller asks them (CON-16.12, CON-62.2).

use ceyx_activity_log::record::RecordedAct;
use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::Identity;
use ceyx_roles::Action;

/// An act of CON-16.12 that 0.3.0 does, besides the state it is made on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryChange {
    /// `rename`: a new name and description (absent: none).
    Rename {
        /// The name, 1 to 200 characters.
        name: String,
        /// The description, at most 2 000 characters.
        description: Option<String>,
    },
    /// `set_tags`: the tags, replaced whole.
    SetTags {
        /// At most 20 tags of 1 to 50 characters.
        tags: Vec<String>,
    },
    /// `move`: into another folder.
    Move {
        /// The folder reached.
        folder: Identifier,
    },
    /// `delete`: to the trash bin.
    Delete,
    /// `recover`: out of the trash bin.
    Recover,
    /// `endorse`.
    Endorse,
    /// `remove_endorsement`.
    RemoveEndorsement,
}

impl EntryChange {
    /// The action of ROL-2.5 the act needs on the entry (CON-16.12, CON-15.8).
    #[must_use]
    pub const fn action(&self) -> Action {
        match self {
            Self::Rename { .. } | Self::SetTags { .. } | Self::Move { .. } => Action::Organize,
            Self::Delete | Self::Recover => Action::Delete,
            Self::Endorse | Self::RemoveEndorsement => Action::Endorse,
        }
    }

    /// The act of the activity log (CON-15.8).
    #[must_use]
    pub const fn recorded(&self) -> RecordedAct {
        match self {
            Self::Rename { .. } => RecordedAct::Rename,
            Self::SetTags { .. } => RecordedAct::SetTags,
            Self::Move { .. } => RecordedAct::Move,
            Self::Delete => RecordedAct::Delete,
            Self::Recover => RecordedAct::Recover,
            Self::Endorse => RecordedAct::Endorse,
            Self::RemoveEndorsement => RecordedAct::RemoveEndorsement,
        }
    }

    /// Whether a program may never ask it (CON-16.20, ROL-2.3). A move is refused to a program
    /// only into a shared folder, which the act checks.
    #[must_use]
    pub const fn person_only(&self) -> bool {
        matches!(self, Self::Delete | Self::Recover | Self::Endorse)
    }
}

/// An act on the entry `entry`, made on its state `on` (CON-16.9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryRequest {
    /// The entry.
    pub entry: Identifier,
    /// The state it is made on.
    pub on: Identity,
    /// The act.
    pub change: EntryChange,
}
