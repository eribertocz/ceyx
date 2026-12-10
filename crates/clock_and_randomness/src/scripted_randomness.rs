//! The randomness of tests: bytes a test wrote, given in order (ENG-4.2).

use std::collections::VecDeque;
use std::sync::Mutex;

use ceyx_contracts::error::Failure;

use crate::lock::lock;
use crate::randomness::Randomness;

/// Gives the bytes it was made with, in order, across calls; a test never gets bytes it did not
/// script.
#[derive(Debug)]
pub struct ScriptedRandomness {
    /// The bytes not given yet.
    remaining: Mutex<VecDeque<u8>>,
}

impl ScriptedRandomness {
    /// The randomness that gives `bytes`, in order.
    #[must_use]
    pub fn new(bytes: Vec<u8>) -> Self {
        Self {
            remaining: Mutex::new(bytes.into()),
        }
    }
}

impl Randomness for ScriptedRandomness {
    /// Fills `bytes` with the next scripted bytes.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when fewer bytes remain than asked; then none is taken.
    fn fill(&self, bytes: &mut [u8]) -> Result<(), Failure> {
        let mut remaining = lock(&self.remaining);
        if remaining.len() < bytes.len() {
            return Err(Failure::internal());
        }
        let count = bytes.len();
        for (target, source) in bytes.iter_mut().zip(remaining.drain(..count)) {
            *target = source;
        }
        Ok(())
    }
}
