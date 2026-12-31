//! The `may` of a folder and of an entry (ROL-9.1, ROL-9.2, ROL-9.5, ROL-9.6, ROL-3.4, ROL-3.6;
//! test cases 1, 2, 5 and 6 of roles-and-permissions).

use super::{alone, asker, grant, groups, id, person, roles};
use crate::{
    Acting, Action, Actions, Asker, Effective, FolderGrants, Item, Left, Level, Place, Role, may,
};

/// The names of `actions`, in their order.
fn names(actions: &Actions) -> Vec<&'static str> {
    actions.names().collect()
}

/// Every action of 0.5.0, in the order of ROL-2.5.
fn every_action_of_the_version() -> Vec<&'static str> {
    Action::ALL
        .into_iter()
        .filter(|action| action.exists())
        .map(Action::name)
        .collect()
}

#[test]
fn rol_9_1_rol_9_2_case_1_view_on_a_and_edit_on_its_subfolder_b() {
    let (folder_a, folder_b) = (id("f_a"), id("f_b"));
    let grants_a = [grant("bi-authors", Level::View)];
    let grants_b = [grant("bi-authors", Level::Edit)];
    let on_a = Effective::of(
        &[FolderGrants {
            id: &folder_a,
            grants: &grants_a,
        }],
        &roles(),
    );
    let on_b = Effective::of(
        &[
            FolderGrants {
                id: &folder_b,
                grants: &grants_b,
            },
            FolderGrants {
                id: &folder_a,
                grants: &grants_a,
            },
        ],
        &roles(),
    );
    let (author, author_groups) = (person("ana"), groups(&["bi-authors"]));
    let session = asker(&author, Role::Author, &author_groups);
    let entry_of_a = may(&session, Item::Entry, Place::Shared(&on_a));
    assert_eq!(names(&entry_of_a), ["view", "receipt", "favorites"]);
    let entry_of_b = may(&session, Item::Entry, Place::Shared(&on_b));
    assert_eq!(
        names(&entry_of_b),
        [
            "view",
            "receipt",
            "favorites",
            "create",
            "edit",
            "publish",
            "organize",
            "download_definition"
        ]
    );
    let folder_b_may = may(&session, Item::Folder, Place::Shared(&on_b));
    assert_eq!(names(&folder_b_may), ["view", "create", "organize"]);
    assert!(!folder_b_may.contains(Action::Folders));
}

#[test]
fn rol_9_2_manage_gives_delete_endorse_folders_and_grant() {
    let folder = id("f_sales");
    let on = alone(&folder, &[grant("sales", Level::Manage)]);
    let (author, author_groups) = (person("ana"), groups(&["sales"]));
    let session = asker(&author, Role::Author, &author_groups);
    assert_eq!(
        names(&may(&session, Item::Folder, Place::Shared(&on))),
        ["view", "create", "organize", "delete", "folders", "grant"]
    );
    assert_eq!(
        names(&may(&session, Item::Entry, Place::Shared(&on))),
        [
            "view",
            "receipt",
            "favorites",
            "create",
            "edit",
            "publish",
            "organize",
            "delete",
            "endorse",
            "download_definition"
        ]
    );
}

#[test]
fn rol_9_1_rol_3_4_case_2_a_reader_with_manage_holds_nothing_above_view() {
    let folder = id("f_sales");
    let on = alone(
        &folder,
        &[
            grant("bi-readers", Level::Manage),
            grant("sales", Level::Manage),
        ],
    );
    let (reader, reader_groups) = (person("rui"), groups(&["bi-readers", "sales"]));
    let session = asker(&reader, Role::Reader, &reader_groups);
    assert_eq!(
        names(&may(&session, Item::Entry, Place::Shared(&on))),
        ["view", "receipt", "favorites"]
    );
    assert_eq!(
        names(&may(&session, Item::Folder, Place::Shared(&on))),
        ["view"]
    );
}

#[test]
fn rol_9_1_no_access_and_no_may() {
    let folder = id("f_sales");
    let on = alone(&folder, &[grant("sales", Level::Manage)]);
    let (author, author_groups) = (person("ana"), groups(&["bi-authors"]));
    let session = asker(&author, Role::Author, &author_groups);
    assert!(may(&session, Item::Folder, Place::Shared(&on)).is_empty());
    assert!(may(&session, Item::Entry, Place::Shared(&on)).is_empty());
}

#[test]
fn rol_9_6_rol_3_6_an_administrator_holds_every_action_on_every_shared_folder() {
    let folder = id("f_sales");
    let on = alone(&folder, &[]);
    let (admin, admin_groups) = (person("ada"), groups(&["bi-admins"]));
    let session = asker(&admin, Role::Administrator, &admin_groups);
    let every = every_action_of_the_version();
    assert_eq!(
        names(&may(&session, Item::Folder, Place::Shared(&on))),
        every
    );
    assert_eq!(
        names(&may(&session, Item::Entry, Place::Shared(&on))),
        every
    );
}

#[test]
fn rol_9_6_case_6_an_administrator_on_another_persons_personal_folder() {
    let (admin, admin_groups, owner) = (person("ada"), groups(&["bi-admins"]), person("ana"));
    let session = asker(&admin, Role::Administrator, &admin_groups);
    assert_eq!(
        names(&may(&session, Item::Folder, Place::Personal(&owner))),
        ["library_admin"]
    );
    assert!(may(&session, Item::Entry, Place::Personal(&owner)).is_empty());
    assert!(may(&session, Item::Folder, Place::InsidePersonal(&owner)).is_empty());
    assert!(may(&session, Item::Entry, Place::InsidePersonal(&owner)).is_empty());
    let (author, author_groups) = (person("rui"), groups(&["bi-authors"]));
    let other = asker(&author, Role::Author, &author_groups);
    assert!(may(&other, Item::Folder, Place::Personal(&owner)).is_empty());
}

#[test]
fn rol_9_1_the_owner_holds_manage_without_grant_and_endorse_in_their_personal_folder() {
    let (author, author_groups) = (person("ana"), groups(&["bi-authors"]));
    let session = asker(&author, Role::Author, &author_groups);
    assert_eq!(
        names(&may(&session, Item::Folder, Place::Personal(&author))),
        ["view", "create", "organize", "delete", "folders"]
    );
    assert_eq!(
        names(&may(&session, Item::Entry, Place::Personal(&author))),
        [
            "view",
            "receipt",
            "favorites",
            "create",
            "edit",
            "publish",
            "organize",
            "delete",
            "download_definition"
        ]
    );
    assert_eq!(
        names(&may(&session, Item::Folder, Place::InsidePersonal(&author))),
        ["view", "create", "organize", "delete", "folders"]
    );
    let reader_groups = groups(&["bi-readers"]);
    let as_reader = asker(&author, Role::Reader, &reader_groups);
    assert!(may(&as_reader, Item::Folder, Place::Personal(&author)).is_empty());
}

#[test]
fn rol_9_5_case_5_in_the_trash_bin_only_delete_for_who_may_recover() {
    let folder = id("f_sales");
    let on = alone(
        &folder,
        &[
            grant("sales", Level::Manage),
            grant("bi-readers", Level::View),
        ],
    );
    let (manager, manager_groups) = (person("ana"), groups(&["sales"]));
    let (reader, reader_groups) = (person("rui"), groups(&["bi-readers"]));
    let deleter = person("eva");
    let author = asker(&manager, Role::Author, &manager_groups);
    let viewer = asker(&reader, Role::Reader, &reader_groups);
    let left = Place::Trash {
        left: Left::Shared(&on),
        deleted_by: &deleter,
    };
    assert_eq!(names(&may(&author, Item::Entry, left)), ["delete"]);
    assert!(may(&viewer, Item::Entry, left).is_empty());
    let gone = Place::Trash {
        left: Left::Gone,
        deleted_by: &deleter,
    };
    assert!(may(&author, Item::Entry, gone).is_empty());
    let deleter_groups = groups(&["bi-authors"]);
    let by_deleter = asker(&deleter, Role::Author, &deleter_groups);
    assert_eq!(names(&may(&by_deleter, Item::Entry, gone)), ["delete"]);
    let (admin, admin_groups) = (person("ada"), groups(&["bi-admins"]));
    let administrator = asker(&admin, Role::Administrator, &admin_groups);
    assert_eq!(names(&may(&administrator, Item::Entry, gone)), ["delete"]);
}

#[test]
fn rol_9_5_the_owner_recovers_what_left_their_personal_folder() {
    let (owner, owner_groups, deleter) = (person("ana"), groups(&["bi-authors"]), person("ana"));
    let session = asker(&owner, Role::Author, &owner_groups);
    let place = Place::Trash {
        left: Left::Personal(&owner),
        deleted_by: &deleter,
    };
    assert_eq!(names(&may(&session, Item::Entry, place)), ["delete"]);
    let stranger = person("rui");
    let other = asker(&stranger, Role::Author, &owner_groups);
    assert!(may(&other, Item::Entry, place).is_empty());
}

#[test]
fn rol_2_3_a_program_is_narrowed_by_its_scopes_and_never_grants_or_recovers() {
    let folder = id("f_sales");
    let on = alone(&folder, &[grant("sales", Level::Manage)]);
    let (author, author_groups) = (person("ana"), groups(&["sales"]));
    let scopes = Actions::of([Action::View, Action::Create, Action::Grant, Action::Delete]);
    let program = Asker {
        person: &author,
        role: Role::Author,
        groups: &author_groups,
        acting: Acting::Program(&scopes),
    };
    assert_eq!(
        names(&may(&program, Item::Folder, Place::Shared(&on))),
        ["view", "create", "delete"]
    );
    let trash = Place::Trash {
        left: Left::Shared(&on),
        deleted_by: &author,
    };
    assert!(may(&program, Item::Entry, trash).is_empty());
}

#[test]
fn rol_2_6_a_wall_display_has_the_actions_of_a_reader() {
    let folder = id("f_sales");
    let on = alone(&folder, &[grant("sales", Level::Manage)]);
    let (admin, admin_groups) = (person("ada"), groups(&["bi-admins", "sales"]));
    let screen = Asker {
        person: &admin,
        role: Role::Administrator,
        groups: &admin_groups,
        acting: Acting::Screen,
    };
    assert_eq!(
        names(&may(&screen, Item::Entry, Place::Shared(&on))),
        ["view", "receipt", "favorites"]
    );
}

#[test]
fn rol_9_1_eng_4_1_same_input_same_names_in_the_order_of_the_table() {
    let folder = id("f_sales");
    let on = alone(&folder, &[grant("sales", Level::Manage)]);
    let (author, author_groups) = (person("ana"), groups(&["sales"]));
    let session = asker(&author, Role::Author, &author_groups);
    let first = names(&may(&session, Item::Entry, Place::Shared(&on)));
    let second = names(&may(&session, Item::Entry, Place::Shared(&on)));
    assert_eq!(first, second);
    let order: Vec<usize> = first
        .iter()
        .map(|name| {
            Action::ALL
                .iter()
                .position(|action| action.name() == *name)
                .expect("an action")
        })
        .collect();
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]));
}
