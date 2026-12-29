//! The statistics of PRF-1.1.

use std::time::Duration;

/// The time that 95 in a hundred of `times` do not pass; zero for none.
pub(crate) fn percentile_95(mut times: Vec<Duration>) -> Duration {
    times.sort_unstable();
    let place = (times.len() * 95).div_ceil(100).saturating_sub(1);
    times.get(place).copied().unwrap_or_default()
}

/// The time that half of `times` do not pass; zero for none.
pub(crate) fn median(times: &[Duration]) -> Duration {
    let mut sorted = times.to_vec();
    sorted.sort_unstable();
    sorted.get(sorted.len() / 2).copied().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `count` times, from 1 ms on.
    fn times(count: u64) -> Vec<Duration> {
        (1..=count).rev().map(Duration::from_millis).collect()
    }

    #[test]
    fn prf_1_1_the_statistics_of_a_run_and_of_five() {
        assert_eq!(percentile_95(times(1_000)), Duration::from_millis(950));
        assert_eq!(percentile_95(times(20)), Duration::from_millis(19));
        assert_eq!(median(&times(5)), Duration::from_millis(3));
        assert_eq!(percentile_95(Vec::new()), Duration::ZERO);
    }
}
