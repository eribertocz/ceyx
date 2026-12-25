//! The folder tree as a server read it: the state its acts are made on (STO-3.13).

use std::collections::BTreeMap;
use std::sync::Arc;

use ceyx_contracts::document::Identifier;

use super::folder::Folder;
use crate::sequence::{ContentName, Step};

/// The folder tree as read or written: the last step of `folders`, its folders and the content
/// names of its parts (CON-49, CON-50).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldTree {
    /// The last step of `folders`, `None` before the first.
    pub(super) last: Option<Step>,
    /// The step that holds the tree: the last one that is not void (STO-3.2).
    pub(super) state: Option<Step>,
    /// The folders, by `id`, in increasing byte order of `id`, shared with the parts kept.
    pub(super) folders: BTreeMap<String, Arc<Folder>>,
    /// The content name of the part of each bucket that has a folder.
    pub(super) parts: BTreeMap<u8, ContentName>,
}

impl HeldTree {
    /// The last step of `folders`, `None` before the first: the state an act is made on.
    #[must_use]
    pub const fn last(&self) -> Option<&Step> {
        self.last.as_ref()
    }

    /// The step that holds the tree: the last one that is not void, whose body has the identity
    /// the record of an act on folders names (STO-3.2, CON-15.4). `None` before the first.
    #[must_use]
    pub const fn state(&self) -> Option<&Step> {
        self.state.as_ref()
    }

    /// The folder `id`, or `None`.
    #[must_use]
    pub fn folder(&self, id: &Identifier) -> Option<&Folder> {
        self.folders.get(id.as_str()).map(Arc::as_ref)
    }

    /// Every folder, in increasing byte order of `id`.
    pub fn folders(&self) -> impl Iterator<Item = &Folder> {
        self.folders.values().map(Arc::as_ref)
    }

    /// The content name of the part of `bucket`, or `None` when no folder is in it.
    #[must_use]
    pub fn part(&self, bucket: u8) -> Option<&ContentName> {
        self.parts.get(&bucket)
    }
}
