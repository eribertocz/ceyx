//! The levels, the grants and `effective` (ROL-3.1 to ROL-3.4, CON-17.1 to CON-17.3).

use super::{ROLES, configuration_0_3_0, grant, groups, id, roles};
use crate::{DeclaredGroups, Effective, FolderGrants, Grant, Level};

#[test]
fn rol_3_2_three_levels_in_their_order() {
    assert_eq!(Level::ALL, [Level::View, Level::Edit, Level::Manage]);
    assert!(Level::View < Level::Edit && Level::Edit < Level::Manage);
    let names: Vec<&str> = Level::ALL.iter().map(|level| level.name()).collect();
    assert_eq!(names, ["view", "edit", "manage"]);
    assert_eq!(Level::from_name("remove"), None);
}

#[test]
fn rol_3_1_con_17_1_a_grant_names_only_a_declared_group() {
    let configuration = configuration_0_3_0(&format!(
        "{ROLES}\nshareable_groups = [{{ group = \"sales\", name = \"Sales\" }}]"
    ));
    let declared = DeclaredGroups::from_configuration(&configuration);
    assert_eq!(declared.check(&[grant("sales", Level::Edit)]), Ok(()));
    let unknown = declared
        .check(&[grant("sales", Level::View), grant("Sales", Level::View)])
        .expect_err("refused");
    assert_eq!(unknown.code_text(), "CYX_LIB_GROUP_UNKNOWN");
    let none = DeclaredGroups::from_configuration(&configuration_0_3_0(ROLES));
    assert!(none.check(&[grant("sales", Level::View)]).is_err());
    assert_eq!(none.check(&[]), Ok(()));
}

#[test]
fn rol_3_3_con_17_2_grants_flow_down_and_only_add() {
    let (top, middle, folder) = (id("f_company"), id("f_sales"), id("f_sales_emea"));
    let top_grants = [
        grant("bi-authors", Level::Manage),
        grant("sales", Level::View),
    ];
    let middle_grants = [grant("sales", Level::Edit)];
    let folder_grants = [
        grant("sales", Level::View),
        grant("bi-readers", Level::View),
    ];
    let chain = [
        FolderGrants {
            id: &folder,
            grants: &folder_grants,
        },
        FolderGrants {
            id: &middle,
            grants: &middle_grants,
        },
        FolderGrants {
            id: &top,
            grants: &top_grants,
        },
    ];
    let effective = Effective::of(&chain, &roles());
    let rows: Vec<(&str, Level, &str)> = effective
        .grants()
        .iter()
        .map(|row| (row.group.as_str(), row.level, row.from.as_str()))
        .collect();
    assert_eq!(
        rows,
        [
            ("bi-authors", Level::Manage, "f_company"),
            ("bi-readers", Level::View, "f_sales_emea"),
            ("sales", Level::Edit, "f_sales"),
        ]
    );
    assert_eq!(
        effective.level_of(&groups(&["sales", "bi-readers"])),
        Some(Level::Edit)
    );
    assert_eq!(effective.level_of(&groups(&["other"])), None);
}

#[test]
fn rol_3_3_the_nearest_folder_that_gives_the_level_is_from() {
    let (top, folder) = (id("f_company"), id("f_sales"));
    let same = [grant("sales", Level::Edit)];
    let chain = [
        FolderGrants {
            id: &folder,
            grants: &same,
        },
        FolderGrants {
            id: &top,
            grants: &same,
        },
    ];
    let effective = Effective::of(&chain, &roles());
    assert_eq!(effective.grants()[0].from.as_str(), "f_sales");
}

#[test]
fn rol_3_4_con_17_3_a_group_of_readers_only_shows_at_most_view() {
    let (top, folder) = (id("f_company"), id("f_sales"));
    let top_grants = [
        grant("bi-readers", Level::Manage),
        grant("viewers", Level::Manage),
    ];
    let folder_grants = [grant("bi-readers", Level::View)];
    let chain = [
        FolderGrants {
            id: &folder,
            grants: &folder_grants,
        },
        FolderGrants {
            id: &top,
            grants: &top_grants,
        },
    ];
    let effective = Effective::of(&chain, &roles());
    let rows: Vec<(&str, Level, &str)> = effective
        .grants()
        .iter()
        .map(|row| (row.group.as_str(), row.level, row.from.as_str()))
        .collect();
    assert_eq!(
        rows,
        [
            ("bi-readers", Level::View, "f_sales"),
            ("viewers", Level::Manage, "f_company"),
        ]
    );
}

#[test]
fn rol_3_1_a_folder_without_grants_gives_no_access() {
    let folder = id("f_empty");
    let none: [Grant; 0] = [];
    let effective = Effective::of(
        &[FolderGrants {
            id: &folder,
            grants: &none,
        }],
        &roles(),
    );
    assert!(effective.grants().is_empty());
}
