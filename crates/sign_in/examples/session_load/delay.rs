//! The delay added to every storage request (STO-12.1): a log-normal law of median 30 ms and
//! 99th percentile 150 ms, drawn from the randomness port.

use std::f64::consts::TAU;
use std::time::Duration;

use ceyx_clock_and_randomness::{Randomness, random_bytes};
use ceyx_contracts::error::Failure;

/// The median of the delay, in milliseconds.
const MEDIAN_MILLISECONDS: f64 = 30.0;

/// The spread of the logarithm of the delay: ln 5 / 2.3263, so that the 99th percentile is five
/// times the median, 150 ms.
const LOG_SPREAD: f64 = 0.6919;

/// The number of values of a `u32`, as a float.
const U32_VALUES: f64 = 4_294_967_296.0;

/// A delay drawn from the law: `exp(ln(30 ms) + 0.6919 × z)`, `z` standard normal by Box–Muller
/// from 8 bytes of `randomness`.
///
/// # Errors
///
/// The failure of the randomness; [`Failure::internal`] for a delay that is not a duration.
pub(crate) fn draw_delay(randomness: &dyn Randomness) -> Result<Duration, Failure> {
    let bytes = random_bytes::<8>(randomness)?;
    let [a0, a1, a2, a3, b0, b1, b2, b3] = bytes;
    let first = u32::from_be_bytes([a0, a1, a2, a3]);
    let second = u32::from_be_bytes([b0, b1, b2, b3]);
    let normal = standard_normal(first, second);
    let milliseconds = (MEDIAN_MILLISECONDS.ln() + LOG_SPREAD * normal).exp();
    Duration::try_from_secs_f64(milliseconds / 1_000.0).map_err(|_| Failure::internal())
}

/// A standard normal value by Box–Muller from two uniform integers: the first gives the radius,
/// from (0, 1], the second the angle, from [0, 1).
fn standard_normal(first: u32, second: u32) -> f64 {
    let radius_uniform = (f64::from(first) + 1.0) / U32_VALUES;
    let angle_uniform = f64::from(second) / U32_VALUES;
    (-2.0 * radius_uniform.ln()).sqrt() * (TAU * angle_uniform).cos()
}
