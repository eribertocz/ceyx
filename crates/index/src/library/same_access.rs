//! Which folders have the same access (ROL-3.3): grants only add going down the tree, so the
//! entries of a folder without grants of its own have the access of those of the folder above it.
//! It depends on the tree and the grants alone, never on who asks, so it is worked out once for
//! each state of them, and what a person may do once for each folder that gives access (STO-12.5).

use std::collections::{BTreeMap, HashMap};

use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::GrantsGrantsItem;
use ceyx_storage::tree::{Folder, HeldTree};

/// The grants of each folder that has some, by `id`.
pub(super) type FolderGrants = BTreeMap<String, Vec<GrantsGrantsItem>>;

/// The folders whose access the others have.
#[derive(Debug, Default)]
pub(super) struct SameAccess {
    /// Of each folder, the position in `givers` of the one whose access it has.
    positions: HashMap<Identifier, usize>,
    /// The folders that give access: those with grants of their own, those at the top and, each
    /// for itself, those in the trash bin.
    givers: Vec<Identifier>,
}

impl SameAccess {
    /// The folders of `tree`, whose own grants are `grants`.
    pub(super) fn of(tree: &HeldTree, grants: &FolderGrants) -> Self {
        let mut found = Self {
            positions: HashMap::with_capacity(tree.folders().count()),
            givers: Vec::new(),
        };
        for folder in tree.folders() {
            found.add(tree, grants, folder);
        }
        found
    }

    /// Adds `folder` and the folders it was climbed through, up to one already added or to the
    /// one that gives the access. A folder climbed is never climbed again.
    fn add(&mut self, tree: &HeldTree, grants: &FolderGrants, folder: &Folder) {
        let mut climbed = Vec::new();
        let mut at = folder;
        let position = loop {
            if let Some(position) = self.positions.get(&at.id) {
                break *position;
            }
            climbed.push(&at.id);
            let has_grants = |id: &Identifier| {
                let own = grants.get(id.as_str());
                own.is_some_and(|own| !own.is_empty())
            };
            let above = at.parent.as_ref().and_then(|id| tree.folder(id));
            match above.filter(|above| !above.in_trash() && !climbed.contains(&&above.id)) {
                Some(above) if !at.in_trash() && !has_grants(&at.id) => at = above,
                _ => {
                    self.givers.push(at.id.clone());
                    break self.givers.len() - 1;
                }
            }
        };
        for id in climbed {
            self.positions.insert(id.clone(), position);
        }
    }

    /// The position of the folder whose access `folder` has, and that folder.
    pub(super) fn giver(&self, folder: &Identifier) -> Option<(usize, &Identifier)> {
        let position = *self.positions.get(folder)?;
        Some((position, self.givers.get(position)?))
    }

    /// How many folders give access.
    pub(super) const fn count(&self) -> usize {
        self.givers.len()
    }

    /// The bytes it takes, counted for the memory of the index (STO-12.22): a hash table keeps an
    /// eighth of its places free and a byte per place.
    pub(super) fn bytes(&self) -> usize {
        let places = self.positions.capacity() * 8 / 7;
        let ids = self.positions.keys().chain(&self.givers);
        places * (std::mem::size_of::<(Identifier, usize)>() + 1)
            + self.givers.capacity() * std::mem::size_of::<Identifier>()
            + ids.map(|id| id.as_str().len()).sum::<usize>()
    }
}
