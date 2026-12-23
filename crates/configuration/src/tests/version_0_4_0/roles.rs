//! The roles by group of `roles.mapping` (REL-3.5).

use std::collections::BTreeMap;

use super::{changed, effective, file, findings, key, one, read_0_4_0, value};

/// The three roles, as a finding accepts them.
const ROLES: [&str; 3] = ["administrator", "author", "reader"];

/// The findings of `roles.mapping` written as `mapping`.
fn written(mapping: &str) -> Vec<(String, Vec<String>)> {
    changed(&[("roles", &format!("mapping = {mapping}"))])
}

#[test]
fn rel_3_5_a_group_has_the_role_the_mapping_gives_it() {
    let line = "mapping = { \"bi-admins\" = \"administrator\", \"Ventas\" = \"reader\" }";
    let configuration = read_0_4_0(&file(&[("roles", line)])).unwrap();
    assert_eq!(
        configuration.mapping(&key("roles.mapping")),
        Some(&BTreeMap::from([
            ("Ventas".to_owned(), "reader"),
            ("bi-admins".to_owned(), "administrator"),
        ]))
    );
    assert_eq!(
        effective(&[("roles", line)])["roles"]["mapping"],
        value("{ Ventas = \"reader\", bi-admins = \"administrator\" }")
    );
}

#[test]
fn rel_3_5_the_mapping_is_empty_by_default_and_a_table_of_its_own_is_the_same() {
    assert_eq!(effective(&[])["roles"]["mapping"], value("{}"));
    let table = format!(
        "{}\n[roles.mapping]\n\"bi-admins\" = \"author\"\n",
        file(&[])
    );
    assert!(findings(&table).is_empty());
}

#[test]
fn rel_3_5_a_role_that_is_not_one_of_the_three_is_refused_at_its_group() {
    assert_eq!(
        written("{ \"bi/ad~mins\" = \"admin\", sales = 7, readers = \"reader\" }"),
        [
            one("/roles/mapping/bi~1ad~0mins", &ROLES),
            one("/roles/mapping/sales", &ROLES),
        ]
        .concat()
    );
}

#[test]
fn rel_3_5_a_group_has_from_1_to_256_characters() {
    let longest = "g".repeat(256);
    assert!(written(&format!("{{ {longest} = \"reader\" }}")).is_empty());
    assert_eq!(
        written(&format!("{{ {longest}g = \"reader\" }}")),
        one(&format!("/roles/mapping/{longest}g"), &["1", "256"])
    );
    assert_eq!(
        written("{ \"\" = \"reader\" }"),
        one("/roles/mapping/", &["1", "256"])
    );
}

#[test]
fn rel_3_5_at_most_1000_groups_are_mapped() {
    let groups = |count: usize| {
        let items: Vec<String> = (0..count)
            .map(|index| format!("g{index} = \"reader\""))
            .collect();
        format!("{{ {} }}", items.join(", "))
    };
    assert!(written(&groups(1_000)).is_empty());
    assert_eq!(written(&groups(1_001)), one("/roles/mapping", &["1000"]));
    assert_eq!(written("[\"reader\"]"), one("/roles/mapping", &["1000"]));
}

#[test]
fn rel_3_5_no_group_needs_to_be_an_administrator() {
    assert!(written("{ everyone = \"reader\" }").is_empty());
}
