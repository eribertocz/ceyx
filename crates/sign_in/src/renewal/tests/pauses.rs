//! The pauses between the tries of a renewal (SGN-5.5).

use std::time::Duration;

use ceyx_clock_and_randomness::ScriptedRandomness;

use crate::renewal::{FIRST_PAUSE, LONGEST_PAUSE, retry_pause};

#[test]
fn sgn_5_5_tries_again_after_1_second_then_doubling_up_to_60_seconds() {
    assert_eq!((FIRST_PAUSE.as_secs(), LONGEST_PAUSE.as_secs()), (1, 60));
    let randomness = ScriptedRandomness::new(vec![0; 16]);
    let pauses: Vec<u64> = (1..=8)
        .map(|failures| retry_pause(failures, &randomness).unwrap().as_secs())
        .collect();
    assert_eq!(pauses, [1, 2, 4, 8, 16, 32, 60, 60]);
}

#[test]
fn sgn_5_5_each_pause_has_a_random_part_of_up_to_half_of_it() {
    let randomness = ScriptedRandomness::new(vec![0xff, 0xff, 0x00, 0x80, 0xff, 0xff]);
    assert_eq!(
        retry_pause(1, &randomness).unwrap(),
        Duration::from_millis(1_499)
    );
    assert_eq!(
        retry_pause(2, &randomness).unwrap(),
        Duration::from_millis(2_500)
    );
    assert_eq!(
        retry_pause(u32::MAX, &randomness).unwrap(),
        Duration::from_millis(89_999)
    );
    assert!(retry_pause(1, &randomness).is_err());
}
