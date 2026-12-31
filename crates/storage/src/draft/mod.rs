//! Drafts in storage (STO-6, CON-5.12, CON-5.22).
//!
//! A draft is a sequence of applied edits, one `change` step each ([`save_edit`], STO-6.1),
//! whose body is the edit as stored, with the version before it as content at the snapshots of
//! STO-6.1. The current draft is rebuilt from the last snapshot and the edits after it
//! ([`read_draft`], STO-6.2; [`read_draft_after`] after a restore, CON-48.6), kept current from the steps it lacks ([`refresh`], STO-6.5), and a
//! repeated key is found in the steps after a `base` ([`find_key`], STO-6.4). Applying an edit
//! belongs to a later module, which storage receives as the port [`ApplyEdit`]. The name of a
//! draft's sequence, its first version, the person and the door are its caller's.
//!
//! Nothing here logs a step, an edit or a dashboard.

mod documents;
mod model;
mod read;
mod save;

pub use model::{ApplyEdit, Author, Draft, HeldDraft, KeyFound, SaveOutcome};
pub use read::{find_key, read_draft, read_draft_after, refresh};
pub use save::save_edit;

#[cfg(test)]
mod tests;
