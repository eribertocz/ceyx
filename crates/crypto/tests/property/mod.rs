//! The runner of the property tests of this crate (ENG-5.6): at least 10 000 cases, and the seed
//! printed when a property fails.
//!
//! Each run draws a new seed, unless `PROPTEST_RNG_SEED` names one: a failure prints its seed,
//! that variable replays it, and the failing input it prints becomes a fixed case. Failures are
//! never written to files (ENG-8.1).

use proptest::prelude::Rng;
use proptest::strategy::Strategy;
use proptest::test_runner::{Config, RngSeed, TestCaseError, TestRunner};

/// The number of cases each property runs (ENG-5.6).
pub const CASES: u32 = 10_000;

/// Runs `property` on `CASES` values of `strategy`; panics with the seed and the smallest
/// failing input when one fails.
pub fn check<S: Strategy>(strategy: &S, property: impl Fn(S::Value) -> Result<(), TestCaseError>) {
    let seed = seed();
    let mut runner = TestRunner::new(config(RngSeed::Fixed(seed)));
    if let Err(failure) = runner.run(strategy, property) {
        panic!("property failed with seed {seed}; PROPTEST_RNG_SEED={seed} replays it. {failure}");
    }
}

/// The configuration of a run from `rng_seed`.
fn config(rng_seed: RngSeed) -> Config {
    Config {
        cases: CASES,
        failure_persistence: None,
        rng_seed,
        ..Config::default()
    }
}

/// The seed `PROPTEST_RNG_SEED` names, or a new one.
fn seed() -> u64 {
    match Config::default().rng_seed {
        RngSeed::Fixed(seed) => seed,
        RngSeed::Random => TestRunner::new(config(RngSeed::Random)).rng().next_u64(),
    }
}
