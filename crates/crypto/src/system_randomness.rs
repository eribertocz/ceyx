//! The real source of random bytes behind the port (ENG-4.2, ENG-7.2).

use aws_lc_rs::rand::{SecureRandom, SystemRandom};
use ceyx_clock_and_randomness::Randomness;
use ceyx_contracts::error::Failure;

/// The only real source of random bytes of Ceyx: the system's, through the one cryptographic
/// library. The composition root wires it into the port (8.7).
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemRandomness;

impl Randomness for SystemRandomness {
    /// Fills `bytes` with random bytes of the system.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the library cannot give bytes.
    fn fill(&self, bytes: &mut [u8]) -> Result<(), Failure> {
        SystemRandom::new()
            .fill(bytes)
            .ok()
            .ok_or_else(Failure::internal)
    }
}
