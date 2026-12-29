//! The nine checks on signed tokens, in their order (SGN-1.2, SGN-3.6, SGN-3.9; test cases 3
//! and 4).

use ceyx_contracts::document::Node;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_crypto::JsonWebKeySet;

use super::tokens::{
    CARRIED_KEY, CHANGED_EVERY_CLAIM_WRONG, CHANGED_PAYLOAD, EVERY_CLAIM_WRONG, EXPIRED,
    NOT_AN_OBJECT, OTHER_AUDIENCE, OTHER_AUTHORIZED_PARTY, OTHER_ISSUER, OTHER_NONCE,
    SINGLE_AUDIENCE, SIXTEEN_KIB, SYMMETRIC, UNSIGNED, UNSIGNED_EVERY_CLAIM_WRONG, VALID,
    WITHOUT_SUBJECT,
};
use super::{after_now, expectations, issuer_keys, nonce};
use crate::attempt::SecretText;
use crate::id_token::{
    IdTokenCheck, IdTokenRefusal, MOST_TOKEN_BYTES, ValidatedIdToken, validate_id_token,
};

/// The outcome of validating `token` at the instant the tokens are made for.
fn validated(token: &str) -> Result<ValidatedIdToken, IdTokenRefusal> {
    let keys = issuer_keys();
    let nonce = nonce();
    validate_id_token(
        &SecretText::new(token.to_owned()),
        &expectations(&keys, &nonce, after_now(0, 0)),
    )
}

/// The check that refused `token`.
fn refused_by(token: &str) -> IdTokenCheck {
    validated(token).expect_err("refused").check()
}

#[test]
fn sgn_3_6_a_token_that_passes_the_nine_checks_is_validated() {
    let token = validated(VALID).expect("validated");
    assert_eq!(
        token.claim("sid"),
        Some(&Node::Text("provider-session-1".to_owned()))
    );
    assert_eq!(token.claim("absent"), None);
    validated(SINGLE_AUDIENCE).expect("validated");
}

#[test]
fn sgn_3_6_the_first_check_that_fails_ends_the_attempt_in_the_order_of_the_table() {
    assert_eq!(
        IdTokenCheck::IN_ORDER.map(IdTokenCheck::as_str),
        [
            "size_and_form",
            "algorithm",
            "signature",
            "issuer",
            "audience",
            "authorized_party",
            "times",
            "nonce",
            "subject"
        ]
    );
    let too_large = format!(
        "{UNSIGNED_EVERY_CLAIM_WRONG}{}",
        "A".repeat(MOST_TOKEN_BYTES)
    );
    assert_eq!(refused_by(&too_large), IdTokenCheck::SizeAndForm);
    assert_eq!(
        refused_by(UNSIGNED_EVERY_CLAIM_WRONG),
        IdTokenCheck::Algorithm
    );
    assert_eq!(
        refused_by(CHANGED_EVERY_CLAIM_WRONG),
        IdTokenCheck::Signature
    );
    assert_eq!(refused_by(EVERY_CLAIM_WRONG), IdTokenCheck::Issuer);
}

#[test]
fn sgn_3_6_a_refusal_is_cyx_sign_failed_and_names_the_check_never_the_token() {
    let refusal = validated(OTHER_NONCE).expect_err("refused");
    assert_eq!(refusal.failure(), Failure::new(ErrorCode::SIGN_FAILED));
    assert_eq!(refusal.check().as_str(), "nonce");
    let line = refusal.refusal();
    assert_eq!((line.name(), line.is_warning()), ("nonce", false));
    assert_eq!(line.said(), crate::attempt::ProviderSaid::default());
    let printed = format!("{refusal:?}");
    for part in OTHER_NONCE.split('.') {
        assert!(!printed.contains(part), "{printed}");
    }
    assert!(!printed.contains("another-nonce"), "{printed}");
    let printed = format!("{:?}", validated(VALID).expect("validated"));
    assert_eq!(printed, "ValidatedIdToken(..)");
}

#[test]
fn sgn_3_9_a_token_of_16_kib_passes_and_one_byte_more_is_refused() {
    assert_eq!(SIXTEEN_KIB.len(), MOST_TOKEN_BYTES);
    assert_eq!(MOST_TOKEN_BYTES, 16 * 1024);
    validated(SIXTEEN_KIB).expect("validated");
    let (signed, signature) = SIXTEEN_KIB.rsplit_once('.').expect("three parts");
    let one_more = format!("{signed}A.{signature}");
    assert_eq!(one_more.len(), MOST_TOKEN_BYTES + 1);
    assert_eq!(refused_by(&one_more), IdTokenCheck::SizeAndForm);
}

#[test]
fn sgn_3_9_test_case_4_a_token_of_17_kib_is_refused() {
    let (signed, signature) = SIXTEEN_KIB.rsplit_once('.').expect("three parts");
    let larger = format!("{signed}{}.{signature}", "A".repeat(1024));
    assert_eq!(larger.len(), 17 * 1024);
    assert_eq!(refused_by(&larger), IdTokenCheck::SizeAndForm);
}

#[test]
fn sgn_3_9_a_token_that_is_not_a_signed_jwt_in_compact_form_is_refused() {
    let (header, rest) = VALID.split_once('.').expect("three parts");
    let (payload, signature) = rest.split_once('.').expect("three parts");
    let not_compact = [
        String::new(),
        "not a token".to_owned(),
        format!("{header}.{payload}"),
        format!("{header}.{payload}.{signature}.{signature}"),
        format!("{header}.{payload}.{signature}="),
        format!("e30.{payload}.{signature}"),
        NOT_AN_OBJECT.to_owned(),
    ];
    for token in &not_compact {
        assert_eq!(refused_by(token), IdTokenCheck::SizeAndForm, "{token}");
    }
}

#[test]
fn sgn_3_6_test_case_3_none_a_symmetric_algorithm_and_a_carried_key_are_refused() {
    assert_eq!(refused_by(UNSIGNED), IdTokenCheck::Algorithm);
    assert_eq!(refused_by(SYMMETRIC), IdTokenCheck::Algorithm);
    assert_eq!(refused_by(CARRIED_KEY), IdTokenCheck::Signature);
    assert_eq!(refused_by(CHANGED_PAYLOAD), IdTokenCheck::Signature);
}

#[test]
fn sgn_3_6_a_refusal_says_when_the_key_of_the_token_is_not_among_the_keys() {
    let nonce = nonce();
    let no_keys = JsonWebKeySet::default();
    let refusal = validate_id_token(
        &SecretText::new(VALID.to_owned()),
        &expectations(&no_keys, &nonce, after_now(0, 0)),
    )
    .expect_err("refused");
    assert_eq!(refusal.check(), IdTokenCheck::Signature);
    assert!(refusal.key_unknown());
    let changed = validated(CHANGED_PAYLOAD).expect_err("refused");
    assert!(!changed.key_unknown());
}

#[test]
fn sgn_3_13_to_sgn_3_17_test_case_4_each_wrong_claim_is_refused_by_its_check() {
    assert_eq!(refused_by(OTHER_ISSUER), IdTokenCheck::Issuer);
    assert_eq!(refused_by(OTHER_AUDIENCE), IdTokenCheck::Audience);
    assert_eq!(
        refused_by(OTHER_AUTHORIZED_PARTY),
        IdTokenCheck::AuthorizedParty
    );
    assert_eq!(refused_by(EXPIRED), IdTokenCheck::Times);
    assert_eq!(refused_by(OTHER_NONCE), IdTokenCheck::Nonce);
    assert_eq!(refused_by(WITHOUT_SUBJECT), IdTokenCheck::Subject);
}

#[test]
fn sgn_3_16_a_token_of_another_attempt_is_refused() {
    let keys = issuer_keys();
    let other = SecretText::new("nonce-of-another-attempt".to_owned());
    let refusal = validate_id_token(
        &SecretText::new(VALID.to_owned()),
        &expectations(&keys, &other, after_now(0, 0)),
    )
    .expect_err("refused");
    assert_eq!(refusal.check(), IdTokenCheck::Nonce);
}

#[test]
fn sgn_1_2_no_refused_token_gives_a_validated_token() {
    for token in [
        UNSIGNED,
        SYMMETRIC,
        CARRIED_KEY,
        CHANGED_PAYLOAD,
        NOT_AN_OBJECT,
        EVERY_CLAIM_WRONG,
        OTHER_ISSUER,
        OTHER_AUDIENCE,
        OTHER_AUTHORIZED_PARTY,
        EXPIRED,
        OTHER_NONCE,
        WITHOUT_SUBJECT,
    ] {
        assert!(validated(token).is_err(), "{token}");
    }
}
