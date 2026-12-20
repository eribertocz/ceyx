//! The groups dashboards can be shared with, each with the name people see (CFG-1.7,
//! CFG-3.8, ROL-1.5).
//!
//! The first case of test case 9p, two names that are one name compared as CNV-4.2 says, is
//! not checked here: it is checked through Text (issue #610, the answer of the specification
//! author).

use super::{changed, effective, file, one, read_0_3_0, value};
use crate::{KeyPath, Registry, Value, schema_text};

/// The key of the shareable groups.
fn shareable_groups() -> KeyPath {
    KeyPath::parse("roles.shareable_groups").unwrap()
}

/// The findings of `roles.shareable_groups` written as `items`.
fn written(items: &str) -> Vec<(String, Vec<String>)> {
    let line = format!("shareable_groups = [{items}]");
    changed(&[("roles", &line)])
}

#[test]
fn cfg_3_8_rol_1_5_no_group_is_shareable_by_default() {
    assert_eq!(effective(&[])["roles"]["shareable_groups"], value("[]"));
    assert!(written("").is_empty(), "a written empty list is accepted");
}

#[test]
fn cfg_3_8_rol_1_5_each_shareable_group_has_the_name_people_see_in_its_order() {
    let line = "shareable_groups = [{ group = \"bi-sales\", name = \"Sales\" }, \
                { name = \"Finance\", group = \"bi-finance\" }]";
    let configuration = read_0_3_0(&file(&[("roles", line)])).unwrap();
    let groups: Vec<(&str, &str)> = configuration
        .list(&shareable_groups())
        .unwrap()
        .iter()
        .map(|item| match item {
            Value::ShareableGroup(shareable) => (shareable.group(), shareable.name()),
            _ => panic!("not a shareable group"),
        })
        .collect();
    assert_eq!(groups, [("bi-sales", "Sales"), ("bi-finance", "Finance")]);
    assert_eq!(
        effective(&[("roles", line)])["roles"]["shareable_groups"],
        value(
            "[{ group = \"bi-sales\", name = \"Sales\" }, \
             { group = \"bi-finance\", name = \"Finance\" }]"
        )
    );
}

#[test]
fn cfg_3_8_cfg_1_7_test_case_9p_an_item_holds_exactly_a_group_and_a_name() {
    let item = one("/roles/shareable_groups/0", &["group", "name"]);
    assert_eq!(written("{ group = \"bi-sales\" }"), item);
    assert_eq!(written("{ name = \"Sales\" }"), item);
    assert_eq!(
        written("{ group = \"bi-sales\", name = \"Sales\", color = \"red\" }"),
        item
    );
    assert_eq!(written("\"bi-sales\""), item);
    assert_eq!(written("{}"), item);
}

#[test]
fn cfg_3_8_cfg_1_7_the_group_and_the_name_have_their_forms() {
    assert_eq!(
        written("{ group = \"\", name = \"Sales\" }"),
        one("/roles/shareable_groups/0/group", &["1", "256"])
    );
    let long_group = format!("{{ group = \"{}\", name = \"Sales\" }}", "g".repeat(257));
    assert_eq!(
        written(&long_group),
        one("/roles/shareable_groups/0/group", &["1", "256"])
    );
    let longest_group = format!("{{ group = \"{}\", name = \"Sales\" }}", "g".repeat(256));
    assert!(written(&longest_group).is_empty());
    let long_name = format!("{{ group = \"bi-sales\", name = \"{}\" }}", "n".repeat(65));
    assert_eq!(
        written(&long_name),
        one("/roles/shareable_groups/0/name", &["1", "64"])
    );
    assert_eq!(
        written("{ group = 7, name = \"\" }"),
        [
            one("/roles/shareable_groups/0/group", &["1", "256"]),
            one("/roles/shareable_groups/0/name", &["1", "64"]),
        ]
        .concat()
    );
}

#[test]
fn cfg_3_8_no_two_items_have_one_group_a_finding_at_the_later_group() {
    let items = "{ group = \"bi-sales\", name = \"Sales\" }, \
                 { group = \"bi-finance\", name = \"Finance\" }, \
                 { group = \"bi-sales\", name = \"Sales of Europe\" }";
    assert_eq!(written(items), one("/roles/shareable_groups/2/group", &[]));
    let case_differs = "{ group = \"bi-sales\", name = \"Sales\" }, \
                        { group = \"BI-sales\", name = \"Other sales\" }";
    assert!(
        written(case_differs).is_empty(),
        "a group is compared by exact text (SGN-6.1)"
    );
}

#[test]
fn cfg_3_8_at_most_10000_shareable_groups() {
    let item = |index: usize| format!("{{ group = \"g{index}\", name = \"n{index}\" }}");
    let most: Vec<String> = (0..10_000).map(item).collect();
    assert!(written(&most.join(", ")).is_empty());
    let over: Vec<String> = (0..10_001).map(item).collect();
    assert_eq!(
        written(&over.join(", ")),
        one("/roles/shareable_groups", &["10000"])
    );
}

#[test]
fn cfg_3_8_the_schema_writes_a_shareable_group() {
    let schema = schema_text(&Registry::installation_0_3_0());
    let expected = "\"shareable_groups\":{\"default\":[],\"items\":{\"additionalProperties\":false,\
                    \"properties\":{\"group\":{\"maxLength\":256,\"minLength\":1,\"type\":\"string\"},\
                    \"name\":{\"maxLength\":64,\"minLength\":1,\"type\":\"string\"}},\
                    \"required\":[\"group\",\"name\"],\"type\":\"object\"},\"maxItems\":10000,\
                    \"type\":\"array\"}";
    assert!(schema.contains(expected), "{schema}");
}
