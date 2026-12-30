//! The provider's keys and their refresh (SGN-2.2).

use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
use ceyx_crypto::JsonWebKeySet;

use super::fakes::FakeProvider;
use super::{KEYS_ADDRESS, START_NANOSECONDS, metadata};
use crate::attempt::{KEYS_LONGEST_KEPT, ProviderKeys, UNKNOWN_KEY_PAUSE};

#[tokio::test]
async fn sgn_2_2_the_keys_are_read_again_after_24_hours_and_30_seconds_for_an_unknown_key() {
    let provider = FakeProvider::default();
    provider.answer(KEYS_ADDRESS, 200, r#"{"keys":[]}"#);
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS));
    let keys = ProviderKeys::read(&provider, &metadata(""), &clock)
        .await
        .unwrap();
    assert_eq!(provider.requests()[0].address, KEYS_ADDRESS);
    assert_eq!(keys.set(), &JsonWebKeySet::default());
    assert!(!keys.may_refresh_for_unknown_key(clock.monotonic()));
    clock.advance(Duration::from_secs(29));
    assert!(!keys.may_refresh_for_unknown_key(clock.monotonic()));
    clock.advance(Duration::from_secs(1));
    assert!(keys.may_refresh_for_unknown_key(clock.monotonic()));
    assert!(!keys.must_refresh(clock.monotonic()));
    clock.advance(Duration::from_secs(24 * 60 * 60 - 30));
    assert!(keys.must_refresh(clock.monotonic()));
    assert_eq!(KEYS_LONGEST_KEPT, Duration::from_hours(24));
    assert_eq!(UNKNOWN_KEY_PAUSE, Duration::from_secs(30));
}

#[tokio::test]
async fn sgn_2_2_keys_that_cannot_be_read_leave_the_provider_unavailable() {
    for (status, body) in [(200, r#"{"no_keys":[]}"#), (301, ""), (404, "")] {
        let provider = FakeProvider::default();
        provider.answer(KEYS_ADDRESS, status, body);
        let clock = ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS));
        let Err(failure) = ProviderKeys::read(&provider, &metadata(""), &clock).await else {
            panic!("keys read");
        };
        assert_eq!(
            failure.failure().code_text(),
            "CYX_SIGN_PROVIDER_UNAVAILABLE"
        );
    }
}
