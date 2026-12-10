//! Clock and randomness (8.5, number 2): the only source of wall time, monotonic time, waiting
//! and random bytes for Ceyx's own code (ENG-4.2).
//!
//! Every timer, time limit, random delay, identifier and nonce of Ceyx's code comes from this
//! port: `tokio` timers and the making of `uuid` version 7 are used only here. Exempt, by name,
//! are the internals of three libraries that Ceyx's code cannot reach: `rustls` with `aws-lc-rs`
//! (certificate times, the randomness of TLS and of the keys and nonces the door Crypto asks it
//! to make), `hyper` (its connection timers) and `opentelemetry_sdk` (the start and end times it
//! writes on the points of a metric). The times of a log record and of a span reach the library
//! through [`WallTime::system_time`], the only `SystemTime` Ceyx's code gives out.
//!
//! The real clock is [`SystemClock`]. The real source of random bytes is not here: Crypto
//! implements [`Randomness`] and the composition root wires it (8.7). [`ManualClock`] and
//! [`ScriptedRandomness`] make all four controllable in tests, so that the same input, the same
//! clock and the same randomness give the same output (ENG-4.1).

mod clock;
mod identifier;
mod instant;
mod interval;
mod lock;
mod manual_clock;
mod randomness;
mod scripted_randomness;
mod system_clock;

pub use clock::{Clock, Sleep, TimeLimitExpired, within};
pub use identifier::new_identifier;
pub use instant::{MonotonicInstant, WallTime};
pub use interval::{Interval, Period, every};
pub use manual_clock::ManualClock;
pub use randomness::{Randomness, random_bytes};
pub use scripted_randomness::ScriptedRandomness;
pub use system_clock::SystemClock;

#[cfg(test)]
mod tests;
