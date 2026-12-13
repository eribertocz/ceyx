//! The groups claim: missing or not a list of texts gives no groups (SGN-6.3, test case 7).

use ceyx_contracts::document::{Node, SafeInteger};

use super::{grants, groups};
use crate::{Groups, NoRole, Role};

/// A text node.
fn text(value: &str) -> Node {
    Node::Text(value.to_owned())
}

#[test]
fn sgn_6_3_test_case_7_a_missing_groups_claim_gives_no_groups() {
    let none = Groups::from_claim(None);
    assert!(none.is_empty());
    assert_eq!(grants("readers = [\"Sales\"]").role_of(&none), Err(NoRole));
}

#[test]
fn sgn_6_3_test_case_7_a_groups_claim_that_is_not_a_list_of_texts_gives_no_groups() {
    let integer = Node::Integer(SafeInteger::new(7).expect("safe"));
    let claims = [
        text("Sales"),
        Node::Boolean(true),
        integer.clone(),
        Node::Object(vec![("Sales".to_owned(), text("Sales"))]),
        Node::List(vec![text("Sales"), integer]),
        Node::List(vec![text("Sales"), Node::List(vec![text("Sales")])]),
        Node::List(vec![Node::Object(Vec::new()), text("Sales")]),
    ];
    let configured = grants("readers = [\"Sales\"]");
    for claim in &claims {
        let found = Groups::from_claim(Some(claim));
        assert!(found.is_empty(), "{claim:?}");
        assert_eq!(configured.role_of(&found), Err(NoRole), "{claim:?}");
    }
}

#[test]
fn sgn_6_3_a_list_of_texts_gives_its_groups_as_written() {
    let found = groups(&["Sales", " Finance", "sales"]);
    assert_eq!(
        found.iter().collect::<Vec<_>>(),
        ["Sales", " Finance", "sales"]
    );
    assert!(groups(&[]).is_empty());
    assert_eq!(
        grants("readers = [\"Sales\"]").role_of(&found),
        Ok(Role::Reader)
    );
}
