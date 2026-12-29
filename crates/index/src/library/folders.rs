//! The folder tree and the grants of each folder, as the index holds them (STO-5.2).

use std::sync::{Arc, OnceLock};

use ceyx_contracts::document::{ContractName, Identifier};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{GrantsGrantsItem, read_grants};
use ceyx_storage::claim::FoldedName;
use ceyx_storage::tree::{Folder, HeldTree, NameForm};
use ceyx_text::unique_name::UniqueName;

use super::body::{StoredBody, corrupt, read_body};
use super::same_access::{FolderGrants, SameAccess};

/// The folder tree and the grants of each folder that has some (STO-5.2). A clone shares them:
/// it stays as it was when the index changes.
#[derive(Clone, Debug, Default)]
pub struct FolderView {
    /// The tree, `None` before it is read.
    tree: Option<Arc<HeldTree>>,
    /// The grants of each folder, by `id`.
    grants: Arc<FolderGrants>,
    /// Which folders have the same access in this tree with these grants, once it was asked.
    same_access: Arc<OnceLock<SameAccess>>,
}

impl FolderView {
    /// Holds `tree` in place of the tree held.
    pub(super) fn set_tree(&mut self, tree: Arc<HeldTree>) {
        self.tree = Some(tree);
        self.same_access = Arc::default();
    }

    /// Holds `grants` in place of the grants held.
    pub(super) fn set_grants(&mut self, grants: FolderGrants) {
        self.grants = Arc::new(grants);
        self.same_access = Arc::default();
    }

    /// Holds `grants` as those of `folder`, or none for `None`.
    pub(super) fn set_grants_of(
        &mut self,
        folder: &Identifier,
        grants: Option<Vec<GrantsGrantsItem>>,
    ) {
        let held = Arc::make_mut(&mut self.grants);
        match grants {
            Some(grants) => held.insert(folder.as_str().to_owned(), grants),
            None => held.remove(folder.as_str()),
        };
        self.same_access = Arc::default();
    }

    /// Which folders have the same access, worked out the first time.
    fn same_access(&self) -> &SameAccess {
        self.same_access.get_or_init(|| {
            let tree = self.tree.as_deref();
            tree.map(|tree| SameAccess::of(tree, &self.grants))
                .unwrap_or_default()
        })
    }

    /// The folder whose access the entries of `folder` have: the nearest one, itself or above it,
    /// that has grants of its own, or the one at the top (ROL-3.3); with its position among the
    /// [`FolderView::access_givers`] that give access. A folder in the trash bin has its
    /// own. `None` for a folder the tree does not hold.
    #[must_use]
    pub fn access_giver(&self, folder: &Identifier) -> Option<(usize, &Identifier)> {
        self.same_access().giver(folder)
    }

    /// How many folders give access.
    #[must_use]
    pub fn access_givers(&self) -> usize {
        self.same_access().count()
    }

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
                // The key of the map, and the folder behind its count of owners.
                map_bytes::<String, Arc<Folder>>(1)
                    + folder.id.as_str().len()
                    + 2 * size_of::<usize>()
                    + folder.memory_bytes()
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
        let same_access = self.same_access.get().map_or(0, SameAccess::bytes);
        folders + grants + same_access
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
    let (read, _) = read_body(body.step_body()?, ContractName::Grants)?;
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
