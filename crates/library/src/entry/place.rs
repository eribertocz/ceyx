//! Where an entry is: in a folder, or in the trash bin with the folder it left, and the `may`
//! of the session there (ROL-9.1, ROL-9.2, ROL-9.5).

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_roles::{Actions, Asker, Effective, Grant, Item, Left, Person, Place, RoleGrants, may};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::{Folder, FolderKind, HeldTree};

use crate::folder::{FolderPlace, read_place};
use crate::trash::EntryTrash;

/// The folder an entry in the trash bin left (ROL-9.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeftFolder {
    /// A shared folder out of the trash bin, with its access.
    Shared(Effective),
    /// A personal folder out of the trash bin, or a folder inside one, with its owner.
    Personal(Person),
    /// A folder that no longer exists, or is in the trash bin itself.
    Gone,
}

/// Where an entry is (ROL-9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryPlace {
    /// In a folder out of the trash bin.
    Folder(FolderPlace),
    /// In the trash bin.
    Trash {
        /// Where it is in the trash bin.
        trash: EntryTrash,
        /// The folder it left.
        left: LeftFolder,
    },
    /// In no folder the tree holds: seen by nobody.
    Nowhere,
}

/// Who deleted an item in the trash bin, which no stored document holds yet: a person no
/// session has, so that only an administrator holds `delete` there when the folder it left is
/// gone (ROL-9.5).
fn unknown_deleter() -> Person {
    Person {
        issuer: String::new(),
        subject: String::new(),
    }
}

impl EntryPlace {
    /// The `may` of the entry here for `asker` (ROL-9): empty when the entry is not seen.
    #[must_use]
    pub fn may(&self, asker: &Asker<'_>, roles: &RoleGrants) -> Actions {
        match self {
            Self::Folder(place) => place.may(asker, Item::Entry, roles),
            Self::Trash { left, .. } => {
                let deleted_by = unknown_deleter();
                let left = match left {
                    LeftFolder::Shared(effective) => Left::Shared(effective),
                    LeftFolder::Personal(owner) => Left::Personal(owner),
                    LeftFolder::Gone => Left::Gone,
                };
                may(
                    asker,
                    Item::Entry,
                    Place::Trash {
                        left,
                        deleted_by: &deleted_by,
                    },
                )
            }
            Self::Nowhere => Actions::default(),
        }
    }

    /// Where the entry is in the trash bin, `None` out of it.
    #[must_use]
    pub const fn trash(&self) -> Option<&EntryTrash> {
        match self {
            Self::Trash { trash, .. } => Some(trash),
            Self::Folder(_) | Self::Nowhere => None,
        }
    }
}

/// The folder `id` and the folders above it, the folder first, through `folder_of`; `None`
/// when one is missing or the parents loop.
fn chain<'a>(
    id: &Identifier,
    folder_of: &dyn Fn(&Identifier) -> Option<&'a Folder>,
    most: usize,
) -> Option<Vec<&'a Folder>> {
    let mut chain = vec![folder_of(id)?];
    while let Some(parent) = chain.last().and_then(|folder| folder.parent.as_ref()) {
        if chain.len() > most {
            return None;
        }
        chain.push(folder_of(parent)?);
    }
    Some(chain)
}

/// Where the folder `id` is, from the folders `folder_of` gives and the grants `grants_of`
/// gives: what the index holds, for a list (STO-5.4). `None` when it is not in the tree.
#[must_use]
pub fn place_in<'a>(
    id: &Identifier,
    folder_of: &dyn Fn(&Identifier) -> Option<&'a Folder>,
    grants_of: &dyn Fn(&Identifier) -> Vec<Grant>,
    most: usize,
) -> Option<FolderPlace> {
    let chain = chain(id, folder_of, most)?;
    if let Some(Folder {
        kind: FolderKind::Personal { owner, .. },
        ..
    }) = chain.last()
    {
        let owner = crate::folder::person_of(owner);
        return Some(if chain.len() == 1 {
            FolderPlace::Personal(owner)
        } else {
            FolderPlace::InsidePersonal(owner)
        });
    }
    Some(FolderPlace::Shared(
        chain
            .iter()
            .map(|folder| (folder.id.clone(), grants_of(&folder.id)))
            .collect(),
    ))
}

/// The folder an entry in the trash bin left, from its place `place`: gone when it is `None`.
#[must_use]
pub fn left_of(place: Option<FolderPlace>, roles: &RoleGrants) -> LeftFolder {
    match place {
        Some(FolderPlace::Personal(owner) | FolderPlace::InsidePersonal(owner)) => {
            LeftFolder::Personal(owner)
        }
        Some(shared @ FolderPlace::Shared(_)) => {
            LeftFolder::Shared(shared.effective(roles).unwrap_or_default())
        }
        None => LeftFolder::Gone,
    }
}

/// Whether the folder `id` of `tree` is out of the trash bin.
fn live(tree: &HeldTree, id: &Identifier) -> bool {
    tree.folder(id).is_some_and(|folder| !folder.in_trash())
}

/// Reads from storage where an entry in `folder`, with the trash `trash`, is (STO-5.4): its
/// folder's place, or the trash bin with the folder it left.
///
/// # Errors
///
/// The failures of the store.
pub async fn read_entry_place(
    store: &dyn ObjectStore,
    tree: &HeldTree,
    folder: &Identifier,
    trash: Option<EntryTrash>,
    roles: &RoleGrants,
) -> Result<EntryPlace, Failure> {
    match trash {
        Some(trash) => {
            let left = if live(tree, &trash.from) {
                Some(read_place(store, tree, &trash.from).await?)
            } else {
                None
            };
            Ok(EntryPlace::Trash {
                left: left_of(left, roles),
                trash,
            })
        }
        None if live(tree, folder) => {
            Ok(EntryPlace::Folder(read_place(store, tree, folder).await?))
        }
        None => Ok(EntryPlace::Nowhere),
    }
}
