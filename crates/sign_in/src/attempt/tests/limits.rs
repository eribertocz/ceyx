//! The limits of starting a sign-in (SGN-3.19).

use std::sync::Mutex;

use ceyx_contracts::error::Failure;

use super::{PUSHED, Setup, address};
use crate::attempt::{KeptPlace, StartLimits};

/// Starts an attempt from `192.0.2.<last>` and answers its failure, if any.
async fn start_from(setup: &Setup, last: u8) -> Option<Failure> {
    setup
        .attempts()
        .start(address(last), KeptPlace::start())
        .await
        .err()
}

/// The code and the wait of `failure`.
fn code_and_wait(failure: &Failure) -> (&'static str, u32) {
    (
        failure.code_text(),
        failure.retry_after_seconds().unwrap().get(),
    )
}

#[tokio::test]
async fn sgn_3_19_the_21st_start_in_a_minute_from_one_address_is_refused_and_stores_nothing() {
    let setup = Setup::new("");
    for _ in 0..20 {
        assert!(start_from(&setup, 1).await.is_none());
        setup.wait(1);
    }
    let names = setup.store.names();
    assert_eq!(names.len(), 20);
    let failure = start_from(&setup, 1).await.unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_SIGN_TOO_MANY_ATTEMPTS", 40));
    assert_eq!(setup.store.names(), names);
    assert!(start_from(&setup, 2).await.is_none());
    setup.wait(40);
    assert!(start_from(&setup, 1).await.is_none());
}

#[tokio::test]
async fn sgn_3_19_the_wait_is_rounded_up_to_a_whole_second() {
    let setup = Setup::new("");
    for _ in 0..20 {
        assert!(start_from(&setup, 1).await.is_none());
    }
    setup
        .clock
        .advance(std::time::Duration::from_millis(59_500));
    let failure = start_from(&setup, 1).await.unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_SIGN_TOO_MANY_ATTEMPTS", 1));
}

#[tokio::test]
async fn sgn_3_19_over_the_pending_attempts_a_start_is_refused_until_the_first_expires() {
    let mut setup = Setup::new("");
    setup.limits = Mutex::new(StartLimits::new(20, 2));
    assert!(start_from(&setup, 1).await.is_none());
    setup.wait(100);
    assert!(start_from(&setup, 2).await.is_none());
    let failure = start_from(&setup, 3).await.unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_SIGN_TOO_MANY_ATTEMPTS", 500));
    assert_eq!(setup.store.names().len(), 2);
    setup.wait(500);
    assert!(start_from(&setup, 3).await.is_none());
}

#[tokio::test]
async fn sgn_3_19_an_attempt_that_is_not_stored_is_not_pending() {
    let mut setup = Setup::new(&format!(
        r#","pushed_authorization_request_endpoint":"{PUSHED}""#
    ));
    setup.limits = Mutex::new(StartLimits::new(20, 1));
    let failure = start_from(&setup, 1).await.unwrap();
    assert_eq!(failure.code_text(), "CYX_SIGN_PROVIDER_UNAVAILABLE");
    setup
        .provider
        .answer(PUSHED, 201, r#"{"request_uri":"urn:example:1"}"#);
    assert!(start_from(&setup, 1).await.is_none());
}

#[tokio::test]
async fn sgn_3_19_test_case_52_the_wait_counts_from_the_oldest_start_of_the_window() {
    let setup = Setup::new("");
    for _ in 0..20 {
        assert!(start_from(&setup, 1).await.is_none());
        setup.clock.advance(std::time::Duration::from_millis(500));
    }
    let failure = start_from(&setup, 1).await.unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_SIGN_TOO_MANY_ATTEMPTS", 50));
    assert_eq!(setup.store.names().len(), 20);
}

#[tokio::test]
async fn sgn_3_19_limits_left_broken_by_a_failed_request_are_an_internal_failure() {
    let setup = Setup::new("");
    let poisoned = std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let _held = setup.limits.lock().unwrap();
                panic!("a request fails while it holds the limits");
            })
            .join()
    });
    assert!(poisoned.is_err());
    let failure = setup
        .attempts()
        .start(address(1), KeptPlace::start())
        .await
        .unwrap_err();
    assert_eq!(failure.code_text(), "CYX_INTERNAL");
    assert!(setup.store.names().is_empty());
}
