//! The sessions of the index: what every server knows of each session (SGN-4.10, STO-5.2).
//!
//! The creation of a session travels in the feed as the announcement of its first step and its
//! `done` (STO-5.1, STO-5.8); a later step, the one that ends it included, as the notice
//! `session_step` (STO-7.1). [`SessionIndex`] takes those records from the follower and reads
//! the steps they name through the seal (STO-7.6): per live session, under the name of its
//! sequence (SGN-4.2), the person, the `sid`, the kind and when it started ([`SessionEntry`]), so
//! that the sessions of a person or of a `sid` are found ([`SessionIndex::of_person`],
//! [`SessionIndex::of_sid`]). It also tells the sessions a server holds which of them a feed
//! named, to be read again (STO-7.7).
//!
//! The follower settles an announcement by reading its step (STO-5.8). It follows the
//! [`SealedView`] of the store, so that a sealed step is read only through the seal, never as a
//! plain step.
//!
//! What a session step holds ([`SESSION_CONTRACT`], [`SessionState`]) stays in its sealed step.
//! Nothing here logs or prints a step, a body or a session identifier.

mod entry;
mod index;
mod sealed_view;

pub use entry::{
    SESSION_BODY_VERSION, SESSION_CONTRACT, SESSION_END_CONTRACT, SessionEntry, SessionPerson,
    SessionState, body_field, instant_node, instant_of, is_body_of, is_session_sequence,
    session_end_body, whole_milliseconds,
};
pub use index::SessionIndex;
pub use sealed_view::SealedView;

#[cfg(test)]
mod tests;
