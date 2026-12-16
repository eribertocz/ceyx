//! The checks of a logout token (SGN-7.2, CON-45.7).

use ceyx_contracts::error::ErrorCode;
use ceyx_index::session::SessionPerson;

use super::super::{LogoutTarget, LogoutToken, read_logout_token};
use super::tokens::{
    EVENT_NOT_OBJECT, EXPIRED, NONE, OF_PERSON, OF_SID, OTHER_AUDIENCE, OTHER_AUTHORIZED_PARTY,
    OTHER_EVENT, OTHER_ISSUER, SID_NOT_TEXT, VALID, WITH_NONCE, WITHOUT_EVENTS, WITHOUT_JTI,
    WITHOUT_SUBJECT_AND_SID,
};
use super::{ISSUER, after_now, issuer_keys, logout_expectations, secret};
use crate::attempt::SecretText;
use crate::id_token::check_logout_token;

/// The target of `token`, read now, or the code of its refusal.
fn read(token: &SecretText) -> Result<(String, LogoutTarget), String> {
    let keys = issuer_keys();
    read_logout_token(token, &logout_expectations(&keys, after_now(0)))
        .map(|accepted| (accepted.jti, accepted.target))
        .map_err(|failure| failure.code_text().to_owned())
}

#[test]
fn sgn_7_2_a_logout_token_names_a_sid_or_else_a_person() {
    assert_eq!(
        read(&secret(VALID)),
        Ok((
            "logout-0001".to_owned(),
            LogoutTarget::Sid("provider-session-1".to_owned())
        ))
    );
    assert_eq!(
        read(&secret(OF_PERSON)),
        Ok((
            "logout-0002".to_owned(),
            LogoutTarget::Person(SessionPerson::new(
                ISSUER.to_owned(),
                "a1b2c3d4-person-0002".to_owned()
            ))
        ))
    );
    assert_eq!(
        read(&secret(OF_SID)),
        Ok((
            "logout-0003".to_owned(),
            LogoutTarget::Sid("provider-session-1".to_owned())
        ))
    );
}

#[test]
fn sgn_7_2_a_logout_token_is_not_checked_for_azp_or_typ() {
    assert!(read(&secret(OTHER_AUTHORIZED_PARTY)).is_ok());
}

#[test]
fn sgn_7_2_con_45_7_a_logout_token_that_fails_a_check_is_refused_with_token_invalid() {
    let mut oversized = String::from(VALID);
    oversized.push_str(&"A".repeat(16 * 1024 + 1 - VALID.len()));
    for (name, token) in [
        ("none", NONE.to_owned()),
        ("17 KiB", oversized),
        ("other aud", OTHER_AUDIENCE.to_owned()),
        ("other iss", OTHER_ISSUER.to_owned()),
        ("expired", EXPIRED.to_owned()),
        ("nonce", WITH_NONCE.to_owned()),
        ("no events", WITHOUT_EVENTS.to_owned()),
        ("event not an object", EVENT_NOT_OBJECT.to_owned()),
        ("other event", OTHER_EVENT.to_owned()),
        ("no jti", WITHOUT_JTI.to_owned()),
        ("no sub and no sid", WITHOUT_SUBJECT_AND_SID.to_owned()),
        ("sid not a text", SID_NOT_TEXT.to_owned()),
        ("not a JWT", "not-a-token".to_owned()),
    ] {
        assert_eq!(
            read(&SecretText::new(token)),
            Err(ErrorCode::SIGN_TOKEN_INVALID.as_str().to_owned()),
            "{name}"
        );
    }
}

#[test]
fn sgn_1_3_a_logout_token_shows_neither_its_jti_nor_whom_it_names_when_printed() {
    let person = SessionPerson::new(ISSUER.to_owned(), "a1b2c3d4-person-0002".to_owned());
    let mut token = LogoutToken {
        issuer: ISSUER.to_owned(),
        jti: "logout-0001".to_owned(),
        target: LogoutTarget::Sid("provider-session-1".to_owned()),
    };
    assert_eq!(format!("{token:?}"), "LogoutToken(..)");
    assert_eq!(format!("{:?}", token.target), "Sid(..)");
    token.target = LogoutTarget::Person(person);
    assert_eq!(format!("{:?}", token.target), "Person(..)");
    let keys = issuer_keys();
    let checked = check_logout_token(&secret(VALID), &logout_expectations(&keys, after_now(0)));
    assert_eq!(format!("{:?}", checked.unwrap()), "CheckedLogoutToken(..)");
}
