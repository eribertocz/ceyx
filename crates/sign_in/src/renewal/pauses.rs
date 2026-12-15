//! The pauses between the tries of a renewal while the provider cannot be reached (SGN-5.5).

use std::time::Duration;

use ceyx_clock_and_randomness::{Randomness, random_bytes};
use ceyx_contracts::error::Failure;

/// The pause after the first try that could not reach the provider: 1 second (SGN-5.5).
pub const FIRST_PAUSE: Duration = Duration::from_secs(1);

/// The longest pause, before its random part: 60 seconds (SGN-5.5).
pub const LONGEST_PAUSE: Duration = Duration::from_mins(1);

/// The divisor of the random part: a `u16` over it is 0 to 50 % of the pause (PRF-5.7).
const RANDOM_DIVISOR: u64 = 131_072;

/// The pause after `failures` tries in a row that could not reach the provider, 1 or more: 1
/// second after the first, doubling up to 60 seconds (SGN-5.5), plus its random part, `base ×
/// r / 131072` milliseconds rounded down, where `r` is the `u16` in little-endian of 2 bytes of
/// `randomness` (PRF-5.7).
///
/// # Errors
///
/// The failure of `randomness`.
pub fn retry_pause(failures: u32, randomness: &dyn Randomness) -> Result<Duration, Failure> {
    let doublings = failures.saturating_sub(1).min(u64::BITS - 1);
    let first = u64::try_from(FIRST_PAUSE.as_millis()).map_err(|_| Failure::internal())?;
    let longest = u64::try_from(LONGEST_PAUSE.as_millis()).map_err(|_| Failure::internal())?;
    let base = first.saturating_mul(1_u64 << doublings).min(longest);
    let random = u64::from(u16::from_le_bytes(random_bytes::<2>(randomness)?));
    Ok(Duration::from_millis(base.saturating_add(
        base.saturating_mul(random) / RANDOM_DIVISOR,
    )))
}
