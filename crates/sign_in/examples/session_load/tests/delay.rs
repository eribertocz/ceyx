//! The delay added to every storage request (STO-12.1).

use std::time::Duration;

use ceyx_clock_and_randomness::ScriptedRandomness;

use super::invented_bytes;
use crate::delay::draw_delay;

/// The number of delays drawn.
const DRAWS: usize = 100_000;

/// The delay at `percent` of `sorted`, by nearest rank.
fn percentile(sorted: &[Duration], percent: usize) -> Duration {
    sorted[(sorted.len() * percent).div_ceil(100) - 1]
}

#[test]
fn sto_12_1_the_delay_has_a_median_of_30_ms_and_a_99th_percentile_of_150_ms() {
    let randomness = ScriptedRandomness::new(invented_bytes(0x5eed_1234_abcd_0001, DRAWS * 8));
    let mut delays: Vec<Duration> = (0..DRAWS)
        .map(|_| draw_delay(&randomness).unwrap())
        .collect();
    delays.sort();
    let median = percentile(&delays, 50).as_secs_f64() * 1_000.0;
    let highest = percentile(&delays, 99).as_secs_f64() * 1_000.0;
    assert!((median - 30.0).abs() <= 1.5, "median {median} ms");
    assert!(
        (highest - 150.0).abs() <= 10.0,
        "99th percentile {highest} ms"
    );
}

#[test]
fn sto_12_1_a_delay_takes_8_bytes_and_fails_without_them() {
    let randomness = ScriptedRandomness::new(vec![0x80; 12]);
    assert!(draw_delay(&randomness).is_ok());
    assert!(draw_delay(&randomness).is_err());
}
