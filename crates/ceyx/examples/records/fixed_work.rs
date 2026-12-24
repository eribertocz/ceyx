//! A fixed piece of work that is not Ceyx (PRF-8.3): what it takes says how fast the machine is,
//! so that a time is compared with one of a machine as fast. Each time in `records.json` is kept
//! with the time of this work: whoever changes it must measure every time again.

use std::collections::BTreeMap;
use std::time::Duration;

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::error::Failure;
use ceyx_crypto::sha256;

/// How many times the work is done; its time is the fastest. Another program may take the
/// processor for a moment, and a median that holds the moment would excuse a slow value with it; a
/// machine that is slow is slow every time.
const TIMES: usize = 20;

/// The values the work hashes and puts in order: a few tenths of a second.
const VALUES: u64 = 300_000;

/// Hashes `values` values, each the hash of the one before, and puts them in an ordered map, as
/// the index does with its names: the processor and its memory both work. The answer depends on
/// every value, so that none can be left out.
fn work(values: u64) -> u64 {
    let mut ordered = BTreeMap::new();
    let mut last = [0_u8; 32];
    for value in 0..values {
        last = sha256(&last);
        ordered.insert(last, value);
    }
    ordered.values().fold(0, |sum: u64, value| {
        sum.wrapping_mul(31).wrapping_add(*value)
    })
}

/// How long the work takes now by `clock`: the fastest of `TIMES`.
///
/// # Errors
///
/// [`Failure::internal`] when the clock goes back.
pub(crate) fn fixed_work(clock: &dyn Clock) -> Result<Duration, Failure> {
    let mut fastest = Duration::MAX;
    for _ in 0..TIMES {
        let start = clock.monotonic();
        std::hint::black_box(work(std::hint::black_box(VALUES)));
        let took = clock.monotonic().duration_since(start);
        fastest = fastest.min(took.ok_or_else(Failure::internal)?);
    }
    Ok(fastest)
}

#[cfg(test)]
mod tests {
    use super::work;

    #[test]
    fn prf_8_3_the_fixed_work_is_the_same_on_every_run() {
        assert_eq!(work(1_000), work(1_000));
        assert_ne!(work(1_000), work(1_001));
    }
}
