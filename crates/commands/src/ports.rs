//! The ports a command reads the world through: the clock, the randomness and the variables
//! of the store (ENG-4.2, STO-4.7).

use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, Randomness};

/// The ports of a command. The composition root gives the real ones (8.7); tests give
/// controlled ones, so that the same inputs print the same lines (ENG-4.1).
pub struct Ports<'lookup> {
    /// The clock port.
    pub clock: Arc<dyn Clock>,
    /// The randomness port.
    pub randomness: Arc<dyn Randomness>,
    /// The environment variable of a name, as the store reads its credentials (STO-4.7).
    pub variable: &'lookup dyn Fn(&str) -> Option<String>,
}
