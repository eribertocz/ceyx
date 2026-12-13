//! The person and their role before the session (SGN-1.2, SGN-3.7, SGN-3.8; test case 6).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_roles::{Groups, Role};

use super::tokens::{SINGLE_AUDIENCE, VALID};
use super::{ISSUER, after_now, expectations, grants, issuer_keys, nonce};
use crate::attempt::SecretText;
use crate::id_token::{NoRoleAtSignIn, ValidatedIdToken, person_at_sign_in, validate_id_token};

/// Every role given to one group of its own.
const EACH_ROLE: &str = "administrators = [\"bi-admins\"]\n\
                         authors = [\"bi-authors\"]\n\
                         readers = [\"everyone\"]";

/// The validated claims of `token`.
fn validated(token: &str) -> ValidatedIdToken {
    let keys = issuer_keys();
    let nonce = nonce();
    validate_id_token(
        &SecretText::new(token.to_owned()),
        &expectations(&keys, &nonce, after_now(0, 0)),
    )
    .expect("validated")
}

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
