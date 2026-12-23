//! The choices of the chaos, all drawn from its seed (PRF-9.2): the same seed gives the same
//! choices, in the same order.

use std::time::Duration;

use ceyx_clock_and_randomness::Randomness;

use crate::seeded::SeededRandomness;

/// What parts the seeds of two draws of one night.
const STREAM: u64 = 0xD6E8_FEB8_6659_FD93;

/// A source of choices.
pub(crate) struct Dice(SeededRandomness);

impl Dice {
    /// The choices of `seed` for the draw `stream` of the night: what one part of the program
    /// draws never changes what another does.
    pub(crate) const fn new(seed: u64, stream: u64) -> Self {
        Self(SeededRandomness::new(
            seed ^ stream.wrapping_add(1).wrapping_mul(STREAM),
        ))
    }

    /// A number below `limit`; 0 for a limit of 0.
    pub(crate) fn below(&self, limit: u64) -> u64 {
        let mut bytes = [0; 8];
        // The seeded source never fails.
        let _ = self.0.fill(&mut bytes);
        u64::from_be_bytes(bytes).checked_rem(limit).unwrap_or(0)
    }

    /// One of `choices`, or `None` when there is none.
    pub(crate) fn one<'a, Choice>(&self, choices: &'a [Choice]) -> Option<&'a Choice> {
        let at = self.below(u64::try_from(choices.len()).unwrap_or(u64::MAX));
        choices.get(usize::try_from(at).ok()?)
    }

    /// Whether something of `percent` in a hundred happens.
    pub(crate) fn happens(&self, percent: u64) -> bool {
        self.below(100) < percent
    }

    /// A time from `least` to `most`, in milliseconds.
    pub(crate) fn time(&self, least: u64, most: u64) -> Duration {
        Duration::from_millis(least + self.below(most.saturating_sub(least) + 1))
    }
}
