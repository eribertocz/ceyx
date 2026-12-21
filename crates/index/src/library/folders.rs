//! The folder tree and the grants of each folder, as the index holds them (STO-5.2).

use std::collections::BTreeMap;

use ceyx_contracts::document::{ContractName, Identifier};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{GrantsGrantsItem, StepBody, read_grants};
use ceyx_storage::claim::FoldedName;
use ceyx_storage::tree::{Folder, HeldTree, NameForm};
use ceyx_text::unique_name::UniqueName;

use super::body::{corrupt, read_body};

/// The folder tree and the grants of each folder that has some (STO-5.2).
#[derive(Clone, Debug, Default)]
pub struct FolderView {
    /// The tree, `None` before it is read.
    pub(super) tree: Option<HeldTree>,
    /// The grants of each folder, by `id`.
    pub(super) grants: BTreeMap<String, Vec<GrantsGrantsItem>>,
}

impl FolderView {
    /// The folder `id`, or `None` when the tree holds none.
    #[must_use]
    pub fn folder(&self, id: &Identifier) -> Option<&Folder> {
        self.tree.as_ref()?.folder(id)
    }

    /// The folder tree, `None` before it is read.
    #[must_use]
    pub const fn tree(&self) -> Option<&HeldTree> {
        self.tree.as_ref()
    }

    /// Every folder, in increasing byte order of `id`.
    pub fn folders(&self) -> impl Iterator<Item = &Folder> {
        self.tree.iter().flat_map(HeldTree::folders)
    }

    /// The grants of the folder `id`, in their order; none when it has no grants sequence.
    #[must_use]
    pub fn grants(&self, id: &Identifier) -> &[GrantsGrantsItem] {
        self.grants.get(id.as_str()).map_or(&[], Vec::as_slice)
    }

    /// The bytes the view takes, counted for the memory of the index.
    pub(super) fn bytes(&self) -> usize {
        let folders: usize = self
            .folders()
            .map(|folder| {
                std::mem::size_of::<Folder>()
                    + folder.id.as_str().len()
                    + folder.name.len()
                    + folder
                        .parent
                        .as_ref()
                        .map_or(0, |parent| parent.as_str().len())
            })
            .sum();
        let grants: usize = self
            .grants
            .iter()
            .map(|(id, grants)| {
                id.len()
                    + grants
                        .iter()
                        .map(|grant| grant.group.len() + std::mem::size_of::<GrantsGrantsItem>())
                        .sum::<usize>()
            })
            .sum();
        folders + grants
    }
}

/// The grants the state `body` of a grants sequence holds (CON-51).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the body is not a `ceyx.grants`.
pub(super) fn grants_of(body: &StepBody) -> Result<Vec<GrantsGrantsItem>, Failure> {
    let read = read_body(body, ContractName::Grants)?;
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
