//! The folder tree and the grants of each folder, as the index holds them (STO-5.2).

use std::collections::BTreeMap;
use std::sync::Arc;

use ceyx_contracts::document::{ContractName, Identifier};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{GrantsGrantsItem, read_grants};
use ceyx_storage::claim::FoldedName;
use ceyx_storage::tree::{Folder, FolderKind, HeldTree, NameForm};
use ceyx_text::unique_name::UniqueName;

use super::body::{StoredBody, corrupt, read_body};

/// The folder tree and the grants of each folder that has some (STO-5.2). A clone shares them:
/// it stays as it was when the index changes.
#[derive(Clone, Debug, Default)]
pub struct FolderView {
    /// The tree, `None` before it is read.
    pub(super) tree: Option<Arc<HeldTree>>,
    /// The grants of each folder, by `id`.
    pub(super) grants: Arc<BTreeMap<String, Vec<GrantsGrantsItem>>>,
}

impl FolderView {
    /// The folder `id`, or `None` when the tree holds none.
    #[must_use]
    pub fn folder(&self, id: &Identifier) -> Option<&Folder> {
        self.tree.as_ref()?.folder(id)
    }

    /// The folder tree, `None` before it is read.
    #[must_use]
    pub fn tree(&self) -> Option<&HeldTree> {
        self.tree.as_deref()
    }

    /// Every folder, in increasing byte order of `id`.
    pub fn folders(&self) -> impl Iterator<Item = &Folder> {
        self.tree.iter().flat_map(|tree| tree.folders())
    }

    /// The grants of the folder `id`, in their order; none when it has no grants sequence.
    #[must_use]
    pub fn grants(&self, id: &Identifier) -> &[GrantsGrantsItem] {
        self.grants.get(id.as_str()).map_or(&[], Vec::as_slice)
    }

    /// The bytes the view takes, counted for the memory of the index (STO-12.22).
    pub(super) fn bytes(&self) -> usize {
        let folders: usize = self
            .folders()
            .map(|folder| {
                map_bytes::<String, Folder>(1)
                    + 2 * folder.id.as_str().len()
                    + folder.name.capacity()
                    + folder
                        .parent
                        .as_ref()
                        .map_or(0, |parent| parent.as_str().len())
                    + kind_bytes(&folder.kind)
                    + folder.trash.as_ref().map_or(0, |trash| {
                        trash.from.as_ref().map_or(0, |from| from.as_str().len())
                            + trash.with.as_ref().map_or(0, |with| with.as_str().len())
                            + trash.since.as_str().len()
                            + trash.until.as_str().len()
                            + trash.by.issuer.capacity()
                            + trash.by.subject.capacity()
                    })
            })
            .sum();
        let grants: usize = self
            .grants
            .iter()
            .map(|(id, grants)| {
                map_bytes::<String, Vec<GrantsGrantsItem>>(1)
                    + id.capacity()
                    + grants.capacity() * std::mem::size_of::<GrantsGrantsItem>()
                    + grants
                        .iter()
                        .map(|grant| grant.group.capacity())
                        .sum::<usize>()
            })
            .sum();
        folders + grants
    }
}

/// The bytes `kind` takes besides itself.
fn kind_bytes(kind: &FolderKind) -> usize {
    match kind {
        FolderKind::Shared => 0,
        FolderKind::Personal {
            owner,
            last_used_on,
        } => owner.issuer.capacity() + owner.subject.capacity() + last_used_on.as_str().len(),
    }
}

/// The bytes a sorted map of `entries` entries takes, with the room it keeps: a node has room
/// for 11 entries and is at least near half full, so an entry counts twice (STO-12.22).
pub(super) const fn map_bytes<K, V>(entries: usize) -> usize {
    2 * entries * std::mem::size_of::<(K, V)>()
}

/// The grants the state `body` of a grants sequence holds (CON-51).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the body is not a `ceyx.grants`.
pub(super) fn grants_of(body: &StoredBody) -> Result<Vec<GrantsGrantsItem>, Failure> {
    let read = read_body(&body.step_body()?, ContractName::Grants)?;
    Ok(read_grants(&read).map_err(|_| corrupt())?.grants)
}

/// The form of CNV-4.2 of the names of folders, given by the Text door, with which the tree is
/// checked when it is read (STO-3.13).
pub struct TextNameForm {
    /// The form of a name whose form would be empty, which no name of 1 or more code points has.
    empty: FoldedName,
}

impl TextNameForm {
    /// The form of the Text door.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when its constant form is empty, which it is not.
    pub fn new() -> Result<Self, Failure> {
        Ok(Self {
            empty: FoldedName::new("\u{0}").ok_or_else(Failure::internal)?,
        })
    }
}

impl NameForm for TextNameForm {
    fn form(&self, name: &str) -> FoldedName {
        FoldedName::new(UniqueName::of(name).as_str()).unwrap_or_else(|| self.empty.clone())
    }
}
