//! The unit tests of the port and of its test implementation (ENG-4.1, ENG-4.2).

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use uuid::{Uuid, Version};

use crate::{
    Clock, ManualClock, Period, ScriptedRandomness, SystemClock, TimeLimitExpired, WallTime, every,
    new_identifier, random_bytes, within,
};

const START_NANOSECONDS: i128 = 1_700_000_000_000_000_000;
/// 2027-01-11T09:00:00Z in nanoseconds since 1970.
const IDENTIFIER_INSTANT_NANOSECONDS: i128 = 1_799_658_000_000_000_000;

fn poll_once<F: Future + ?Sized>(future: Pin<&mut F>) -> Poll<F::Output> {
    future.poll(&mut Context::from_waker(Waker::noop()))
}

fn seconds(count: u64) -> Duration {
    Duration::from_secs(count)
}

fn clock_at_start() -> ManualClock {
    ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS))
}

#[test]
fn eng_4_2_advance_moves_wall_time_and_monotonic_clock_together() {
    let clock = clock_at_start();
    let start = clock.monotonic();
    clock.advance(seconds(1));
    assert_eq!(
        clock.wall_time().unix_nanoseconds(),
        START_NANOSECONDS + 1_000_000_000
    );
    assert_eq!(clock.monotonic().duration_since(start), Some(seconds(1)));
}

#[test]
fn eng_4_2_set_wall_time_leaves_monotonic_clock_unchanged() {
    let clock = clock_at_start();
    let start = clock.monotonic();
    let earlier = (clock.wall_time() - seconds(3600)).unwrap_or(clock.wall_time());
    clock.set_wall_time(earlier);
    assert_eq!(
        clock.wall_time().unix_nanoseconds(),
        START_NANOSECONDS - 3_600_000_000_000
    );
    assert_eq!(
        clock.monotonic().duration_since(start),
        Some(Duration::ZERO)
    );
}

#[test]
fn eng_4_2_sleeps_end_in_order_of_their_deadline() {
    let clock = clock_at_start();
    let mut long = clock.sleep(seconds(5));
    let mut short = clock.sleep(seconds(2));
    assert!(poll_once(Pin::new(&mut long)).is_pending());
    assert!(poll_once(Pin::new(&mut short)).is_pending());
    clock.advance(seconds(2));
    assert!(poll_once(Pin::new(&mut short)).is_ready());
    assert!(poll_once(Pin::new(&mut long)).is_pending());
    clock.advance(seconds(3));
    assert!(poll_once(Pin::new(&mut long)).is_ready());
}

#[test]
fn eng_4_2_sleep_of_zero_is_ready_at_once() {
    let clock = clock_at_start();
    assert!(poll_once(Pin::new(&mut clock.sleep(Duration::ZERO))).is_ready());
}

#[test]
fn eng_4_2_within_expires_when_the_limit_passes_first() {
    let clock = clock_at_start();
    let work = clock.sleep(seconds(30));
    let mut limited = pin!(within(&clock, seconds(10), work));
    assert!(poll_once(limited.as_mut()).is_pending());
    clock.advance(seconds(10));
    assert_eq!(
        poll_once(limited.as_mut()),
        Poll::Ready(Err(TimeLimitExpired))
    );
}

#[test]
fn eng_4_2_within_gives_the_value_of_work_that_ends_first() {
    let clock = clock_at_start();
    let sleep = clock.sleep(seconds(3));
    let mut limited = pin!(within(&clock, seconds(10), async move {
        sleep.await;
        42
    }));
    assert!(poll_once(limited.as_mut()).is_pending());
    clock.advance(seconds(3));
    assert_eq!(poll_once(limited.as_mut()), Poll::Ready(Ok(42)));
}

#[test]
fn eng_4_2_within_gives_the_work_a_tie() {
    let clock = clock_at_start();
    let sleep = clock.sleep(seconds(10));
    let mut limited = pin!(within(&clock, seconds(10), async move {
        sleep.await;
        7
    }));
    assert!(poll_once(limited.as_mut()).is_pending());
    clock.advance(seconds(10));
    assert_eq!(poll_once(limited.as_mut()), Poll::Ready(Ok(7)));
}

#[test]
fn eng_4_2_a_late_tick_is_not_made_up() {
    let clock = clock_at_start();
    let Some(period) = Period::new(seconds(30)) else {
        panic!("a period of 30 s is not zero");
    };
    let mut interval = every(&clock, period);
    clock.advance(seconds(95));
    assert!(poll_once(pin!(interval.tick())).is_ready());
    let mut second = Box::pin(interval.tick());
    assert!(poll_once(second.as_mut()).is_pending());
    clock.advance(seconds(24));
    assert!(poll_once(second.as_mut()).is_pending());
    clock.advance(seconds(1));
    assert!(poll_once(second.as_mut()).is_ready());
}

#[test]
fn eng_4_2_ticks_fall_on_the_grid_of_the_period() {
    let clock = clock_at_start();
    let Some(period) = Period::new(seconds(30)) else {
        panic!("a period of 30 s is not zero");
    };
    let mut interval = every(&clock, period);
    let mut first = Box::pin(interval.tick());
    assert!(poll_once(first.as_mut()).is_pending());
    clock.advance(seconds(29));
    assert!(poll_once(first.as_mut()).is_pending());
    clock.advance(seconds(1));
    assert!(poll_once(first.as_mut()).is_ready());
    drop(first);
    let mut second = Box::pin(interval.tick());
    clock.advance(seconds(29));
    assert!(poll_once(second.as_mut()).is_pending());
    clock.advance(seconds(1));
    assert!(poll_once(second.as_mut()).is_ready());
}

#[test]
fn eng_4_2_zero_period_is_not_representable_and_a_grid_point_beyond_the_clock_is_never_reached() {
    assert_eq!(Period::new(Duration::ZERO), None);
    let clock = clock_at_start();
    let Some(period) = Period::new(Duration::MAX) else {
        panic!("the largest duration is not zero");
    };
    let mut interval = every(&clock, period);
    let mut tick = Box::pin(interval.tick());
    assert!(poll_once(tick.as_mut()).is_pending());
    clock.advance(seconds(1));
    assert!(poll_once(tick.as_mut()).is_pending());
    drop(tick);
    clock.advance(seconds(1));
    let mut again = Box::pin(interval.tick());
    assert!(poll_once(again.as_mut()).is_pending());
}

fn identifier_clock() -> ManualClock {
    ManualClock::new(WallTime::from_unix_nanoseconds(
        IDENTIFIER_INSTANT_NANOSECONDS,
    ))
}

#[test]
fn eng_4_1_same_clock_and_randomness_give_the_same_identifier() {
    let clock = identifier_clock();
    let randomness = ScriptedRandomness::new((0x00..=0x09).collect());
    let identifier = new_identifier(&clock, &randomness);
    let expected = Uuid::from_u128(0x01a3_03f9_ce80_7001_8203_0405_0607_0809);
    assert_eq!(identifier, Ok(expected));
    assert_eq!(expected.get_version(), Some(Version::SortRand));
    assert_eq!(expected.as_u128() >> 80, 1_799_658_000_000);
}

#[test]
fn eng_4_1_two_identifiers_differ_and_are_reproducible() {
    let make_two = || {
        let clock = identifier_clock();
        let randomness = ScriptedRandomness::new((0x00..=0x13).collect());
        (
            new_identifier(&clock, &randomness),
            new_identifier(&clock, &randomness),
        )
    };
    let (first, second) = make_two();
    assert_ne!(first, second);
    assert_eq!(
        second,
        Ok(Uuid::from_u128(0x01a3_03f9_ce80_7a0b_8c0d_0e0f_1011_1213))
    );
    assert_eq!(make_two(), (first, second));
}

#[test]
fn eng_4_2_scripted_randomness_fails_when_its_bytes_run_out() {
    let randomness = ScriptedRandomness::new(vec![1, 2, 3, 4]);
    let result = random_bytes::<8>(&randomness);
    assert_eq!(
        result.map_err(|failure| failure.code_text()),
        Err("CYX_INTERNAL")
    );
}

#[test]
fn eng_4_2_scripted_randomness_gives_its_bytes_in_order() {
    let randomness = ScriptedRandomness::new(vec![1, 2, 3, 4]);
    assert_eq!(random_bytes::<2>(&randomness), Ok([1, 2]));
    assert_eq!(random_bytes::<2>(&randomness), Ok([3, 4]));
}

#[test]
fn eng_4_2_identifier_before_1970_is_an_internal_failure() {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(-1));
    let randomness = ScriptedRandomness::new((0x00..=0x09).collect());
    let result = new_identifier(&clock, &randomness);
    assert_eq!(
        result.map_err(|failure| failure.code_text()),
        Err("CYX_INTERNAL")
    );
}

#[test]
fn eng_4_2_identifier_past_48_bits_is_an_internal_failure() {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds((1_i128 << 48) * 1_000_000));
    let randomness = ScriptedRandomness::new((0x00..=0x09).collect());
    let result = new_identifier(&clock, &randomness);
    assert_eq!(
        result.map_err(|failure| failure.code_text()),
        Err("CYX_INTERNAL")
    );
}

#[test]
fn eng_4_2_wall_time_milliseconds_round_toward_negative_infinity() {
    assert_eq!(WallTime::from_unix_nanoseconds(-1).unix_milliseconds(), -1);
    assert_eq!(
        WallTime::from_unix_nanoseconds(1_999_999).unix_milliseconds(),
        1
    );
    let latest = WallTime::from_unix_nanoseconds(i128::MAX);
    assert_eq!(latest + Duration::from_nanos(1), None);
    let earliest = WallTime::from_unix_nanoseconds(i128::MIN);
    assert_eq!(earliest - Duration::from_nanos(1), None);
    assert!(earliest < latest);
}

#[tokio::test]
async fn eng_4_2_system_clock_never_goes_back_and_sleeps() {
    let clock = SystemClock;
    let first = clock.monotonic();
    let second = clock.monotonic();
    assert!(second.duration_since(first).is_some());
    clock.sleep(Duration::from_millis(1)).await;
    assert!(clock.monotonic().duration_since(first).is_some());
}

#[test]
fn eng_4_2_wall_time_as_system_time() {
    use std::time::{SystemTime, UNIX_EPOCH};
    let after = WallTime::from_unix_nanoseconds(1_796_893_200_123_000_001).system_time();
    assert_eq!(
        after,
        UNIX_EPOCH.checked_add(Duration::new(1_796_893_200, 123_000_001))
    );
    let before = WallTime::from_unix_nanoseconds(-1_500_000_000).system_time();
    assert_eq!(
        before,
        UNIX_EPOCH.checked_sub(Duration::new(1, 500_000_000))
    );
    assert_eq!(
        WallTime::from_unix_nanoseconds(0).system_time(),
        Some::<SystemTime>(UNIX_EPOCH)
    );
}

#[test]
fn eng_4_2_wall_time_that_does_not_fit_has_no_system_time() {
    assert_eq!(
        WallTime::from_unix_nanoseconds(i128::MAX).system_time(),
        None
    );
    assert_eq!(
        WallTime::from_unix_nanoseconds(i128::MIN).system_time(),
        None
    );
}

/// 2026-12-10T00:00:00Z in nanoseconds since 1970.
const DAY_NANOSECONDS: i128 = 1_796_860_800_000_000_000;

/// The instant `nanoseconds` after 2026-12-10T00:00:00Z, written.
fn written_on_the_day(nanoseconds: i128) -> Option<String> {
    WallTime::from_unix_nanoseconds(DAY_NANOSECONDS + nanoseconds).rfc3339()
}

#[test]
fn con_1_12_an_instant_is_written_with_three_digits_rounded_toward_the_past() {
    let nine_and_twelve_seconds = (9 * 3_600 + 12) * 1_000_000_000;
    assert_eq!(
        written_on_the_day(nine_and_twelve_seconds + 500_400_000).as_deref(),
        Some("2026-12-10T09:00:12.500Z")
    );
    assert_eq!(
        written_on_the_day(nine_and_twelve_seconds + 999_999_900).as_deref(),
        Some("2026-12-10T09:00:12.999Z")
    );
    assert_eq!(
        WallTime::from_unix_nanoseconds(0).rfc3339().as_deref(),
        Some("1970-01-01T00:00:00.000Z")
    );
}

#[test]
fn con_1_12_an_instant_before_1970_rounds_back_and_one_past_9999_is_not_written() {
    assert_eq!(
        WallTime::from_unix_nanoseconds(-1).rfc3339().as_deref(),
        Some("1969-12-31T23:59:59.999Z")
    );
    // 10000-01-01T00:00:00Z: 253 402 300 800 seconds after 1970.
    let year_10000 = WallTime::from_unix_nanoseconds(253_402_300_800 * 1_000_000_000);
    assert_eq!(year_10000.rfc3339(), None);
    let last_of_9999 = WallTime::from_unix_nanoseconds(253_402_300_800 * 1_000_000_000 - 1);
    assert_eq!(
        last_of_9999.rfc3339().as_deref(),
        Some("9999-12-31T23:59:59.999Z")
    );
    let year_zero = WallTime::from_unix_nanoseconds(-62_167_219_200 * 1_000_000_000);
    assert_eq!(
        year_zero.rfc3339().as_deref(),
        Some("0000-01-01T00:00:00.000Z")
    );
    assert_eq!(
        WallTime::from_unix_nanoseconds(-62_167_219_200 * 1_000_000_000 - 1).rfc3339(),
        None
    );
}
