//! Lists and search of entries, answered from the index through the filters of the person who
//! asks (CON-16.4, CON-64.5, CON-65, STO-5.4).

use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{EntryDocument, EntryStateKind, GrantsGrantsItem};
use ceyx_index::library::{
    Chooser, EntryHead, FolderView, FoundEntry, Freshness, LibraryIndex, SearchQuery, TextPlace,
    Viewer,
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

/// The page of a list to answer: what comes after a place in its order, and how much of it
/// (CON-31.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListPage<'a> {
    /// The order key and the `id` after which it starts, `None` for the first page.
    pub after: Option<(&'a str, &'a str)>,
    /// The most entries.
    pub limit: usize,
}

/// The entries of a page of a list, in its order, and whether more come after them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListedPage {
    /// The entries.
    pub entries: Vec<Listed>,
    /// Whether more come after the last one.
    pub more: bool,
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
        !matches!(place, TextPlace::Search(_)) || self.counts_search_texts(entry)
    }

    fn counts_search_texts(&self, entry: &EntryHead) -> bool {
        self.placed(entry).may.contains(Action::Edit)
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

/// The key of `entry` in `order` (CON-16.4).
fn key_of(entry: &FoundEntry, order: ListOrder) -> &str {
    match order {
        ListOrder::Name => entry.name(),
        ListOrder::Changed => entry.changed(),
    }
}

/// The place of `entry` in `order`: its key and its `id` (CON-31.2).
fn place_of(entry: &FoundEntry, order: ListOrder) -> (&str, &str) {
    (key_of(entry, order), entry.head().id.as_str())
}

/// `entry` as the person receives it, with its key in `order`.
fn listed_of(
    viewer: &ListViewer<'_>,
    entry: &FoundEntry,
    order: ListOrder,
) -> Result<Listed, Failure> {
    let placed = viewer.placed(entry.head());
    let document = deliver(
        &entry.state()?,
        &Received {
            identity: &entry.identity()?,
            may: &placed.may,
            trash: placed.place.trash(),
            used_in: None,
        },
    )?;
    Ok(Listed {
        key: key_of(entry, order).to_owned(),
        document,
    })
}

/// The order of two entries of a list: by name in `collation`, or newest change first; ties
/// broken by `id` (CON-16.4).
fn order_of(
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

/// The page of a list, chosen in one reading of the index: once it holds enough entries, one
/// that comes after them in the order is compared once and left, its texts not read. A person
/// receives a page, however many entries there are (STO-12.5).
struct PageChooser<'a> {
    /// The person.
    viewer: &'a ListViewer<'a>,
    /// What the list keeps.
    filter: &'a ListFilter,
    /// The order.
    order: (ListOrder, &'a Collation),
    /// The page.
    page: ListPage<'a>,
    /// The entries held: at most twice the page, and once `more`, with the last of the page at
    /// its place in the order and those before it in no order.
    held: Vec<FoundEntry>,
    /// Whether an entry was left: there are more than a page.
    more: bool,
}

impl PageChooser<'_> {
    /// How `entry` compares with the place `other` in the order.
    fn compare(&self, entry: &FoundEntry, other: (&str, &str)) -> Ordering {
        let (order, collation) = self.order;
        order_of(order, collation, place_of(entry, order), other)
    }

    /// The last entry of the page as it is held, once there are more.
    fn last(&self) -> Option<&FoundEntry> {
        self.held.get(self.page.limit.checked_sub(1)?)
    }

    /// Leaves every entry held but those of the page, the last of them at its place.
    fn cut(&mut self) {
        let limit = self.page.limit;
        if self.held.len() <= limit {
            return;
        }
        self.more = true;
        if let Some(last) = limit.checked_sub(1) {
            let mut held = std::mem::take(&mut self.held);
            let order = self.order.0;
            held.select_nth_unstable_by(last, |left, right| {
                self.compare(left, place_of(right, order))
            });
            self.held = held;
        }
        self.held.truncate(limit);
    }

    /// The page, each entry whole.
    fn finish(mut self) -> Result<ListedPage, Failure> {
        self.cut();
        let mut held = std::mem::take(&mut self.held);
        let order = self.order.0;
        held.sort_unstable_by(|left, right| self.compare(left, place_of(right, order)));
        let entries = held
            .iter()
            .map(|entry| listed_of(self.viewer, entry, order))
            .collect::<Result<_, _>>()?;
        Ok(ListedPage {
            entries,
            more: self.more,
        })
    }
}

impl Chooser for PageChooser<'_> {
    fn wants(&self, entry: &FoundEntry) -> bool {
        let placed = self.viewer.placed(entry.head());
        let after = self.page.after;
        kept(entry.head(), &placed.place, self.filter)
            && after.is_none_or(|after| self.compare(entry, after).is_gt())
            && (!self.more
                || self
                    .last()
                    .is_some_and(|last| self.compare(entry, place_of(last, self.order.0)).is_lt()))
    }

    fn take(&mut self, entry: FoundEntry) {
        self.held.push(entry);
        if self.held.len() > 2 * self.page.limit {
            self.cut();
        }
    }
}

/// The page `page` of the entries the person may view that `filter` keeps, each whole, in
/// `order` (CON-16.4, CON-64.5): a person never receives what they may not view, nor a count of
/// it.
///
/// # Errors
///
/// `CYX_STO_INDEX_BEHIND` when the index is behind (STO-5.10).
pub fn list_entries(
    (index, freshness): (&LibraryIndex, &dyn Freshness),
    viewer: &ListViewer<'_>,
    filter: &ListFilter,
    (order, collation): (ListOrder, &Collation),
    page: ListPage<'_>,
) -> Result<ListedPage, Failure> {
    let mut chooser = PageChooser {
        viewer,
        filter,
        order: (order, collation),
        page,
        held: Vec::new(),
        more: false,
    };
    index.list_found(freshness, viewer, filter.folder.as_ref(), &mut chooser)?;
    chooser.finish()
}

/// The page `page` of the entries out of the trash bin the person may view whose name,
/// description or tags match `query`, or whose tab names and panel titles do for a person who
/// receives the draft, of `kind` when given, in the order `name` (CON-65.1, CON-65.2).
///
/// # Errors
///
/// As [`list_entries`].
pub fn search_entries(
    (index, freshness): (&LibraryIndex, &dyn Freshness),
    viewer: &ListViewer<'_>,
    query: &SearchQuery,
    kind: Option<EntryStateKind>,
    collation: &Collation,
    page: ListPage<'_>,
) -> Result<ListedPage, Failure> {
    let filter = ListFilter {
        folder: None,
        kind,
        trash: false,
    };
    let mut chooser = PageChooser {
        viewer,
        filter: &filter,
        order: (ListOrder::Name, collation),
        page,
        held: Vec::new(),
        more: false,
    };
    index.search_found(freshness, viewer, (query, &BTreeSet::new()), &mut chooser)?;
    chooser.finish()
}
