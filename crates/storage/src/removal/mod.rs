//! The removal of a whole sequence from storage, and content never named under a condemned name.
//!
//! A whole sequence is removed by first creating its last step, `removed`, a `ceyx.end`
//! ([`remove_sequence`], STO-9.8, CON-61); a person's sequence ends with `forgotten` (STO-9.4).
//! A reader finds a sequence [`SequenceState::Open`] or [`SequenceState::Gone`]
//! ([`read_sequence`], CON-61.3): an act or a read of a gone sequence answers as for something
//! that does not exist (ERR-1.5), and the code it answers is its caller's. The steps after
//! `removed` are deleted by the cleaning work, a later row.
//!
//! A writer never names condemned content in a new step: [`save_content`] writes the same bytes
//! under the next generation whose name the writer's index does not hold condemned (STO-9.6,
//! STO-3.1). The index is the caller's ([`CondemnedContent`]).
//!
//! Nothing here logs a step, a body or a name.

mod content;
mod end;
pub(crate) mod strict;

pub use content::{CondemnedContent, save_content};
pub(crate) use content::{content_name_of, hexadecimal_text, written_parts};
pub use end::{
    SequenceState, end_body, end_reason_of, read_sequence, read_sequence_after, remove_sequence,
};

#[cfg(test)]
pub(crate) mod tests;
