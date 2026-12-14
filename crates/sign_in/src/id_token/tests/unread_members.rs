//! Members no check and no rule reads, and the times with a fraction (SGN-3.6, SGN-3.15;
//! test cases 57 and 62).

use ceyx_contracts::document::{AccipiterValue, Node};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_crypto::JsonWebKeySet;

use super::tokens::{FRACTIONAL_EXPIRY, NOW_SECONDS, REPEATED_SUBJECT, UNREAD_MEMBERS};
use super::{after_now, expectations, issuer_keys, nonce};
use crate::attempt::SecretText;
use crate::id_token::claim_checks::check_claims;
use crate::id_token::claims::Claims;
use crate::id_token::{IdTokenCheck, IdTokenRefusal, ValidatedIdToken, validate_id_token};

/// The outcome of validating `token`, `seconds` and `nanoseconds` after the instant the tokens
/// are made for.
fn validated_at(
    token: &str,
    seconds: i64,
    nanoseconds: i128,
) -> Result<ValidatedIdToken, IdTokenRefusal> {
    let keys = issuer_keys();
    let nonce = nonce();
    validate_id_token(
        &SecretText::new(token.to_owned()),
        &expectations(&keys, &nonce, after_now(seconds, nanoseconds)),
    )
}

/// The claims of the token that passes with the times `times`, as JSON members.
fn claims_with_times(times: &str) -> Claims {
    let payload = format!(
        "{{\"iss\":\"https://login.example.invalid/tenant\",\"aud\":\"ceyx-web\",\
         \"nonce\":\"nonce-of-the-attempt\",\"sub\":\"a1b2c3d4-person-0002\",{times}}}"
    );
    Claims::read(payload.as_bytes()).expect("a JSON object")
}

/// The outcome of the checks of the claims on `claims`, `seconds` and `nanoseconds` after now.
fn checked_at(claims: &Claims, seconds: i64, nanoseconds: i128) -> Result<(), IdTokenCheck> {
    let keys = JsonWebKeySet::default();
    let nonce = nonce();
    check_claims(
        claims,
        &expectations(&keys, &nonce, after_now(seconds, nanoseconds)),
    )
}

#[test]
fn sgn_3_6_test_case_57_members_no_check_reads_may_hold_null_a_fraction_or_an_object() {
    let token = validated_at(UNREAD_MEMBERS, 0, 0).expect("validated");
    assert_eq!(
        token.claim("middle_name"),
        Some(&Node::Value(AccipiterValue::Null))
    );
    assert!(matches!(
        token.claim("updated_at"),
        Some(Node::Value(AccipiterValue::Number(_)))
    ));
    assert!(matches!(token.claim("address"), Some(Node::Object(_))));
}

#[test]
fn sgn_3_6_test_case_57_a_payload_with_the_name_sub_twice_fails_the_sign_in() {
    let refusal = validated_at(REPEATED_SUBJECT, 0, 0).expect_err("refused");
    assert_eq!(refusal.check(), IdTokenCheck::SizeAndForm);
    assert_eq!(refusal.failure(), Failure::new(ErrorCode::SIGN_FAILED));
}

#[test]
fn sgn_3_6_a_null_or_a_fraction_where_a_check_reads_a_text_fails_that_check() {
    let expiry = (NOW_SECONDS + 300).to_string();
    let passing = [
        ("iss", "\"https://login.example.invalid/tenant\""),
        ("aud", "\"ceyx-web\""),
        ("exp", expiry.as_str()),
        ("nonce", "\"nonce-of-the-attempt\""),
        ("sub", "\"a1b2c3d4-person-0002\""),
    ];
    let cases = [
        ("iss", "null", IdTokenCheck::Issuer),
        ("aud", "null", IdTokenCheck::Audience),
        ("azp", "null", IdTokenCheck::AuthorizedParty),
        ("exp", "null", IdTokenCheck::Times),
        ("nonce", "0.5", IdTokenCheck::Nonce),
        ("sub", "null", IdTokenCheck::Subject),
    ];
    for (name, value, check) in cases {
        let members: Vec<String> = passing
            .iter()
            .filter(|(passing_name, _)| *passing_name != name)
            .chain(std::iter::once(&(name, value)))
            .map(|(member, json)| format!("\"{member}\":{json}"))
            .collect();
        let payload = format!("{{{}}}", members.join(","));
        let claims = Claims::read(payload.as_bytes()).expect("a JSON object");
        assert_eq!(checked_at(&claims, 0, 0), Err(check), "{name}: {value}");
    }
}

#[test]
fn sgn_3_15_test_case_62_exp_with_a_fraction_is_compared_exactly() {
    validated_at(FRACTIONAL_EXPIRY, 0, 0).expect("validated");
    let claims = claims_with_times(&format!("\"exp\":{}.5", NOW_SECONDS + 300));
    assert_eq!(checked_at(&claims, 360, 499_999_999), Ok(()));
    assert_eq!(
        checked_at(&claims, 360, 500_000_000),
        Err(IdTokenCheck::Times)
    );
    assert_eq!(
        validated_at(FRACTIONAL_EXPIRY, 360, 499_999_999).map(|_| ()),
        Ok(())
    );
    assert_eq!(
        validated_at(FRACTIONAL_EXPIRY, 360, 500_000_000).map_err(IdTokenRefusal::check),
        Err(IdTokenCheck::Times)
    );
}

#[test]
fn sgn_3_15_iat_and_nbf_with_a_fraction_are_compared_exactly() {
    for name in ["iat", "nbf"] {
        let expiry = NOW_SECONDS + 300;
        let claims = claims_with_times(&format!(
            "\"exp\":{expiry},\"{name}\":{}.25",
            NOW_SECONDS + 60
        ));
        assert_eq!(checked_at(&claims, 0, 250_000_000), Ok(()), "{name}");
        assert_eq!(
            checked_at(&claims, 0, 249_999_999),
            Err(IdTokenCheck::Times),
            "{name}"
        );
    }
}

#[test]
fn sgn_3_15_a_time_of_any_magnitude_is_compared_without_overflow() {
    let cases = [
        ("\"exp\":1e300", Ok(())),
        ("\"exp\":-1e300", Err(IdTokenCheck::Times)),
        ("\"exp\":5e-324", Err(IdTokenCheck::Times)),
        ("\"exp\":-0.0", Err(IdTokenCheck::Times)),
        ("\"exp\":1e300,\"iat\":1e300", Err(IdTokenCheck::Times)),
        ("\"exp\":1e300,\"nbf\":-1e300", Ok(())),
        ("\"exp\":1e300,\"iat\":5e-324", Ok(())),
        ("\"exp\":9007199254740993,\"iat\":-9007199254740993", Ok(())),
    ];
    for (times, outcome) in cases {
        assert_eq!(
            checked_at(&claims_with_times(times), 0, 0),
            outcome,
            "{times}"
        );
    }
}
