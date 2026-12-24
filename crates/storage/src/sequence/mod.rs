//! Sequences of the stored documents, and the content they name (STO-3.1 to STO-3.11,
//! CON-37).
//!
//! Content objects are named by the SHA-256 of their bytes and written once
//! ([`write_content`], [`read_content`], STO-3.1); content is written before the step that names
//! it, by a call of its own (STO-3.4). What changes over time is a sequence of steps, each a
//! `ceyx.step` (CON-37) under `<sequence>/<block>/<number>` ([`SequenceName`], [`StepNumber`],
//! STO-3.5). A step is read and checked by [`read_step`] (STO-3.7, CON-37.3), written by
//! [`StepWriter`] after the last step its caller read (STO-3.9), and decided by its "create"
//! (STO-3.3, STO-3.8, STO-3.11). The end of a sequence is found by reading forward
//! ([`end_after`], [`end_of`], STO-3.5, STO-3.6) and its state by reading back over the void
//! steps ([`state_of`], STO-3.2).
//!
//! Nothing here logs a step or its body.

mod checked;
mod content;
mod end;
mod named;
mod names;
mod step;
mod step_bytes;
mod write;

pub use content::{ContentName, read_content, write_content};
pub use end::{end_after, end_of, state_of};
pub(crate) use named::{first_gap, named_contents};
pub use names::{SequenceName, StepNumber};
pub(crate) use step::step_in;
pub use step::{Step, StepRead, read_step};
pub use write::{NewStep, StepHolding, StepPlace, StepWriter, WriteOutcome};

#[cfg(test)]
pub(crate) mod tests;
