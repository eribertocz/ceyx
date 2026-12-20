//! Creating, renaming, moving and deleting folders (ROL-9.3, ROL-9.4; test cases 3 and 4 of
//! roles-and-permissions).

use super::{alone, asker, grant, groups, id, person};
use crate::{FolderAct, Item, Level, Parent, Place, Role, may, may_act};

#[test]
fn rol_9_3_case_3_renaming_b_needs_folders_on_its_parent_a() {
    let (folder_a, folder_b) = (id("f_a"), id("f_b"));
    let manage_b = alone(&folder_b, &[grant("bi-authors", Level::Manage)]);
    let nothing_on_a = alone(&folder_a, &[]);
    let manage_a = alone(&folder_a, &[grant("bi-authors", Level::Manage)]);
    let (author, author_groups) = (person("ana"), groups(&["bi-authors"]));
    let session = asker(&author, Role::Author, &author_groups);
    assert!(may(&session, Item::Folder, Place::Shared(&manage_b)).contains(crate::Action::Folders));
    let on_a = may(&session, Item::Folder, Place::Shared(&nothing_on_a));
    assert!(!may_act(
        &session,
        FolderAct::Rename {
            parent: Parent::Folder(&on_a)
        }
    ));
    let on_a = may(&session, Item::Folder, Place::Shared(&manage_a));
    assert!(may_act(
        &session,
        FolderAct::Rename {
            parent: Parent::Folder(&on_a)
        }
    ));
    assert!(may_act(
        &session,
        FolderAct::Delete {
            parent: Parent::Folder(&on_a)
        }
    ));
    assert!(may_act(
        &session,
        FolderAct::Create {
            parent: Parent::Folder(&on_a)
        }
    ));
}

#[test]
fn rol_9_3_moving_needs_folders_on_the_parent_and_on_the_new_parent() {
    let (from, to) = (id("f_from"), id("f_to"));
    let manage = alone(&from, &[grant("bi-authors", Level::Manage)]);
    let edit = alone(&to, &[grant("bi-authors", Level::Edit)]);
    let (author, author_groups) = (person("ana"), groups(&["bi-authors"]));
    let session = asker(&author, Role::Author, &author_groups);
    let on_from = may(&session, Item::Folder, Place::Shared(&manage));
    let on_to = may(&session, Item::Folder, Place::Shared(&edit));
    let moving = |parent, new_parent| FolderAct::Move { parent, new_parent };
    assert!(!may_act(
        &session,
        moving(Parent::Folder(&on_from), Parent::Folder(&on_to))
    ));
    assert!(may_act(
        &session,
        moving(Parent::Folder(&on_from), Parent::Folder(&on_from))
    ));
    assert!(!may_act(
        &session,
        moving(Parent::Folder(&on_from), Parent::Top)
    ));
}

#[test]
fn rol_9_4_case_4_only_an_administrator_acts_at_the_top_level() {
    let folder = id("f_sales");
    let everywhere = alone(&folder, &[grant("bi-authors", Level::Manage)]);
    let (author, author_groups) = (person("ana"), groups(&["bi-authors"]));
    let session = asker(&author, Role::Author, &author_groups);
    assert!(
        may(&session, Item::Folder, Place::Shared(&everywhere)).contains(crate::Action::Folders)
    );
    assert!(!may_act(
        &session,
        FolderAct::Create {
            parent: Parent::Top
        }
    ));
    let (admin, admin_groups) = (person("ada"), groups(&["bi-admins"]));
    let administrator = asker(&admin, Role::Administrator, &admin_groups);
    assert!(may_act(
        &administrator,
        FolderAct::Create {
            parent: Parent::Top
        }
    ));
    assert!(may_act(
        &administrator,
        FolderAct::Rename {
            parent: Parent::Top
        }
    ));
    assert!(may_act(
        &administrator,
        FolderAct::Delete {
            parent: Parent::Top
        }
    ));
}

#[test]
fn rol_9_4_a_personal_folder_is_changed_only_as_rol_10_says() {
    let (admin, admin_groups) = (person("ada"), groups(&["bi-admins"]));
    let administrator = asker(&admin, Role::Administrator, &admin_groups);
    assert!(!may_act(&administrator, FolderAct::ChangePersonal));
    let (author, author_groups) = (person("ana"), groups(&["bi-authors"]));
    let owner = asker(&author, Role::Author, &author_groups);
    assert!(!may_act(&owner, FolderAct::ChangePersonal));
    let own = may(&owner, Item::Folder, Place::Personal(&author));
    assert!(may_act(
        &owner,
        FolderAct::Create {
            parent: Parent::Folder(&own)
        }
    ));
}
