//! The person who lists or searches entries, as the index applies them (CON-16.4, CON-65.2): where
//! each entry is and their `may` on it, worked out once per folder.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::GrantsGrantsItem;
use ceyx_index::library::{EntryHead, FolderView, Freshness, LibraryIndex, TextPlace, Viewer};
use ceyx_roles::{Action, Actions, Asker, Grant, Level, RoleGrants};
use ceyx_storage::tree::Folder;

use super::place::{EntryPlace, left_of, place_in};
use crate::trash::{EntryTrash, trash_of};

/// The person who asks, as the index applies them (CON-16.4, CON-65.2), with the folders
/// and grants of the index the answer is made with.
pub struct ListViewer<'a> {
    /// The session.
    asker: Asker<'a>,
    /// Which group grants which role.
    roles: &'a RoleGrants,
    /// The folder tree and the grants of the index.
    folders: FolderView,
    /// How many folders the tree has.
    most: usize,
    /// Where the entries of each folder are and the `may` of the person on them, worked out
    /// once per folder: every entry of a folder that was not deleted alone has the same.
    places: Mutex<HashMap<Identifier, Arc<Placed>>>,
}

/// Where an entry is in the trash bin, and the `may` of the person on it.
pub(super) struct Placed {
    /// Where it is in the trash bin, `None` out of it.
    pub(super) trash: Option<EntryTrash>,
    /// The `may`.
    pub(super) may: Actions,
}

impl<'a> ListViewer<'a> {
    /// The session `asker`, with the folders the index holds now.
    ///
    /// # Errors
    ///
    /// `CYX_STO_INDEX_BEHIND` when the index is behind (STO-5.10).
    pub fn new(
        asker: Asker<'a>,
        roles: &'a RoleGrants,
        index: &LibraryIndex,
        freshness: &dyn Freshness,
    ) -> Result<Self, Failure> {
        let folders = index.folder_view(freshness)?;
        Ok(Self {
            asker,
            roles,
            most: folders.folders().count(),
            folders,
            places: Mutex::default(),
        })
    }
}

/// The grants of `items` as Roles takes them.
fn grants_of(items: &[GrantsGrantsItem]) -> Vec<Grant> {
    items
        .iter()
        .filter_map(|item| {
            Some(Grant {
                group: item.group.clone(),
                level: Level::from_name(item.level.as_str())?,
            })
        })
        .collect()
}

impl ListViewer<'_> {
    /// Where `entry` is, from what the index held when the viewer was made (STO-5.4).
    fn place_of(&self, entry: &EntryHead) -> EntryPlace {
        let folders = &self.folders;
        let folder_of = |id: &Identifier| folders.folder(id);
        let grants = |id: &Identifier| grants_of(folders.grants(id));
        let live = |id: &Identifier| folders.folder(id).is_some_and(|folder| !folder.in_trash());
        match trash_of(entry.trash.as_deref(), &entry.folder, folder_of) {
            Some(trash) => {
                let left = live(&trash.from)
                    .then(|| place_in(&trash.from, &folder_of, &grants, self.most))
                    .flatten();
                EntryPlace::Trash {
                    left: left_of(left, self.roles),
                    trash,
                }
            }
            None if live(&entry.folder) => place_in(&entry.folder, &folder_of, &grants, self.most)
                .map_or(EntryPlace::Nowhere, EntryPlace::Folder),
            None => EntryPlace::Nowhere,
        }
    }

    /// Where `entry` is and the `may` of the person on it, worked out.
    fn work_out(&self, entry: &EntryHead) -> Arc<Placed> {
        let place = self.place_of(entry);
        Arc::new(Placed {
            may: place.may(&self.asker, self.roles),
            trash: place.trash().cloned(),
        })
    }

    /// The folder above `folder` whose entries have the same `may`: `None` at the top and for a
    /// folder that adds grants of its own. Grants only add going down (ROL-3.3), and an entry
    /// anywhere in a personal folder is its owner's (ROL-9.1).
    fn same_access_above(&self, folder: &Folder) -> Option<&Folder> {
        let above = self.folders.folder(folder.parent.as_ref()?)?;
        let is_same = !above.in_trash() && self.folders.grants(&folder.id).is_empty();
        is_same.then_some(above)
    }

    /// Where the entries of the folder of `entry` are and the `may` of the person on them, worked
    /// out once for the folders that have the same: each folder climbed keeps it in `known`, so
    /// the ones beside it climb no further.
    fn of_folder(
        &self,
        entry: &EntryHead,
        known: &mut HashMap<Identifier, Arc<Placed>>,
    ) -> Arc<Placed> {
        let live = self.folders.folder(&entry.folder);
        let mut at = live.filter(|folder| !folder.in_trash());
        let mut climbed = vec![&entry.folder];
        let mut found = None;
        while let Some(above) = at.and_then(|folder| self.same_access_above(folder))
            && climbed.len() <= self.most
        {
            found = known.get(&above.id).cloned();
            if found.is_some() {
                break;
            }
            climbed.push(&above.id);
            at = Some(above);
        }
        let placed = found.unwrap_or_else(|| {
            let highest = at.map_or(&entry.folder, |folder| &folder.id);
            self.work_out(&EntryHead {
                folder: highest.clone(),
                ..entry.clone()
            })
        });
        for folder in climbed {
            known.insert(folder.clone(), Arc::clone(&placed));
        }
        placed
    }

    /// Where `entry` is and the `may` of the person on it. A lock that broke is not used: the
    /// answer is worked out again.
    pub(super) fn placed(&self, entry: &EntryHead) -> Arc<Placed> {
        if entry.trash.is_some() {
            return self.work_out(entry);
        }
        let Ok(mut worked_out) = self.places.lock() else {
            return self.work_out(entry);
        };
        if let Some(placed) = worked_out.get(&entry.folder) {
            return Arc::clone(placed);
        }
        self.of_folder(entry, &mut worked_out)
    }
}

impl Viewer for ListViewer<'_> {
    fn may_view(&self, entry: &EntryHead, _: &FolderView) -> bool {
        !self.placed(entry).may.is_empty()
    }

    fn counts_text(&self, entry: &EntryHead, place: TextPlace) -> bool {
        !matches!(place, TextPlace::Search(_)) || self.counts_search_texts(entry)
    }

    fn counts_search_texts(&self, entry: &EntryHead) -> bool {
        self.placed(entry).may.contains(Action::Edit)
    }
}
