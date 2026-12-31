//! Limits (8.5, number 19): limits of use, the queue of queries per person, the maximums and the
//! refusal order under overload (ADM-5, PRF-6).
//!
//! From 0.3.0 it counts the requests of each person in a sliding 60 seconds, and of each person
//! and declared program through the program door ([`RequestLimiter`], ADM-5.1). Each server
//! counts on its own, in memory, and writes nothing to storage; it takes the share of each limit
//! that the servers alive give it ([`share_of`], [`ServersAlive`], ADM-5.3, STO-7.5). The two
//! limits "at once" of ADM-5.1 come with the versions of panel calls and exports.
//!
//! From 0.5.0 it also says what a server with too much work refuses, and in which order
//! ([`ServerLoad`], [`REFUSAL_ORDER`], PRF-6.1 to PRF-6.13), and keeps the queue of the queries of
//! each person, so that Accipiter never receives one it would reject ([`PersonQueues`], PRF-6.15,
//! PRF-6.17). It sends nothing: a queue only says when a query may leave.

mod alive;
mod person_queue;
mod person_queues;
mod requests;
mod server_load;
mod share;
mod work_class;

pub use alive::ServersAlive;
pub use person_queue::QueryLimits;
pub use person_queues::{PersonQueues, SentQuery, WaitingQuery};
pub use requests::{DeclaredProgram, PersonKey, RequestLimiter, RequestLimits, Requester};
pub use server_load::{HeldPlace, Maximums, ServerLoad};
pub use share::share_of;
pub use work_class::{REFUSAL_ORDER, RefusalShares, WorkClass};

#[cfg(test)]
mod tests;
