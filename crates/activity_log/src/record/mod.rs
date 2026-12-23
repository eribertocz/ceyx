//! The records of the activity log: each act recorded first, with its derived outcome,
//! refusals included (CON-15.1 to CON-15.4, CON-15.7 to CON-15.9, CON-15.14, CON-15.16,
//! CON-15.17).
//!
//! A module describes its act as an [`Act`] and gives it to the [`Recorder`] of its server:
//! [`Recorder::attempted`] before an act that changes a stored item, whose step then names the
//! `record_id` it answers (CON-15.4); [`Recorder::ended`] once for an act without an item step;
//! [`Recorder::refused`] for a refusal of a signed-in person, at most 10 per person per minute
//! and the others summed (CON-15.9). A record holds no result, filter value, member, token or
//! secret: [`Act`] has no field for one, and `before` and `after` are what CON-15.16 lists.
//!
//! Nothing here logs a record.

mod act;
mod document;
mod recorder;
mod refusals;
mod writing;

pub use act::{Act, ActedOn, Actor, Change, Door, ProgramName, RecordedAct};
pub use recorder::{Ended, RecordFuture, Recorder, Recording};

#[cfg(test)]
pub(crate) mod tests;
