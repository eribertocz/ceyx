//! Limits (8.5, number 19): limits of use, the queue of queries per person, the maximums and the
//! refusal order under overload (ADM-5, PRF-6).
//!
//! From 0.3.0 it counts the requests of each person in a sliding 60 seconds, and of each person
//! and declared program through the program door ([`RequestLimiter`], ADM-5.1). Each server
//! counts on its own, in memory, and writes nothing to storage; it takes the share of each limit
//! that the servers alive give it ([`share_of`], [`ServersAlive`], ADM-5.3, STO-7.5). The two
//! limits "at once" of ADM-5.1 come with the versions of panel calls and exports.

mod alive;
mod requests;
mod share;

pub use alive::ServersAlive;
pub use requests::{DeclaredProgram, PersonKey, RequestLimiter, RequestLimits, Requester};
pub use share::share_of;

#[cfg(test)]
mod tests;
