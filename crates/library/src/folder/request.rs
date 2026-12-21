//! The acts on the structure of folders as a caller asks them (CON-17.10), and who asks.

use ceyx_activity_log::record::Door;
use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::{Identity, Uuid};
use ceyx_roles::Role;
use ceyx_storage::tree::FolderOwner;

use super::read::Viewer;

/// Who asks an act: the person and their session, the door it came through and the request
/// (CON-15.7).
#[derive(Clone, Debug)]
pub struct Requester<'a> {
    /// The person and their session.
    pub viewer: Viewer<'a>,
    /// The door.
    pub door: Door,
    /// The request, to find its technical detail (ERR-6.1).
    pub request_id: Uuid,
}

/// The new owner of a reassigned personal folder (ROL-10.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewOwner {
    /// The person.
    pub owner: FolderOwner,
    /// Their name in `ceyx.person`, if any (ROL-10.2).
    pub name: Option<String>,
    /// Their role, which must have `personal_folder`.
    pub role: Role,
}

/// Whether a folder to delete holds entries, as the caller's index says (CON-17.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeldEntries {
    /// It holds no entry.
    None,
    /// It holds at least one entry.
    Some,
}

/// An act on the structure of folders (CON-17.10). Every act but `create_folder` names the
/// state of the folder it is made on (`on`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeRequest {
    /// `create_folder`: a shared folder named `name` in `parent`, at the top when `None`.
    Create {
        /// The folder it is created in.
        parent: Option<Identifier>,
        /// Its name, 1 to 200 characters.
        name: String,
    },
    /// `rename_folder`.
    Rename {
        /// The folder.
        folder: Identifier,
        /// The state it is made on.
        on: Identity,
        /// The new name.
        name: String,
    },
    /// `move_folder`: into `parent`, to the top when `None`.
    Move {
        /// The folder.
        folder: Identifier,
        /// The state it is made on.
        on: Identity,
        /// The new parent.
        parent: Option<Identifier>,
    },
    /// `delete_folder` of an empty folder (CON-17.7).
    Delete {
        /// The folder.
        folder: Identifier,
        /// The state it is made on.
        on: Identity,
        /// Whether it holds entries.
        entries: HeldEntries,
    },
    /// `reassign_personal_folder` (ROL-10.5).
    Reassign {
        /// The personal folder.
        folder: Identifier,
        /// The state it is made on.
        on: Identity,
        /// The new owner.
        to: NewOwner,
    },
}

impl TreeRequest {
    /// The folder the act is made on; `None` for `create_folder`.
    #[must_use]
    pub const fn folder(&self) -> Option<&Identifier> {
        match self {
            Self::Create { .. } => None,
            Self::Rename { folder, .. }
            | Self::Move { folder, .. }
            | Self::Delete { folder, .. }
            | Self::Reassign { folder, .. } => Some(folder),
        }
    }

    /// The state the act is made on; `None` for `create_folder`.
    #[must_use]
    pub const fn on(&self) -> Option<&Identity> {
        match self {
            Self::Create { .. } => None,
            Self::Rename { on, .. }
            | Self::Move { on, .. }
            | Self::Delete { on, .. }
            | Self::Reassign { on, .. } => Some(on),
        }
    }
}
