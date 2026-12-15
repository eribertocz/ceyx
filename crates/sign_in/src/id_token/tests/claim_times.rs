//! The times of an ID token compared exactly with an instant, around zero and below it
//! (SGN-3.15).

use std::cmp::Ordering;

use crate::id_token::claim_times::Seconds;

#[test]
fn sgn_3_15_zero_seconds_against_an_instant_of_any_sign() {
    for zero in [
        Seconds::Integer(0),
        Seconds::Binary(0.0),
        Seconds::Binary(-0.0),
    ] {
        assert_eq!(zero.compare_with_nanoseconds(0), Ordering::Equal);
        assert_eq!(zero.compare_with_nanoseconds(-1), Ordering::Greater);
        assert_eq!(zero.compare_with_nanoseconds(1), Ordering::Less);
    }
}

#[test]
fn sgn_3_15_seconds_of_either_sign_against_the_instant_zero() {
    assert_eq!(
        Seconds::Integer(1).compare_with_nanoseconds(0),
        Ordering::Greater
    );
    assert_eq!(
        Seconds::Integer(-1).compare_with_nanoseconds(0),
        Ordering::Less
    );
    assert_eq!(
        Seconds::Binary(-0.5).compare_with_nanoseconds(0),
        Ordering::Less
    );
}

#[test]
fn sgn_3_15_seconds_and_an_instant_of_different_signs() {
    assert_eq!(
        Seconds::Integer(1).compare_with_nanoseconds(-1),
        Ordering::Greater
    );
    assert_eq!(
        Seconds::Binary(-0.5).compare_with_nanoseconds(1),
        Ordering::Less
    );
}

#[test]
fn sgn_3_15_negative_seconds_against_a_negative_instant() {
    let one_second_before = -1_000_000_000;
    assert_eq!(
        Seconds::Integer(-2).compare_with_nanoseconds(one_second_before),
        Ordering::Less
    );
    assert_eq!(
        Seconds::Binary(-0.5).compare_with_nanoseconds(one_second_before),
        Ordering::Greater
    );
    assert_eq!(
        Seconds::Integer(-1).compare_with_nanoseconds(one_second_before),
        Ordering::Equal
    );
}
