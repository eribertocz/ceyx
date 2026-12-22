//! The randomness of the data of the measurement: drawn from a fixed seed, through the port, so
//! that every run writes the same items (STO-12.21, ENG-4.2).

use std::sync::atomic::{AtomicU64, Ordering};

use ceyx_clock_and_randomness::{Randomness, random_bytes};
use ceyx_contracts::error::Failure;

/// The step between two states of the generator.
const STEP: u64 = 0x9E37_79B9_7F4A_7C15;

/// The bytes that follow from a seed, the same on every platform.
pub(crate) struct SeededRandomness(AtomicU64);

impl SeededRandomness {
    /// The bytes that follow from `seed`.
    pub(crate) const fn new(seed: u64) -> Self {
        Self(AtomicU64::new(seed))
    }

    /// The next 64 bits.
    fn next(&self) -> u64 {
        let state = self.0.fetch_add(STEP, Ordering::Relaxed).wrapping_add(STEP);
        let mixed = (state ^ (state >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }
}

impl Randomness for SeededRandomness {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), Failure> {
        for part in bytes.chunks_mut(8) {
            let drawn = self.next().to_be_bytes();
            part.copy_from_slice(&drawn[..part.len()]);
        }
        Ok(())
    }
}

/// A number below `limit`, or 0 for a limit of 0, drawn from `randomness`.
///
/// # Errors
///
/// The failure of the randomness.
pub(crate) fn below(randomness: &dyn Randomness, limit: usize) -> Result<usize, Failure> {
    let drawn = u32::from_be_bytes(random_bytes::<4>(randomness)?);
    let drawn = usize::try_from(drawn).map_err(|_| Failure::internal())?;
    Ok(drawn.checked_rem(limit).unwrap_or(0))
}
