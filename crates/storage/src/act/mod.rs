//! The order of an act over several items in storage, and its abandonment (STO-3.15,
//! STO-3.16).
//!
//! [`run_act`] runs an act that the feed announces: it reads and checks the state the act is
//! made on, writes the activity record `attempted` and the announcement and waits for both,
//! writes the content, creates the item's step naming the `record_id` (the commit point), then
//! writes "done" (STO-3.15). The "create" of the step is sent only within 10 seconds of the
//! announcement; after that the act is abandoned, written "done" with outcome `abandoned`, and
//! started once more; a second abandonment answers `CYX_STO_UNAVAILABLE` (STO-3.16). The check
//! and the content are the caller's ([`ActPlan`]); the activity record and the feed records are
//! written through the caller's [`ActWitness`]. A sequence that ended with `removed` answers
//! [`ActOutcome::Gone`] (STO-9.8). An act that loses its step though what it acts on did not
//! change is tried again by its caller, with the waits of [`Tries`] (CON-17.9).
//!
//! Nothing here logs a step, a body or a record.

mod deadline;
mod run;
mod tries;

pub use run::{ActOutcome, ActPlan, ActState, ActWitness, StepContent, run_act};
pub use tries::{TRIED_FOR, Tries};

#[cfg(test)]
mod tests;
