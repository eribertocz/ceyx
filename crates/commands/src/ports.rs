//! The ports a command reads the world through: the clock, the randomness, the variables of
//! the store and the calls to the identity provider (ENG-4.2, STO-4.7, SGN-2.2).

use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_sign_in::attempt::ProviderCalls;

/// The ports of a command. The composition root gives the real ones (8.7); tests give
/// controlled ones, so that the same inputs print the same lines (ENG-4.1).
pub struct Ports<'lookup> {
    /// The clock port.
    pub clock: Arc<dyn Clock>,
    /// The randomness port.
    pub randomness: Arc<dyn Randomness>,
    /// The environment variable of a name, as the store reads its credentials (STO-4.7).
    pub variable: &'lookup dyn Fn(&str) -> Option<String>,
    /// The calls to the identity provider of `ceyx check` (SGN-2.2), or `None` when its client
    /// could not be built: the step `identity.discovery` then fails as `CYX_INTERNAL`.
    pub identity_provider: Option<&'lookup dyn ProviderCalls>,
}
