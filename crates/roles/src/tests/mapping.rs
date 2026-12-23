//! The roles `roles.mapping` gives, beside those of the lists (REL-3.5).

use super::{grants_0_4_0, groups};
use crate::{NoRole, Role};

/// The role of a person in `group` alone, with the table `roles` holding `roles`.
fn role(roles: &str, group: &str) -> Result<Role, NoRole> {
    grants_0_4_0(roles).role_of(&groups(&[group]))
}

#[test]
fn rel_3_5_the_mapping_gives_each_role_to_its_groups() {
    let mapping = "mapping = { admins = \"administrator\", makers = \"author\", Ventas = \"reader\", \
                   staff = \"reader\" }";
    assert_eq!(role(mapping, "admins"), Ok(Role::Administrator));
    assert_eq!(role(mapping, "makers"), Ok(Role::Author));
    assert_eq!(role(mapping, "Ventas"), Ok(Role::Reader));
    assert_eq!(role(mapping, "staff"), Ok(Role::Reader));
    assert_eq!(role(mapping, "ventas"), Err(NoRole), "exact text (SGN-6.1)");
}

#[test]
fn rel_3_5_test_case_11_a_group_in_a_list_and_in_the_mapping_has_both_roles() {
    let author = "authors = [\"makers\"]\nmapping = { makers = \"reader\" }";
    assert_eq!(role(author, "makers"), Ok(Role::Author));
    assert!(!grants_0_4_0(author).only_reader("makers"));
    let administrator = "authors = [\"makers\"]\nmapping = { makers = \"administrator\" }";
    assert_eq!(role(administrator, "makers"), Ok(Role::Administrator));
    assert!(grants_0_4_0("mapping = { makers = \"reader\" }").only_reader("makers"));
}

#[test]
fn rel_3_5_the_lists_still_give_their_roles() {
    let both = "readers = [\"staff\"]\nmapping = { makers = \"author\" }";
    assert_eq!(role(both, "staff"), Ok(Role::Reader));
    assert_eq!(role(both, "makers"), Ok(Role::Author));
}
