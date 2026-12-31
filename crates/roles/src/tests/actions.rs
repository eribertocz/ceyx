//! The closed list of actions and the actions of 0.5.0 (ROL-2.5, CON-12.12, RDM-4.1).

use crate::{Action, Role};

#[test]
fn rol_2_5_the_actions_are_the_closed_list_in_the_order_of_the_table() {
    let names: Vec<&str> = Action::ALL.iter().map(|action| action.name()).collect();
    assert_eq!(
        names,
        [
            "view",
            "interact",
            "receipt",
            "explore",
            "what_changed",
            "personal_views",
            "favorites",
            "export",
            "model_explorer",
            "own_activity",
            "create",
            "edit",
            "publish",
            "organize",
            "delete",
            "endorse",
            "folders",
            "grant",
            "library",
            "download_definition",
            "personal_folder",
            "public_links",
            "library_admin",
            "activity",
            "people",
            "resources",
            "operate",
        ]
    );
    let mut sorted = Action::ALL;
    sorted.sort();
    assert_eq!(sorted, Action::ALL);
    for action in Action::ALL {
        assert_eq!(Action::from_name(action.name()), Some(action));
    }
    assert_eq!(Action::from_name("sing"), None);
}

#[test]
fn rol_2_5_the_actions_of_0_5_0_are_the_row_may_of_the_capabilities() {
    let existing: Vec<&str> = Action::ALL
        .into_iter()
        .filter(|action| action.exists())
        .map(Action::name)
        .collect();
    assert_eq!(
        existing,
        [
            "view",
            "receipt",
            "favorites",
            "own_activity",
            "create",
            "edit",
            "publish",
            "organize",
            "delete",
            "endorse",
            "folders",
            "grant",
            "download_definition",
            "personal_folder",
            "library_admin",
            "activity",
            "people",
            "operate",
        ]
    );
}

#[test]
fn rol_2_5_each_role_allows_the_actions_of_its_column() {
    let allowed = |role| {
        Action::ALL
            .into_iter()
            .filter(|action| action.allowed_to(role))
            .count()
    };
    assert_eq!(allowed(Role::Reader), 10);
    assert_eq!(allowed(Role::Author), 21);
    assert_eq!(allowed(Role::Administrator), 27);
    assert!(!Action::Create.allowed_to(Role::Reader));
    assert!(Action::PersonalFolder.allowed_to(Role::Author));
    assert!(!Action::LibraryAdmin.allowed_to(Role::Author));
}
