//! Lists and search of entries, answered from the index through the filters of the person who
//! asks (CON-16.4, CON-64.5, CON-65, STO-5.4).

use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{EntryDocument, EntryStateKind, GrantsGrantsItem};
use ceyx_index::library::{
    EntryHead, FolderView, FoundEntry, Freshness, LibraryIndex, SearchQuery, TextPlace, Viewer,
};
use ceyx_roles::{Action, Actions, Asker, Grant, Level, RoleGrants};
use ceyx_text::collation::Collation;

use super::document::{Received, deliver};
use super::place::{EntryPlace, left_of, place_in};
use crate::trash::trash_of;

/// The order of a list (CON-16.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListOrder {
    /// By name, in the collation of the interface language (CNV-4.3).
    Name,
    /// By last change, newest first.
    Changed,
}

/// What a list of `GET /entries` keeps (CON-64.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListFilter {
    /// Only the entries directly in this folder, or, in the trash bin, that came from it.
    pub folder: Option<Identifier>,
    /// Only the entries of this kind.
    pub kind: Option<EntryStateKind>,
    /// Only the entries in the trash bin, or only those out of it.
    pub trash: bool,
}

/// An entry of a list, with the key of its place in the order (CON-31.2).
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    /// The order key: the name, or the instant of the last change.
    pub key: String,
    /// The entry as the person receives it.
    pub document: EntryDocument,
}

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

/// Where an entry is, and the `may` of the person there.
struct Placed {
    /// Where it is.
    place: EntryPlace,
    /// The `may`.
    may: Actions,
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

    /// Where `entry` is and the `may` of the person on it. A lock that broke is not used: the
    /// answer is worked out again.
    fn placed(&self, entry: &EntryHead) -> Arc<Placed> {
        let work_out = || {
            let place = self.place_of(entry);
            let may = place.may(&self.asker, self.roles);
            Arc::new(Placed { place, may })
        };
        if entry.trash.is_some() {
            return work_out();
        }
        let Ok(mut worked_out) = self.places.lock() else {
            return work_out();
        };
        if let Some(placed) = worked_out.get(&entry.folder) {
            return Arc::clone(placed);
        }
        let placed = work_out();
        worked_out.insert(entry.folder.clone(), Arc::clone(&placed));
        placed
    }
}

impl Viewer for ListViewer<'_> {
    fn may_view(&self, entry: &EntryHead, _: &FolderView) -> bool {
        !self.placed(entry).may.is_empty()
    }

    fn counts_text(&self, entry: &EntryHead, place: TextPlace) -> bool {
        !matches!(place, TextPlace::Search(_)) || self.placed(entry).may.contains(Action::Edit)
    }
}

/// Whether `entry` is kept by `filter`, where it is in the trash bin or not (CON-64.5).
fn kept(entry: &EntryHead, place: &EntryPlace, filter: &ListFilter) -> bool {
    let trash = place.trash();
    let folder_matches = filter.folder.as_ref().is_none_or(|folder| match trash {
        Some(trash) => trash.from == *folder,
        None => entry.folder == *folder,
    });
    trash.is_some() == filter.trash
        && folder_matches
        && filter.kind.is_none_or(|kind| kind == entry.kind)
}

/// The entries of `found` that `filter` keeps, each as the person receives it, with its key in
/// `order`.
fn listed_of(
    viewer: &ListViewer<'_>,
    found: &[FoundEntry],
    filter: &ListFilter,
    order: ListOrder,
) -> Result<Vec<Listed>, Failure> {
    let mut listed = Vec::new();
    for entry in found {
        let placed = viewer.placed(&entry.head);
        if !kept(&entry.head, &placed.place, filter) {
            continue;
        }
        let state = entry.state()?;
        let document = deliver(
            &state,
            &Received {
                identity: &entry.identity,
                may: &placed.may,
                trash: placed.place.trash(),
                used_in: None,
            },
        )?;
        let key = match order {
            ListOrder::Name => state.name,
            ListOrder::Changed => state.changed.as_str().to_owned(),
        };
        listed.push(Listed { key, document });
    }
    Ok(listed)
}

/// The order of two entries of a list: by name in `collation`, or newest change first; ties
/// broken by `id` (CON-16.4).
#[must_use]
pub fn order_of(
    order: ListOrder,
    collation: &Collation,
    left: (&str, &str),
    right: (&str, &str),
) -> Ordering {
    let by_key = match order {
        ListOrder::Name => collation.compare(left.0, right.0),
        ListOrder::Changed => right.0.cmp(left.0),
    };
    by_key.then_with(|| left.1.cmp(right.1))
}

/// Sorts `listed` in `order`.
fn sorted(mut listed: Vec<Listed>, order: ListOrder, collation: &Collation) -> Vec<Listed> {
    listed.sort_by(|left, right| {
        order_of(
            order,
            collation,
            (&left.key, left.document.id.as_str()),
            (&right.key, right.document.id.as_str()),
        )
    });
    listed
}

/// Every entry the person may view that `filter` keeps, whole, in `order` (CON-16.4,
/// CON-64.5): a person never receives what they may not view, nor a count of it.
///
/// # Errors
///
/// `CYX_STO_INDEX_BEHIND` when the index is behind (STO-5.10); `CYX_STO_CORRUPT` when a state
/// is damaged.
pub fn list_entries(
    index: &LibraryIndex,
    freshness: &dyn Freshness,
    viewer: &ListViewer<'_>,
    filter: &ListFilter,
    order: ListOrder,
    collation: &Collation,
) -> Result<Vec<Listed>, Failure> {
    let found = index.list_found(freshness, viewer, filter.folder.as_ref())?;
    let listed = listed_of(viewer, &found, filter, order)?;
    Ok(sorted(listed, order, collation))
}

/// Every entry out of the trash bin the person may view whose name, description or tags match
/// `query`, or whose tab names and panel titles do for a person who receives the draft, of
/// `kind` when given, in the order `name` (CON-65.1, CON-65.2).
///
/// # Errors
///
/// As [`list_entries`].
pub fn search_entries(
    index: &LibraryIndex,
    freshness: &dyn Freshness,
    viewer: &ListViewer<'_>,
    query: &SearchQuery,
    kind: Option<EntryStateKind>,
    collation: &Collation,
) -> Result<Vec<Listed>, Failure> {
    let found = index.search_found(freshness, viewer, query, &BTreeSet::new())?;
    let filter = ListFilter {
        folder: None,
        kind,
        trash: false,
    };
    let listed = listed_of(viewer, &found, &filter, ListOrder::Name)?;
    Ok(sorted(listed, ListOrder::Name, collation))
}
