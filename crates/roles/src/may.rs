//! The `may` of a folder and of an entry for the session that asks (ROL-9).

use crate::action::Action;
use crate::effective::Effective;
use crate::level::Level;
use crate::role::Role;
use crate::session::{Actions, Asker, Person};

/// What `may` is asked of (ROL-9.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    /// A folder.
    Folder,
    /// An entry, which has the level of its folder (ROL-9.1).
    Entry,
}

/// The folder an item in the trash bin left (ROL-9.5).
#[derive(Clone, Copy, Debug)]
pub enum Left<'a> {
    /// A shared folder that still exists, with its access.
    Shared(&'a Effective),
    /// A personal folder that still exists, with its owner.
    Personal(&'a Person),
    /// A folder that no longer exists.
    Gone,
}

/// Where the item is (ROL-9).
#[derive(Clone, Copy, Debug)]
pub enum Place<'a> {
    /// In a shared folder, or the shared folder itself, with the folder's access (CON-17.8).
    Shared(&'a Effective),
    /// A personal folder itself, with its owner (ROL-10).
    Personal(&'a Person),
    /// A folder or an entry inside a personal folder, with the folder's owner: only the owner
    /// ever sees it (ROL-9.6).
    InsidePersonal(&'a Person),
    /// In the trash bin, with the folder it left and who deleted it (ROL-9.5).
    Trash {
        /// The folder it left.
        left: Left<'a>,
        /// Who deleted it.
        deleted_by: &'a Person,
    },
}

/// The level ROL-9.2 needs for `action` on `item`, or `None` when the action is not of it.
const fn needed(item: Item, action: Action) -> Option<Level> {
    match (item, action) {
        (
            Item::Entry,
            Action::View
            | Action::Interact
            | Action::Receipt
            | Action::Explore
            | Action::WhatChanged
            | Action::PersonalViews
            | Action::Favorites
            | Action::Export,
        )
        | (Item::Folder, Action::View) => Some(Level::View),
        (
            Item::Entry,
            Action::Edit
            | Action::Publish
            | Action::Organize
            | Action::DownloadDefinition
            | Action::Create,
        )
        | (Item::Folder, Action::Create | Action::Library | Action::Organize) => Some(Level::Edit),
        (Item::Entry, Action::Delete | Action::Endorse)
        | (Item::Folder, Action::Delete | Action::Folders | Action::Grant) => Some(Level::Manage),
        _ => None,
    }
}

/// The actions of `item` that `level` allows and the session may do (ROL-9.1, ROL-9.2).
fn at_level(asker: &Asker<'_>, item: Item, level: Level) -> Actions {
    Actions::of(Action::ALL.into_iter().filter(|action| {
        needed(item, *action).is_some_and(|needed| needed <= level) && asker.may_ever(*action)
    }))
}

/// The `may` of `item` at `place` for `asker`: the names of ROL-2.5 the session may do there,
/// in the order of ROL-2.5 (ROL-9.1 to ROL-9.6). An empty answer means the item is not seen.
///
/// - In a shared folder, the actions of ROL-9.2 that the level of the session's groups in its
///   `effective` allows; the role is the ceiling (ROL-3.4). An administrator holds every action
///   of the version (ROL-9.6).
/// - In the person's own personal folder and inside it, Manage without `grant` and `endorse`
///   (ROL-10.3), and only while the role has `personal_folder` (ROL-10.1). On another
///   person's, only `library_admin`, on the folder itself and for whoever has it; nothing
///   inside it (ROL-9.6).
/// - In the trash bin, only `delete`, for whoever holds Manage on the folder it left, its owner
///   when it left a personal folder, whoever deleted it when that folder is gone, and an
///   administrator; never a reader or a program (ROL-9.5, ROL-2.3).
///
/// ```
/// use ceyx_roles::{Acting, Action, Asker, Groups, Item, Person, Place, Role, may};
///
/// let person =
///     Person { issuer: "https://id.example.com".to_owned(), subject: "ana".to_owned() };
/// let groups = Groups::default();
/// let asker = Asker { person: &person, role: Role::Author, groups: &groups, acting: Acting::Person };
/// let own = may(&asker, Item::Folder, Place::Personal(&person));
/// assert!(own.contains(Action::Create));
/// assert!(!own.contains(Action::Grant));
/// let other = Person { subject: "luis".to_owned(), ..person.clone() };
/// assert!(may(&asker, Item::Folder, Place::Personal(&other)).is_empty());
/// ```
#[must_use]
pub fn may(asker: &Asker<'_>, item: Item, place: Place<'_>) -> Actions {
    match place {
        Place::Shared(_) if asker.role() == Role::Administrator => Actions::of(
            Action::ALL
                .into_iter()
                .filter(|action| asker.may_ever(*action)),
        ),
        Place::Shared(effective) => effective
            .level_of(asker.groups)
            .map(|level| at_level(asker, item, level))
            .unwrap_or_default(),
        Place::Personal(owner) | Place::InsidePersonal(owner) if owner == asker.person => {
            if !asker.may_ever(Action::PersonalFolder) {
                return Actions::default();
            }
            Actions::of(
                at_level(asker, item, Level::Manage)
                    .iter()
                    .filter(|action| !matches!(action, Action::Grant | Action::Endorse)),
            )
        }
        Place::Personal(_) => match item {
            Item::Folder if asker.may_ever(Action::LibraryAdmin) => {
                Actions::of([Action::LibraryAdmin])
            }
            Item::Folder | Item::Entry => Actions::default(),
        },
        Place::InsidePersonal(_) => Actions::default(),
        Place::Trash { left, deleted_by } => {
            let holds = asker.role() == Role::Administrator
                || match left {
                    Left::Shared(effective) => effective
                        .level_of(asker.groups)
                        .is_some_and(|level| level == Level::Manage),
                    Left::Personal(owner) => owner == asker.person,
                    Left::Gone => deleted_by == asker.person,
                };
            if holds && !asker.is_program() && asker.may_ever(Action::Delete) {
                Actions::of([Action::Delete])
            } else {
                Actions::default()
            }
        }
    }
}
