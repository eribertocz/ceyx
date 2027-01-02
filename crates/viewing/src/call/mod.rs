//! A call of the browser: the checks before its first frame, then its queries, each in the queue of the
//! person, and its answers, each as soon as it is ready and verified (CON-9.3, CON-9.13, CON-32).
//!
//! - `limits` and `accept`: what refuses the whole call, and the plan of its asks.
//! - `course`: the one loop of a call; `frames`: where it writes; `asks`: how far each ask is.
//! - `accepted`: a call that passed them.
//! - `query`: one query from the queue to its verdict; `stream`: its rows as they pass.
//! - `answer`: the documents of the answers, from the parts `gathered`, their `columns`, what their
//!   receipts say (`trust`) and what Ceyx adds (`calculated`).

mod accept;
mod accepted;
mod answer;
mod asks;
mod calculated;
mod columns;
mod context;
mod course;
mod frames;
mod gathered;
pub(crate) mod keeping;
mod limits;
mod outcome;
mod query;
mod recording;
mod stream;
mod trust;

pub(crate) use accept::{accepted, opening_of};
pub use accepted::AcceptedCall;
pub use limits::check_request;
