//! The check of a new token by Accipiter.

use std::num::NonZeroU32;
use std::sync::Arc;

use ceyx_accipiter_client::BrakeShare;
use ceyx_clock_and_randomness::{ManualClock, WallTime};
use ceyx_contracts::generated::ErrorUpstreamClass;

use super::{RESOURCE, Says, Told, braked, claims, token};
use crate::accipiter_token::{
    AccipiterTokens, CheckedToken, NoAccipiter, TokenAcceptance, TokenCheck, TokenRefusal, no_data,
};
use crate::attempt::SecretText;

/// The check against `accipiter`, at 1 000 seconds.
fn check(accipiter: &Arc<Told>) -> TokenCheck {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(1_000_000_000_000));
    let share = || BrakeShare(NonZeroU32::new(10).unwrap());
    let accipiter = Arc::clone(accipiter) as _;
    TokenCheck::new(accipiter, RESOURCE.to_owned(), Arc::new(clock), share)
}

/// A token that passes the checks of its claims.
fn good() -> SecretText {
    token(&claims(900, 1_200))
}

#[tokio::test]
async fn sgn_5_2_test_case_31_a_token_that_lacks_accipiter_is_never_sent() {
    let accipiter = Arc::new(Told::default());
    let other = token(r#"{"aud":"other","iat":900,"exp":1200}"#);
    let checked = check(&accipiter).check(&other).await.unwrap();
    assert_eq!(checked.acceptance, TokenAcceptance::Refused);
    assert_eq!(checked.refusal, Some(TokenRefusal::Audience));
    assert!(accipiter.sent.lock().unwrap().is_empty());
    assert_eq!(no_data().code_text(), "CYX_SIGN_ACCIPITER_AUDIENCE");
}

#[tokio::test]
async fn sgn_5_2_test_case_32_any_answer_but_invalid_token_means_accepted() {
    let says = [
        Says::Yes,
        Says::Error("ACC_NOT_YET_AVAILABLE", ErrorUpstreamClass::NotImplemented),
        Says::Error("ACC_IDN_TOKEN_INVALID", ErrorUpstreamClass::Unauthenticated),
        Says::Error("ACC_IDN_TOO_MANY_FAILURES", ErrorUpstreamClass::RateLimited),
        Says::Nothing,
    ];
    let accipiter = Arc::new(Told::of(says));
    let check = check(&accipiter);
    let accepted = CheckedToken {
        acceptance: TokenAcceptance::Accepted,
        refusal: None,
    };
    assert_eq!(check.check(&good()).await, Ok(accepted));
    assert_eq!(check.check(&good()).await, Ok(accepted), "501");
    let refused = CheckedToken::refused(TokenRefusal::ByAccipiter);
    assert_eq!(check.check(&good()).await, Ok(refused));
    assert_eq!(check.check(&good()).await, Ok(CheckedToken::default()));
    assert_eq!(check.check(&good()).await, Ok(CheckedToken::default()));
    assert_eq!(accipiter.sent.lock().unwrap().len(), 5, "each asked once");
}

#[tokio::test]
async fn sgn_5_7_test_case_33_a_new_token_waits_while_the_brake_is_on() {
    let accipiter = Arc::new(Told::of([Says::Braked]));
    let check = check(&accipiter);
    assert_eq!(check.takes_new(), Err(braked()));
    assert_eq!(check.check(&good()).await, Err(braked()));
    assert!(accipiter.sent.lock().unwrap().is_empty());
    assert_eq!(check.takes_new(), Ok(()));
}

#[tokio::test]
async fn sgn_5_2_without_an_accipiter_nothing_is_known_of_a_token() {
    assert_eq!(NoAccipiter.takes_new(), Ok(()));
    assert_eq!(
        NoAccipiter.check(&good()).await,
        Ok(CheckedToken::default())
    );
}

#[test]
fn sgn_5_2_each_reason_has_its_line_and_the_name_of_an_acceptance_is_read_back() {
    let refusals = [
        TokenRefusal::NotReadable,
        TokenRefusal::Audience,
        TokenRefusal::Expired,
        TokenRefusal::TooLong,
        TokenRefusal::ByAccipiter,
    ];
    let events: std::collections::BTreeSet<_> = refusals.map(TokenRefusal::event).into();
    assert_eq!(events.len(), refusals.len());
    for refusal in refusals {
        refusal.log(None);
        refusal.log(Some(uuid::Uuid::nil()));
    }
    for acceptance in [
        TokenAcceptance::Unknown,
        TokenAcceptance::Accepted,
        TokenAcceptance::Refused,
        TokenAcceptance::RefusedInUse,
    ] {
        assert_eq!(TokenAcceptance::of(acceptance.name()), acceptance);
    }
    assert_eq!(TokenAcceptance::of(Some("later")), TokenAcceptance::Unknown);
}
