//! The person record (`ceyx.person`) as a sequence (CON-19.9, CON-19.10).
//!
//! The record of one person is a sequence whose every step is a `state` holding the whole
//! `ceyx.person` (CON-19.5). [`read_person`] reads its end and its state; [`change_person`]
//! writes a new record as the step after the state read, the `on` of the change, without an
//! activity record, and answers `CYX_PERSON_STATE_CHANGED` when another change came first
//! (CON-19.9). A record over a limit of CON-19.10 is never written. The name of a person's
//! sequence, and deciding what changes, are the caller's.
//!
//! Nothing here logs a step or a record.

mod body;
mod forgotten;
mod held;
mod limits;
mod record;

pub use forgotten::{ForgottenFolder, forget_person, trash_personal_folder};
pub use held::HeldPerson;
pub use record::{change_person, read_person};

#[cfg(test)]
mod tests;
