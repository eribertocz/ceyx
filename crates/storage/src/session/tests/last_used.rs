//! When "last used" is written and the idle end (STO-7.1).

use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;

use super::START_NANOSECONDS;
use crate::session::{LAST_USED_PERIOD, SessionUse, idle_end, writes_last_used};

/// The instant `seconds` after the start of the tests.
fn at(seconds: i128) -> WallTime {
    WallTime::from_unix_nanoseconds(START_NANOSECONDS + seconds * 1_000_000_000)
}

#[test]
fn sto_7_1_last_used_is_written_at_most_once_every_5_minutes_for_acts_of_the_person() {
    assert_eq!(LAST_USED_PERIOD, Duration::from_mins(5));
    assert!(!writes_last_used(at(0), at(299), SessionUse::ActOfPerson));
    assert!(writes_last_used(at(0), at(300), SessionUse::ActOfPerson));
}

#[test]
fn sto_7_1_the_answer_to_a_warning_is_written_at_once_and_other_requests_never() {
    assert!(writes_last_used(at(0), at(1), SessionUse::AnswerToWarning));
    assert!(!writes_last_used(at(0), at(7_200), SessionUse::NotAUse));
}

#[test]
fn sto_7_1_the_idle_end_is_the_recorded_last_used_plus_the_idle_time() {
    let idle = Duration::from_mins(30);
    assert_eq!(idle_end(at(10), idle), at(10 + 1_800));
}
