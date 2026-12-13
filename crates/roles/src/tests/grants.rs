//! Groups to roles: the configuration, closed by default, the highest role, exact text
//! (ROL-1.1 to ROL-1.4, SGN-6.1, SGN-6.2).

use super::{grants, groups};
use crate::{NoRole, Role};

/// Every role given to one group of its own.
const EACH_ROLE: &str = "administrators = [\"bi-admins\"]\n\
                         authors = [\"bi-authors\"]\n\
                         readers = [\"bi-readers\", \"Sales\"]";

#[test]
fn rol_1_1_the_role_comes_only_from_the_groups_the_provider_sends() {
    let configured = grants(EACH_ROLE);
    assert_eq!(
        configured.role_of(&groups(&["bi-authors"])),
        Ok(Role::Author)
    );
    assert_eq!(
        configured.role_of(&groups(&["bi-readers"])),
        Ok(Role::Reader)
    );
    assert_eq!(configured.role_of(&groups(&[])), Err(NoRole));
}

#[test]
fn rol_1_2_sgn_2_5_the_configuration_states_which_group_grants_which_role() {
    let configured = grants(EACH_ROLE);
    assert_eq!(
        configured.role_of(&groups(&["bi-admins"])),
        Ok(Role::Administrator)
    );
    assert_eq!(
        configured.role_of(&groups(&["bi-authors"])),
        Ok(Role::Author)
    );
    assert_eq!(configured.role_of(&groups(&["Sales"])), Ok(Role::Reader));
    let swapped = grants("administrators = [\"bi-authors\"]\nreaders = [\"bi-admins\"]");
    assert_eq!(
        swapped.role_of(&groups(&["bi-authors"])),
        Ok(Role::Administrator)
    );
    assert_eq!(swapped.role_of(&groups(&["bi-admins"])), Ok(Role::Reader));
}

#[test]
fn rol_1_3_whoever_is_in_no_configured_group_does_not_get_in() {
    let configured = grants(EACH_ROLE);
    assert_eq!(
        configured.role_of(&groups(&["Finance", "Staff"])),
        Err(NoRole)
    );
    assert_eq!(configured.role_of(&groups(&[])), Err(NoRole));
    let none_configured = grants("");
    for group in ["bi-admins", "bi-authors", "bi-readers"] {
        assert_eq!(
            none_configured.role_of(&groups(&[group])),
            Err(NoRole),
            "{group}"
        );
    }
}

#[test]
fn rol_1_4_sgn_6_2_the_highest_role_among_the_groups_applies() {
    let configured = grants(EACH_ROLE);
    assert_eq!(
        configured.role_of(&groups(&["bi-readers", "bi-admins", "bi-authors"])),
        Ok(Role::Administrator)
    );
    assert_eq!(
        configured.role_of(&groups(&["Sales", "bi-authors", "Finance"])),
        Ok(Role::Author)
    );
    let shared = grants("authors = [\"Sales\"]\nreaders = [\"Sales\"]");
    assert_eq!(shared.role_of(&groups(&["Sales"])), Ok(Role::Author));
}

#[test]
fn sgn_6_1_a_group_is_matched_by_exact_text() {
    let configured = grants("authors = [\"bi-authors\", \"/company/bi\"]");
    assert_eq!(
        configured.role_of(&groups(&["bi-authors"])),
        Ok(Role::Author)
    );
    assert_eq!(
        configured.role_of(&groups(&["/company/bi"])),
        Ok(Role::Author)
    );
    for near in [
        "BI-Authors",
        " bi-authors",
        "bi-authors ",
        "bi",
        "company/bi",
        "/company/bi/",
    ] {
        assert_eq!(
            configured.role_of(&groups(&[near])),
            Err(NoRole),
            "{near:?}"
        );
    }
}

#[test]
fn sgn_6_2_sgn_4_3_test_case_8_a_person_removed_from_their_group_has_no_role_at_renewal() {
    let configured = grants(EACH_ROLE);
    assert_eq!(
        configured.role_of(&groups(&["bi-authors"])),
        Ok(Role::Author)
    );
    assert_eq!(configured.role_of(&groups(&["Staff"])), Err(NoRole));
    assert_eq!(
        configured.role_of(&groups(&["bi-admins", "Sales"])),
        Ok(Role::Administrator)
    );
    assert_eq!(configured.role_of(&groups(&["Sales"])), Ok(Role::Reader));
}
