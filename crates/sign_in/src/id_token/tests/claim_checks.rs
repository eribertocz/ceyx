//! The six checks of the claims, each on its own (SGN-1.2, SGN-3.6, SGN-3.12 to SGN-3.17).

use ceyx_crypto::JsonWebKeySet;

use super::tokens::NOW_SECONDS;
use super::{CLIENT_ID, ISSUER, NONCE, after_now, expectations, nonce};
use crate::id_token::IdTokenCheck;
use crate::id_token::claim_checks::check_claims;
use crate::id_token::claims::Claims;

/// The claims of a token that passes, with `exp` 300 seconds after now, as JSON members.
fn passing() -> Vec<(&'static str, String)> {
    vec![
        ("iss", format!("\"{ISSUER}\"")),
        ("aud", format!("\"{CLIENT_ID}\"")),
        ("exp", (NOW_SECONDS + 300).to_string()),
        ("nonce", format!("\"{NONCE}\"")),
        ("sub", "\"a1b2c3d4-person-0002\"".to_owned()),
    ]
}

/// The passing claims with each of `changes` set to its JSON value, or left out when `None`.
fn with(changes: &[(&'static str, Option<&str>)]) -> Claims {
    let mut members = passing();
    for (name, value) in changes {
        members.retain(|(found, _)| found != name);
        if let Some(value) = value {
            members.push((name, (*value).to_owned()));
        }
    }
    let text = members
        .iter()
        .map(|(name, value)| format!("\"{name}\":{value}"))
        .collect::<Vec<_>>()
        .join(",");
    Claims::read(format!("{{{text}}}").as_bytes()).expect("a JSON object")
}

/// The outcome of the six checks on `claims`, `seconds` and `nanoseconds` after now.
fn checked_at(claims: &Claims, seconds: i64, nanoseconds: i128) -> Result<(), IdTokenCheck> {
    let keys = JsonWebKeySet::default();
    let nonce = nonce();
    check_claims(
        claims,
        &expectations(&keys, &nonce, after_now(seconds, nanoseconds)),
    )
}

/// The outcome of the six checks on the passing claims with `changes`, now.
fn checked(changes: &[(&'static str, Option<&str>)]) -> Result<(), IdTokenCheck> {
    checked_at(&with(changes), 0, 0)
}

/// Asserts that each JSON value of `values` for the claim `name` is refused by `check`.
fn assert_refused(name: &'static str, values: &[Option<&str>], check: IdTokenCheck) {
    for value in values {
        assert_eq!(checked(&[(name, *value)]), Err(check), "{name}: {value:?}");
    }
}

#[test]
fn sgn_3_6_the_six_checks_of_the_claims_run_in_their_order() {
    assert_eq!(checked(&[]), Ok(()));
    let wrong = [
        ("iss", Some("\"https://other.example.invalid\"")),
        ("aud", Some("\"another-client\"")),
        ("azp", Some("\"another-client\"")),
        ("exp", Some("1")),
        ("nonce", Some("\"another-nonce\"")),
        ("sub", None),
    ];
    let order = [
        IdTokenCheck::Issuer,
        IdTokenCheck::Audience,
        IdTokenCheck::AuthorizedParty,
        IdTokenCheck::Times,
        IdTokenCheck::Nonce,
        IdTokenCheck::Subject,
    ];
    for (first_wrong, check) in order.into_iter().enumerate() {
        assert_eq!(checked(&wrong[first_wrong..]), Err(check));
    }
}

#[test]
fn sgn_3_12_iss_equals_the_configured_issuer_by_exact_text() {
    let other = format!("\"{ISSUER}/\"");
    let upper = format!("\"{}\"", ISSUER.to_uppercase());
    let listed = format!("[\"{ISSUER}\"]");
    assert_refused(
        "iss",
        &[None, Some(&other), Some(&upper), Some(&listed), Some("7")],
        IdTokenCheck::Issuer,
    );
}

#[test]
fn sgn_3_13_aud_contains_the_client_identifier() {
    let alone = format!("[\"{CLIENT_ID}\"]");
    let among = format!("[\"another-client\",\"{CLIENT_ID}\"]");
    for audience in [&alone, &among] {
        assert_eq!(checked(&[("aud", Some(audience))]), Ok(()), "{audience}");
    }
    let with_a_number = format!("[\"{CLIENT_ID}\",7]");
    let longer = format!("\"{CLIENT_ID}-2\"");
    let nested = format!("[[\"{CLIENT_ID}\"]]");
    assert_refused(
        "aud",
        &[
            None,
            Some("\"another-client\""),
            Some("[]"),
            Some("[\"another-client\"]"),
            Some(&longer),
            Some(&with_a_number),
            Some(&nested),
            Some("true"),
        ],
        IdTokenCheck::Audience,
    );
}

#[test]
fn sgn_3_14_azp_when_present_equals_the_client_identifier() {
    let own = format!("\"{CLIENT_ID}\"");
    assert_eq!(checked(&[("azp", Some(&own))]), Ok(()));
    assert_eq!(checked(&[("azp", None)]), Ok(()));
    let listed = format!("[\"{CLIENT_ID}\"]");
    assert_refused(
        "azp",
        &[
            Some("\"another-client\""),
            Some("\"\""),
            Some(&listed),
            Some("7"),
        ],
        IdTokenCheck::AuthorizedParty,
    );
}

#[test]
fn sgn_3_15_exp_is_present_and_not_passed_with_60_seconds_of_tolerance() {
    assert_refused(
        "exp",
        &[None, Some("\"soon\""), Some("true"), Some("[]")],
        IdTokenCheck::Times,
    );
    let claims = with(&[]);
    assert_eq!(checked_at(&claims, 299, 999_999_999), Ok(()));
    assert_eq!(checked_at(&claims, 300, 0), Ok(()));
    assert_eq!(checked_at(&claims, 359, 999_999_999), Ok(()));
    assert_eq!(checked_at(&claims, 360, 0), Err(IdTokenCheck::Times));
    assert_eq!(checked_at(&claims, 4_000, 0), Err(IdTokenCheck::Times));
}

#[test]
fn sgn_3_15_iat_and_nbf_when_present_are_not_in_the_future_with_60_seconds_of_tolerance() {
    let ahead = |seconds: i64| (NOW_SECONDS + seconds).to_string();
    for name in ["iat", "nbf"] {
        for accepted in [ahead(-3_600), ahead(0), ahead(60)] {
            assert_eq!(checked(&[(name, Some(&accepted))]), Ok(()), "{name}");
        }
        let at_the_edge = with(&[(name, Some(&ahead(60)))]);
        assert_eq!(
            checked_at(&at_the_edge, -1, 999_999_999),
            Err(IdTokenCheck::Times),
            "{name}"
        );
        assert_refused(
            name,
            &[Some(&ahead(61)), Some(&ahead(3_600)), Some("\"now\"")],
            IdTokenCheck::Times,
        );
    }
}

#[test]
fn sgn_3_15_test_case_62_exactly_exp_plus_60_seconds_is_refused_and_iat_60_seconds_ahead_accepted()
{
    let claims = with(&[]);
    assert_eq!(checked_at(&claims, 360, 0), Err(IdTokenCheck::Times));
    let ahead = (NOW_SECONDS + 60).to_string();
    assert_eq!(checked(&[("iat", Some(&ahead))]), Ok(()));
}

#[test]
fn sgn_3_16_nonce_equals_the_nonce_of_the_attempt() {
    let listed = format!("[\"{NONCE}\"]");
    let longer = format!("\"{NONCE}-2\"");
    assert_refused(
        "nonce",
        &[
            None,
            Some("\"another-nonce\""),
            Some("\"\""),
            Some(&longer),
            Some(&listed),
            Some("7"),
        ],
        IdTokenCheck::Nonce,
    );
}

#[test]
fn sgn_3_17_sub_is_present_of_1_to_200_characters() {
    let quoted = |text: &str| format!("\"{text}\"");
    for accepted in ["a", &"a".repeat(200), &"ñ".repeat(200)] {
        assert_eq!(checked(&[("sub", Some(&quoted(accepted)))]), Ok(()));
    }
    assert_refused(
        "sub",
        &[
            None,
            Some("\"\""),
            Some(&quoted(&"a".repeat(201))),
            Some("7"),
            Some("[\"a\"]"),
        ],
        IdTokenCheck::Subject,
    );
}

#[test]
fn sgn_1_2_claims_that_are_not_read_as_a_json_object_are_no_claims() {
    for payload in ["", "[1]", "\"text\"", "{", "{\"sub\":\"a\",\"sub\":\"a\"}"] {
        assert!(Claims::read(payload.as_bytes()).is_none(), "{payload}");
    }
}
