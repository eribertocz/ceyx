//! The only place of Ceyx that makes a `Uuid` (ENG-4.2).

use ceyx_contracts::error::Failure;
use uuid::{Builder, Uuid};

use crate::clock::Clock;
use crate::randomness::{Randomness, random_bytes};

/// The largest millisecond a UUID version 7 can hold: 48 bits.
const LARGEST_MILLISECOND: u64 = (1 << 48) - 1;

/// A new UUID version 7, from the wall time of `clock` in milliseconds and 10 bytes of
/// `randomness`. The same clock and the same randomness give the same identifier (ENG-4.1).
///
/// # Errors
///
/// [`Failure::internal`] when the wall time is before 1970 or past the 48 bits of milliseconds
/// of a UUID version 7, or the failure of [`Randomness::fill`].
pub fn new_identifier(clock: &dyn Clock, randomness: &dyn Randomness) -> Result<Uuid, Failure> {
    let milliseconds = u64::try_from(clock.wall_time().unix_milliseconds())
        .ok()
        .filter(|milliseconds| *milliseconds <= LARGEST_MILLISECOND)
        .ok_or_else(Failure::internal)?;
    let bytes = random_bytes::<10>(randomness)?;
    Ok(Builder::from_unix_timestamp_millis(milliseconds, &bytes).into_uuid())
}
