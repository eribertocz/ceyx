//! Who may see which folder before and after an act of the library (CON-14.13): the folders an
//! act on the tree concerns, whether it changed the access of a group, and, for the session of a
//! stream, whether it may view a folder and whether its groups gained or lost a level.

use std::collections::BTreeSet;

use ceyx_contracts::document::Identifier;
use ceyx_events::{HeldSession, LibraryViews};
use ceyx_index::library::FolderView;
use ceyx_library::entry::place_in;
use ceyx_library::folder::FolderPlace;
use ceyx_roles::{
    Acting, Action, Asker, Effective, Grant, Groups, Item, Level, Person, RoleGrants,
};
use ceyx_storage::tree::{Folder, FolderKind, FolderOwner};

/// The folders and their grants before and after one act.
pub(super) struct FoldersSeen {
    /// Before the act.
    before: FolderView,
    /// After the act.
    after: FolderView,
    /// Which group gives which role (SGN-6).
    roles: RoleGrants,
    /// The access to each folder the act changed the access to, before and after.
    changed: Vec<(Effective, Effective)>,
}

impl FoldersSeen {
    /// The folders of `before` and `after`, with the groups of `roles`.
    pub(super) fn new(before: FolderView, after: FolderView, roles: RoleGrants) -> Self {
        let changed = changed_access(&before, &after, &roles);
        Self {
            before,
            after,
            roles,
            changed,
        }
    }

    /// Whether `session` may view `folder` in `view`: a personal folder only for its owner.
    fn sees(&self, view: &FolderView, session: &HeldSession, folder: &Identifier) -> bool {
        if view.folder(folder).is_none_or(Folder::in_trash) {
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
        match place_of(view, folder) {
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

/// Where the folder `id` is in `view`.
fn place_of(view: &FolderView, id: &Identifier) -> Option<FolderPlace> {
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
    place_in(
        id,
        &|id: &Identifier| view.folder(id),
        &grants,
        view.folders().count(),
    )
}

/// The access to the folder `id` in `view`: none under a personal folder, in the trash bin or
/// out of the tree.
fn access(view: &FolderView, id: &Identifier, roles: &RoleGrants) -> Effective {
    if view.folder(id).is_none_or(Folder::in_trash) {
        return Effective::default();
    }
    place_of(view, id)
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

/// The access before and after to each folder of both `before` and `after` where a group
/// gained or lost a level.
fn changed_access(
    before: &FolderView,
    after: &FolderView,
    roles: &RoleGrants,
) -> Vec<(Effective, Effective)> {
    before
        .folders()
        .filter(|folder| after.folder(&folder.id).is_some())
        .map(|folder| {
            (
                access(before, &folder.id, roles),
                access(after, &folder.id, roles),
            )
        })
        .filter(|(before, after)| levels(before) != levels(after))
        .collect()
}

/// Whether the act between `before` and `after` changed who may see or do what: a group gained
/// or lost a level on a folder, or a personal folder changed its owner (ROL-10.5).
pub(super) fn access_changed(before: &FolderView, after: &FolderView, roles: &RoleGrants) -> bool {
    let reassigned = before.folders().any(|folder| {
        after
            .folder(&folder.id)
            .is_some_and(|now| owner_of(now) != owner_of(folder))
    });
    reassigned || !changed_access(before, after, roles).is_empty()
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
