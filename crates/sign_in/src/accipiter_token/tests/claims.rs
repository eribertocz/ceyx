//! What a token says of itself.

use ceyx_clock_and_randomness::WallTime;

use super::{RESOURCE, claims, token};
use crate::accipiter_token::TokenRefusal;
use crate::accipiter_token::claims::check_claims;
use crate::attempt::SecretText;

/// Checks the token of `claims` at 1 000 seconds.
fn checked(claims: &str) -> Result<(), TokenRefusal> {
    let now = WallTime::from_unix_nanoseconds(1_000_000_000_000);
    check_claims(&token(claims), RESOURCE, now)
}

#[test]
fn sgn_5_2_a_token_for_accipiter_that_lives_an_hour_passes() {
    assert_eq!(checked(&claims(900, 4_500)), Ok(()));
    for audience in [
        r#""https://accipiter.example/""#,
        r#"["https://accipiter.example"]"#,
    ] {
        let claims = format!(r#"{{"aud":{audience},"iat":900.5,"exp":4500.5}}"#);
        assert_eq!(checked(&claims), Ok(()), "{audience}");
    }
}

#[test]
fn sgn_5_2_test_case_31_a_token_of_another_audience_fails() {
    for audience in [
        r#""https://accipiter.example.other""#,
        r#""https://accipiter.example//""#,
        "[]",
        "1",
    ] {
        let claims = format!(r#"{{"aud":{audience},"iat":900,"exp":1100}}"#);
        assert_eq!(checked(&claims), Err(TokenRefusal::Audience), "{audience}");
    }
    assert_eq!(
        checked(r#"{"iat":900,"exp":1100}"#),
        Err(TokenRefusal::Audience)
    );
}

#[test]
fn sgn_5_2_a_token_that_expired_or_lives_more_than_an_hour_fails() {
    assert_eq!(checked(&claims(900, 1_000)), Err(TokenRefusal::Expired));
    assert_eq!(checked(&claims(900, 1_001)), Ok(()));
    assert_eq!(checked(&claims(900, 4_501)), Err(TokenRefusal::TooLong));
    let far = format!(r#"{{"aud":"{RESOURCE}","iat":1e300,"exp":4500}}"#);
    assert_eq!(checked(&far), Err(TokenRefusal::TooLong));
}

#[test]
fn sgn_5_2_a_token_without_its_times_or_that_is_no_jws_fails() {
    let without = format!(r#"{{"aud":"{RESOURCE}","exp":1100}}"#);
    assert_eq!(checked(&without), Err(TokenRefusal::NotReadable));
    let now = WallTime::from_unix_nanoseconds(0);
    for text in ["opaque", "a.b", "a.!.c", "a.e30.c.d"] {
        let token = SecretText::new(text.to_owned());
        let refusal = check_claims(&token, RESOURCE, now);
        assert_eq!(refusal, Err(TokenRefusal::NotReadable), "{text}");
    }
}
