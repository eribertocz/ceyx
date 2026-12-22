//! Who may see which folder before and after an act of the library (CON-14.13): the folders an
//! act on the tree concerns, whether it changed the access of a group, and, for the session of a
//! stream, whether it may view a folder and whether its groups gained or lost a level.

use std::collections::{BTreeMap, BTreeSet};

use ceyx_contracts::document::Identifier;
use ceyx_events::{HeldSession, LibraryViews};
use ceyx_index::library::FolderView;
use ceyx_library::entry::place_in;
use ceyx_library::folder::FolderPlace;
use ceyx_roles::{
    Acting, Action, Asker, Effective, Grant, Groups, Item, Level, Person, RoleGrants,
};
use ceyx_storage::tree::{Folder, FolderKind, FolderOwner};

/// What an act of the library was made on, which bounds the folders whose access it can change.
#[derive(Clone, Copy, Debug)]
pub(super) enum Change<'a> {
    /// An entry: no access changes.
    Entry,
    /// The grants of a folder: the access to it and to those under it.
    Grants(&'a Identifier),
    /// The tree: the access to each folder moved, sent to the trash bin or brought back, and to
    /// those under it.
    Tree,
}

/// The folders and their grants at one moment, counted once.
struct Seen {
    /// The folders and the grants.
    view: FolderView,
    /// How many folders there are: no chain of parents is longer.
    most: usize,
}

impl From<FolderView> for Seen {
    fn from(view: FolderView) -> Self {
        let most = view.folders().count();
        Self { view, most }
    }
}

/// The folders and their grants before and after one act.
pub(super) struct FoldersSeen {
    /// Before the act.
    before: Seen,
    /// After the act.
    after: Seen,
    /// Which group gives which role (SGN-6).
    roles: RoleGrants,
    /// The access to each folder the act changed the access to, before and after.
    changed: Vec<(Effective, Effective)>,
}

impl FoldersSeen {
    /// The folders of `before` and `after` the act on `change`, with the groups of `roles`.
    pub(super) fn new(
        before: FolderView,
        after: FolderView,
        roles: RoleGrants,
        change: Change<'_>,
    ) -> Self {
        let concerned = folders_to_place(&before, &after, change);
        let (before, after) = (Seen::from(before), Seen::from(after));
        let changed = changed_access(&before, &after, &roles, &concerned);
        Self {
            before,
            after,
            roles,
            changed,
        }
    }

    /// Whether the act changed who may see or do what: a group gained or lost a level on a
    /// folder, or a personal folder changed its owner (ROL-10.5).
    pub(super) fn access_changed(&self) -> bool {
        !self.changed.is_empty()
            || self.before.view.folders().any(|folder| {
                let now = self.after.view.folder(&folder.id);
                now.is_some_and(|now| owner_of(now) != owner_of(folder))
            })
    }

    /// Whether `session` may view `folder` in `seen`: a personal folder only for its owner.
    fn sees(&self, seen: &Seen, session: &HeldSession, folder: &Identifier) -> bool {
        if seen.view.folder(folder).is_none_or(Folder::in_trash) {
            return false;
        }
        let person = Person {
            issuer: session.person.issuer().to_owned(),
            subject: session.person.subject().to_owned(),
        };
        let asker = Asker {
            person: &person,
            role: session.role,
            groups: &session.groups,
            acting: Acting::Person,
        };
        match place_of(seen, folder) {
            Some(FolderPlace::Personal(owner) | FolderPlace::InsidePersonal(owner)) => {
                owner == person && asker.may_ever(Action::PersonalFolder)
            }
            Some(shared) => !shared.may(&asker, Item::Folder, &self.roles).is_empty(),
            None => false,
        }
    }
}

impl LibraryViews for FoldersSeen {
    fn may_view(&self, session: &HeldSession, folder: &Identifier) -> bool {
        self.sees(&self.before, session, folder) || self.sees(&self.after, session, folder)
    }

    fn level_changed(&self, session: &HeldSession) -> bool {
        let level = |access: &Effective, groups: &Groups| access.level_of(groups);
        self.changed
            .iter()
            .any(|(before, after)| level(before, &session.groups) != level(after, &session.groups))
    }
}

/// Where the folder `id` is in `seen`.
fn place_of(seen: &Seen, id: &Identifier) -> Option<FolderPlace> {
    let view = &seen.view;
    let grants = |id: &Identifier| -> Vec<Grant> {
        view.grants(id)
            .iter()
            .filter_map(|item| {
                Some(Grant {
                    group: item.group.clone(),
                    level: Level::from_name(item.level.as_str())?,
                })
            })
            .collect()
    };
    place_in(id, &|id: &Identifier| view.folder(id), &grants, seen.most)
}

/// The access to the folder `id` in `seen`: none under a personal folder, in the trash bin or
/// out of the tree.
fn access(seen: &Seen, id: &Identifier, roles: &RoleGrants) -> Effective {
    if seen.view.folder(id).is_none_or(Folder::in_trash) {
        return Effective::default();
    }
    place_of(seen, id)
        .and_then(|place| place.effective(roles))
        .unwrap_or_default()
}

/// The levels of `access`, wherever they come from.
fn levels(access: &Effective) -> Vec<(&str, Level)> {
    access
        .grants()
        .iter()
        .map(|grant| (grant.group.as_str(), grant.level))
        .collect()
}

/// The folders of both `before` and `after` whose access the act on `change` can have changed:
/// the only ones whose place is worked out.
pub(super) fn folders_to_place(
    before: &FolderView,
    after: &FolderView,
    change: Change<'_>,
) -> BTreeSet<Identifier> {
    let roots: Vec<&Identifier> = match change {
        Change::Entry => Vec::new(),
        Change::Grants(folder) => vec![folder],
        Change::Tree => before
            .folders()
            .filter(|old| {
                let new = after.folder(&old.id);
                new.is_some_and(|new| new.parent != old.parent || new.trash != old.trash)
            })
            .map(|folder| &folder.id)
            .collect(),
    };
    if roots.is_empty() {
        return BTreeSet::new();
    }
    let mut under = subtrees(before, &roots);
    under.extend(subtrees(after, &roots));
    under.retain(|id| before.folder(id).is_some() && after.folder(id).is_some());
    under
}

/// The folders `roots` and every folder under them in `view`.
fn subtrees(view: &FolderView, roots: &[&Identifier]) -> BTreeSet<Identifier> {
    let mut children: BTreeMap<&str, Vec<&Identifier>> = BTreeMap::new();
    for folder in view.folders() {
        if let Some(parent) = &folder.parent {
            children
                .entry(parent.as_str())
                .or_default()
                .push(&folder.id);
        }
    }
    let mut under = BTreeSet::new();
    let mut waiting = roots.to_vec();
    while let Some(id) = waiting.pop() {
        if under.insert(id.clone()) {
            waiting.extend(children.get(id.as_str()).into_iter().flatten());
        }
    }
    under
}

/// The access before and after to each folder of `concerned` where a group gained or lost a
/// level.
fn changed_access(
    before: &Seen,
    after: &Seen,
    roles: &RoleGrants,
    concerned: &BTreeSet<Identifier>,
) -> Vec<(Effective, Effective)> {
    concerned
        .iter()
        .map(|id| (access(before, id, roles), access(after, id, roles)))
        .filter(|(before, after)| levels(before) != levels(after))
        .collect()
}

/// The owner of a personal folder.
const fn owner_of(folder: &Folder) -> Option<&FolderOwner> {
    match &folder.kind {
        FolderKind::Personal { owner, .. } => Some(owner),
        FolderKind::Shared => None,
    }
}

/// The folders the act between `before` and `after` concerns (CON-14.13): of each folder it
/// created, moved, renamed, deleted, recovered or reassigned, the folder that held it and the
/// one that holds it, and the folder itself when it is at the top or is another than it was in
/// itself. A folder sent to the trash bin with another one is part of that one's act (CON-66.2).
pub(super) fn changed_folders(before: &FolderView, after: &FolderView) -> Vec<Identifier> {
    let ids: BTreeSet<&str> = before
        .folders()
        .chain(after.folders())
        .map(|folder| folder.id.as_str())
        .collect();
    let mut concerned: Vec<Identifier> = Vec::new();
    for id in ids.into_iter().filter_map(Identifier::parse) {
        let (old, new) = (before.folder(&id), after.folder(&id));
        let went_with = |folder: Option<&Folder>| {
            folder
                .and_then(|folder| folder.trash.as_ref())
                .is_some_and(|trash| trash.with.is_some())
        };
        if went_with(old) || went_with(new) || is_same(old, new) {
            continue;
        }
        let parents = [old, new].map(|folder| folder.and_then(|folder| folder.parent.clone()));
        let at_top = [old, new]
            .into_iter()
            .flatten()
            .any(|folder| folder.parent.is_none());
        let itself = (at_top || is_another(old, new)).then_some(id);
        for folder in parents.into_iter().flatten().chain(itself) {
            if !concerned.contains(&folder) {
                concerned.push(folder);
            }
        }
    }
    concerned
}

/// Whether `old` and `new` are the same folder in the same place; the day a personal folder was
/// last used is no change (CON-49.4).
fn is_same(old: Option<&Folder>, new: Option<&Folder>) -> bool {
    old.map(|folder| &folder.parent) == new.map(|folder| &folder.parent) && !is_another(old, new)
}

/// Whether a folder of both `old` and `new` has another name, another owner or another place in
/// the trash bin.
fn is_another(old: Option<&Folder>, new: Option<&Folder>) -> bool {
    old.zip(new).is_some_and(|(old, new)| {
        old.name != new.name || old.trash != new.trash || owner_of(old) != owner_of(new)
    })
}
