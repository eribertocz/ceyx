//! The person and their role before the session (SGN-1.2, SGN-3.7, SGN-3.8; test case 6).

use ceyx_contracts::document::Node;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_roles::{Groups, Role};

use super::tokens::{SINGLE_AUDIENCE, VALID};
use super::{ISSUER, grants, validated};
use crate::id_token::{NoRoleAtSignIn, is_list_of_texts, person_at_sign_in};

/// Every role given to one group of its own.
const EACH_ROLE: &str = "administrators = [\"bi-admins\"]\n\
                         authors = [\"bi-authors\"]\n\
                         readers = [\"everyone\"]";

#[test]
fn sgn_3_7_the_person_is_the_pair_of_the_issuer_and_sub() {
    let token = validated(VALID);
    let person =
        person_at_sign_in(&token, token.groups("groups"), &grants(EACH_ROLE)).expect("a role");
    assert_eq!(person.identity().issuer(), ISSUER);
    assert_eq!(person.identity().subject(), "a1b2c3d4-person-0002");
    let again = validated(VALID);
    let same =
        person_at_sign_in(&again, again.groups("groups"), &grants(EACH_ROLE)).expect("a role");
    assert_eq!(person.identity(), same.identity());
}

#[test]
fn sgn_3_8_the_role_is_worked_out_from_the_groups_of_the_token() {
    let token = validated(VALID);
    let groups = token.groups("groups");
    assert_eq!(
        groups.iter().collect::<Vec<_>>(),
        ["everyone", "bi-authors"]
    );
    let person = person_at_sign_in(&token, groups.clone(), &grants(EACH_ROLE)).expect("a role");
    assert_eq!(person.role(), Role::Author);
    assert_eq!(person.groups(), &groups);
    let readers = grants("readers = [\"everyone\"]");
    let person = person_at_sign_in(&token, groups, &readers).expect("a role");
    assert_eq!(person.role(), Role::Reader);
}

#[test]
fn sgn_3_8_test_case_6_a_person_in_no_configured_group_gets_cyx_sign_no_role() {
    let token = validated(VALID);
    let others = grants("readers = [\"finance\"]\nauthors = [\"Everyone\", \"bi-authors \"]");
    let refused = person_at_sign_in(&token, token.groups("groups"), &others);
    assert_eq!(refused, Err(NoRoleAtSignIn));
    assert_eq!(
        NoRoleAtSignIn.failure(),
        Failure::new(ErrorCode::SIGN_NO_ROLE)
    );
    assert_eq!(format!("{NoRoleAtSignIn:?}"), "NoRoleAtSignIn");
}

#[test]
fn sgn_12_2_sgn_6_3_the_claim_of_the_groups_is_stated_only_as_a_list_of_texts() {
    let list = |items: Vec<Node>| Some(Node::List(items));
    let text = || Node::Text("sales".to_owned());
    for (claim, is_stated) in [
        (list(vec![text(), text()]), true),
        (list(Vec::new()), true),
        (list(vec![text(), Node::Boolean(true)]), false),
        (Some(text()), false),
        (None, false),
    ] {
        assert_eq!(is_list_of_texts(claim.as_ref()), is_stated, "{claim:?}");
    }
    let token = validated(VALID);
    assert!(token.states_groups("groups"));
    assert!(!token.states_groups("iss") && !token.states_groups("absent"));
}

#[test]
fn sgn_3_8_a_token_without_the_groups_claim_gives_no_role() {
    let token = validated(SINGLE_AUDIENCE);
    assert!(token.groups("groups").is_empty());
    assert!(validated(VALID).groups("roles").is_empty());
    assert!(validated(VALID).groups("sid").is_empty());
    let refused = person_at_sign_in(&token, token.groups("groups"), &grants(EACH_ROLE));
    assert_eq!(refused, Err(NoRoleAtSignIn));
}

#[test]
fn sgn_1_2_nobody_is_signed_in_without_a_group_that_gives_a_role() {
    let token = validated(VALID);
    let nobody = grants("");
    for groups in [Groups::default(), token.groups("groups")] {
        assert_eq!(
            person_at_sign_in(&token, groups, &nobody),
            Err(NoRoleAtSignIn)
        );
    }
}

#[test]
fn sgn_3_21_the_sub_of_the_token_is_what_the_user_information_must_equal() {
    assert_eq!(validated(VALID).subject(), Some("a1b2c3d4-person-0002"));
}
