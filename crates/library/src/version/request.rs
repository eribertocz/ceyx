//! `publish` and `restore` as a caller asks them (CON-16.12, CON-62.2).

use ceyx_activity_log::record::RecordedAct;
use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::Identity;

/// An act on the versions of an entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VersionAct {
    /// `publish`: the draft becomes the version readers see.
    Publish {
        /// The identity of the draft the person saw.
        draft: Identity,
        /// The note, 1 to 500 characters.
        note: Option<String>,
    },
    /// `restore`: a version of the history becomes the draft.
    Restore {
        /// Its identity.
        version: Identity,
    },
}

impl VersionAct {
    /// The act of the activity log (CON-15.8).
    #[must_use]
    pub const fn recorded(&self) -> RecordedAct {
        match self {
            Self::Publish { .. } => RecordedAct::Publish,
            Self::Restore { .. } => RecordedAct::Restore,
        }
    }
}

/// An act on the versions of the entry `entry`, made on its state `on` (CON-16.9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionRequest {
    /// The entry.
    pub entry: Identifier,
    /// The state it is made on.
    pub on: Identity,
    /// The act.
    pub act: VersionAct,
}
