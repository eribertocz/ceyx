//! The person who lists or searches entries, as the index applies them (CON-16.4, CON-65.2): where
//! each entry is and their `may` on it, worked out once per folder that gives access.

use std::sync::{Arc, OnceLock};

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::GrantsGrantsItem;
use ceyx_index::library::{EntryHead, FolderView, Freshness, LibraryIndex, TextPlace, Viewer};
use ceyx_roles::{Action, Actions, Asker, Grant, Level, RoleGrants};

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
    /// Where the entries of each folder that gives access are and the `may` of the person on
    /// them, by its position, each worked out once.
    places: Vec<OnceLock<Arc<Placed>>>,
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
            places: vec![OnceLock::new(); folders.access_givers()],
            folders,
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

    /// Where `entry` is and the `may` of the person on it: that of every entry whose folder has the
    /// same access, but for one deleted alone. An entry anywhere in a personal folder is its
    /// owner's (ROL-9.1), as one of the folder at the top.
    pub(super) fn placed(&self, entry: &EntryHead) -> Arc<Placed> {
        let giver = match entry.trash {
            Some(_) => None,
            None => self.folders.access_giver(&entry.folder),
        };
        let Some((position, giver)) = giver else {
            return self.work_out(entry);
        };
        let of_giver = || {
            self.work_out(&EntryHead {
                folder: giver.clone(),
                ..entry.clone()
            })
        };
        match self.places.get(position) {
            Some(place) => Arc::clone(place.get_or_init(of_giver)),
            None => of_giver(),
        }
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
        let may = &self.placed(entry).may;
        // Of a version that was never published, the texts are of the draft (CON-48.4).
        may.contains(Action::Edit) || (entry.published && !may.is_empty())
    }
}
