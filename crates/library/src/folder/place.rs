//! Where a folder is, read from storage: its personal root or the grants of its chain, and the
//! `may` of the session there (ROL-9.1, STO-5.4).

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_roles::{
    Actions, Asker, Effective, FolderGrants, Grant, Item, Person, Place, RoleGrants, may,
};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::{Folder, FolderKind, HeldTree, ReadFuture, Several};

use super::grants::{StoredGrants, read_folder_grants};

/// Where a folder of the tree is: under a personal folder, or in the shared tree with the
/// grants of the folder and of each folder above it (ROL-3.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FolderPlace {
    /// The folder is a personal folder of this owner (ROL-10).
    Personal(Person),
    /// The folder is inside a personal folder of this owner.
    InsidePersonal(Person),
    /// A shared folder: the grants of the folder first and of the top last.
    Shared(Vec<(Identifier, Vec<Grant>)>),
}

impl FolderPlace {
    /// The access to the folder (CON-17.8), `None` under a personal folder.
    #[must_use]
    pub fn effective(&self, roles: &RoleGrants) -> Option<Effective> {
        match self {
            Self::Personal(_) | Self::InsidePersonal(_) => None,
            Self::Shared(chain) => {
                let chain: Vec<FolderGrants<'_>> = chain
                    .iter()
                    .map(|(id, grants)| FolderGrants { id, grants })
                    .collect();
                Some(Effective::of(&chain, roles))
            }
        }
    }

    /// The `may` of `item` here for `asker` (ROL-9).
    #[must_use]
    pub fn may(&self, asker: &Asker<'_>, item: Item, roles: &RoleGrants) -> Actions {
        match self {
            Self::Personal(owner) => may(asker, item, Place::Personal(owner)),
            Self::InsidePersonal(owner) => may(asker, item, Place::InsidePersonal(owner)),
            Self::Shared(_) => self
                .effective(roles)
                .map(|effective| may(asker, item, Place::Shared(&effective)))
                .unwrap_or_default(),
        }
    }

    /// The grants of the folder itself, none under a personal folder.
    #[must_use]
    pub fn own_grants(&self) -> &[Grant] {
        match self {
            Self::Personal(_) | Self::InsidePersonal(_) => &[],
            Self::Shared(chain) => chain.first().map_or(&[], |(_, grants)| grants.as_slice()),
        }
    }
}

/// The owner of the personal folder `folder` as Roles names a person.
#[must_use]
pub fn person_of(owner: &ceyx_storage::tree::FolderOwner) -> Person {
    Person {
        issuer: owner.issuer.clone(),
        subject: owner.subject.clone(),
    }
}

/// The folder `id` and the folders above it in `tree`, the folder first.
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when the tree has no folder `id`.
pub fn chain_of<'a>(tree: &'a HeldTree, id: &Identifier) -> Result<Vec<&'a Folder>, Failure> {
    let mut chain = vec![
        tree.folder(id)
            .ok_or_else(|| Failure::new(ErrorCode::LIB_NOT_FOUND))?,
    ];
    while let Some(parent) = chain.last().and_then(|folder| folder.parent.as_ref()) {
        let above = tree.folder(parent).ok_or_else(Failure::internal)?;
        if chain.len() > tree.folders().count() {
            return Err(Failure::internal());
        }
        chain.push(above);
    }
    Ok(chain)
}

/// Reads from storage where the folder `id` of `tree` is: the owner of its personal root, or
/// the grants of each folder of its chain (STO-5.4).
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when the tree has no folder `id`; the failures of
/// [`read_folder_grants`].
pub async fn read_place(
    store: &dyn ObjectStore,
    tree: &HeldTree,
    id: &Identifier,
) -> Result<FolderPlace, Failure> {
    let chain = chain_of(tree, id)?;
    if let Some(Folder {
        kind: FolderKind::Personal { owner, .. },
        ..
    }) = chain.last()
    {
        let owner = person_of(owner);
        return Ok(if chain.len() == 1 {
            FolderPlace::Personal(owner)
        } else {
            FolderPlace::InsidePersonal(owner)
        });
    }
    let mut grants = Vec::with_capacity(chain.len());
    // The folders of a chain do not depend on each other: a deep one takes no longer.
    let reads = chain
        .iter()
        .map(|folder| -> ReadFuture<'_, _> { Box::pin(read_folder_grants(store, &folder.id)) });
    let mut reads = Several::new(reads);
    for folder in &chain {
        let held = match reads.next().await.ok_or_else(Failure::internal)?? {
            StoredGrants::Open { grants, .. } => grants,
            StoredGrants::Gone => Vec::new(),
        };
        grants.push((folder.id.clone(), held));
    }
    Ok(FolderPlace::Shared(grants))
}
