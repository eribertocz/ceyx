//! Whether a person may create, rename, move or delete a folder (ROL-9.3, ROL-9.4).

use crate::action::Action;
use crate::role::Role;
use crate::session::{Actions, Asker};

/// The parent of a folder, or the folder an act places one in.
#[derive(Clone, Copy, Debug)]
pub enum Parent<'a> {
    /// The top level, which has no grants and no `may` of its own (ROL-9.4).
    Top,
    /// A folder, with the session's `may` on it.
    Folder(&'a Actions),
}

/// An act on the structure of folders (CON-17.10).
#[derive(Clone, Copy, Debug)]
pub enum FolderAct<'a> {
    /// A folder created in `parent`.
    Create {
        /// Where it is created.
        parent: Parent<'a>,
    },
    /// A shared folder of `parent` renamed.
    Rename {
        /// Its parent.
        parent: Parent<'a>,
    },
    /// A shared folder of `parent` moved into `new_parent`.
    Move {
        /// Its parent.
        parent: Parent<'a>,
        /// Its new parent.
        new_parent: Parent<'a>,
    },
    /// A shared folder of `parent` deleted.
    Delete {
        /// Its parent.
        parent: Parent<'a>,
    },
    /// A personal folder renamed, moved or deleted: changed only as ROL-10 says (ROL-9.4).
    ChangePersonal,
}

/// Whether the session holds `folders` on `parent`: at the top level, only an administrator
/// (ROL-9.4).
fn folders_on(asker: &Asker<'_>, parent: Parent<'_>) -> bool {
    match parent {
        Parent::Top => asker.role() == Role::Administrator && asker.may_ever(Action::Folders),
        Parent::Folder(may) => may.contains(Action::Folders),
    }
}

/// Whether `asker` may do `act`: renaming, moving or deleting a folder needs `folders` on its
/// parent, moving it also on the new parent, creating one on the folder it is created in
/// (ROL-9.3); at the top level only an administrator holds it, and a personal folder is
/// changed only as ROL-10 says (ROL-9.4).
///
/// ```
/// use ceyx_roles::{Acting, Action, Actions, Asker, FolderAct, Groups, Parent, Person, Role, may_act};
///
/// let person =
///     Person { issuer: "https://id.example.com".to_owned(), subject: "ana".to_owned() };
/// let groups = Groups::default();
/// let asker = Asker { person: &person, role: Role::Author, groups: &groups, acting: Acting::Person };
/// let may = Actions::of([Action::Folders]);
/// assert!(may_act(&asker, FolderAct::Create { parent: Parent::Folder(&may) }));
/// assert!(!may_act(&asker, FolderAct::Create { parent: Parent::Top }));
/// ```
#[must_use]
pub fn may_act(asker: &Asker<'_>, act: FolderAct<'_>) -> bool {
    match act {
        FolderAct::Create { parent }
        | FolderAct::Rename { parent }
        | FolderAct::Delete { parent } => folders_on(asker, parent),
        FolderAct::Move { parent, new_parent } => {
            folders_on(asker, parent) && folders_on(asker, new_parent)
        }
        FolderAct::ChangePersonal => false,
    }
}
