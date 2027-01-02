//! The brakes of SGN-5.7: test cases 33 and 34 of the sign-in.

use std::num::NonZeroU32;
use std::time::Duration;

use ceyx_contracts::error::ErrorClass;

use super::support::{ana, caller, neighbor, of_ceyx, started};
use crate::{Accipiter, BrakeShare, Caller, TokenStanding};

/// A caller whose token `token` was never sent, on a server whose share of the brake is `share`.
fn new_token(token: &str, share: u32) -> Caller {
    Caller {
        standing: TokenStanding::NotYetAccepted,
        brake: BrakeShare(NonZeroU32::new(share).unwrap()),
        ..caller(token)
    }
}

/// The case in which only the token `right` is good.
const ONE_TOKEN: &str = r#"{"people":{"ana":{"token":"right"}}}"#;

#[tokio::test]
async fn sgn_5_7_test_case_33_after_ten_refused_tokens_no_new_one_is_sent_for_a_minute() {
    let (laboratory, client, clock) = started();
    laboratory.case(ONE_TOKEN).await;
    for index in 0..10 {
        let wrong = new_token(&format!("wrong-{index}"), 10);
        let error = neighbor(client.capabilities(&wrong).await);
        assert_eq!(error.upstream.code, "ACC_IDN_TOKEN_INVALID");
        clock.advance(Duration::from_millis(500));
    }
    let right = new_token("right", 10);
    let failure = of_ceyx(client.capabilities(&right).await);
    assert_eq!(failure.code_text(), "CYX_SIGN_TOO_MANY_FAILURES");
    // The oldest is 5 s old: when it leaves the window there is room again.
    assert_eq!(failure.retry_after_seconds().unwrap().get(), 55);
    assert_eq!(laboratory.requests("capabilities").await, 10);
    assert_eq!(client.takes_new_tokens(right.brake), Err(failure));
    // A token Accipiter accepted goes on, and so does a call without one.
    assert!(client.capabilities(&caller("right")).await.outcome.is_ok());
    assert!(client.ready().await.outcome.is_ok());
    clock.advance(Duration::from_millis(54_999));
    assert!(client.capabilities(&right).await.outcome.is_err());
    clock.advance(Duration::from_millis(1));
    assert_eq!(client.takes_new_tokens(right.brake), Ok(()));
    assert!(client.capabilities(&right).await.outcome.is_ok());
}

#[tokio::test]
async fn sgn_5_7_adm_5_3_the_share_of_the_server_is_a_value_of_the_caller() {
    let (laboratory, client, _) = started();
    laboratory.case(ONE_TOKEN).await;
    for _ in 0..3 {
        neighbor(client.capabilities(&new_token("wrong", 4)).await);
    }
    // A server that joined made the share smaller than what was already refused.
    let failure = of_ceyx(client.capabilities(&new_token("right", 2)).await);
    assert_eq!(failure.class(), ErrorClass::TooManyRequests);
    assert_eq!(failure.retry_after_seconds().unwrap().get(), 60);
    let called = client.capabilities(&new_token("right", 4)).await;
    assert!(called.outcome.is_ok());
}

#[tokio::test]
async fn sgn_5_7_test_case_34_nothing_is_sent_while_accipiter_brakes() {
    let (laboratory, client, clock) = started();
    let code = "ACC_IDN_TOO_MANY_FAILURES";
    laboratory.refuses("capabilities", code, 30).await;
    let error = neighbor(client.capabilities(&ana()).await);
    assert_eq!(error.upstream.code, code);
    assert_eq!(error.class, ErrorClass::Unavailable);
    laboratory.case("{}").await;
    clock.advance(Duration::from_millis(100));
    let failure = of_ceyx(client.capabilities(&ana()).await);
    assert_eq!(failure.code_text(), "CYX_SIGN_ACCIPITER_BRAKED");
    assert_eq!(failure.class(), ErrorClass::Unavailable);
    assert_eq!(failure.retry_after_seconds().unwrap().get(), 30);
    for failure in [
        of_ceyx(client.ready().await),
        of_ceyx(client.receipt_keys().await),
    ] {
        assert_eq!(failure.code_text(), "CYX_SIGN_ACCIPITER_BRAKED");
    }
    assert_eq!(laboratory.requests("capabilities").await, 1);
    assert_eq!(laboratory.requests("readyz").await, 0);
    clock.advance(Duration::from_millis(29_900));
    assert!(client.capabilities(&ana()).await.outcome.is_ok());
}
