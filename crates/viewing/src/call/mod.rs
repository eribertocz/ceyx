//! A call of the browser: the checks before its first frame, then its queries, each in the queue of the
//! person, and its answers, each as soon as it is ready and verified (CON-9.3, CON-9.13, CON-32).
//!
//! - `limits` and `accept`: what refuses the whole call, and the plan of its asks.
//! - `course`: the one loop of a call; `frames`: where it writes; `asks`: how far each ask is.
//! - `query`: one query from the queue to its verdict; `stream`: its rows as they pass.
//! - `answer`: the documents of the answers; `columns`: their columns.

mod accept;
mod answer;
mod asks;
mod columns;
mod context;
mod course;
mod frames;
mod limits;
mod query;
mod stream;

pub(crate) use accept::{accepted, opening_of};
pub use course::AcceptedCall;
pub use limits::check_request;
