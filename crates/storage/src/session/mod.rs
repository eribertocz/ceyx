//! Sessions, sign-in attempts and renewal claims, sealed and named by digest (STO-7).
//!
//! Their sequences are named by the SHA-256 of their identifiers, never by an identifier
//! ([`SessionIdentifier::sequence`], [`AttemptState::sequence`], [`claim_sequence`], STO-2.3,
//! STO-7.6). Each of their steps is a `ceyx.step` sealed with AES-256-GCM under the first key of
//! `keys.sessions` and opened with any key still configured ([`SessionKeys`], [`KeyIdentifier`],
//! SGN-4.12), bound to its sequence name, its number and its key ([`seal_step`], [`open_step`],
//! [`associated_data`]). [`SealedSteps`] writes and reads them as the steps of STO-3 are written
//! and read; a step that does not open is [`SealedRead::NotOpened`].
//!
//! A step of a session after its first is followed by its notice ([`write_session_step`],
//! STO-7.1); "last used" is written as [`writes_last_used`] says and gives the idle end
//! ([`idle_end`]). One renewal at a time is the renewal claim ([`claim_renewal`], STO-7.2). A
//! server serves the sessions it holds from memory ([`HeldSessions`], STO-7.7). What a step's
//! body holds is its owner's.
//!
//! Nothing here logs or prints an identifier, a `state`, a key, a nonce, a plaintext or a step.

mod claim;
mod held;
mod key;
mod last_used;
mod names;
mod seal;
mod sealed;
mod sealed_store;
mod session_step;

pub use claim::{ClaimOutcome, RENEWAL_WAIT, claim_renewal, takes_over};
pub use held::{HELD_SESSION_PERIOD, HeldSessions};
pub use key::{KeyIdentifier, SessionKeys};
pub use last_used::{LAST_USED_PERIOD, SessionUse, idle_end, writes_last_used};
pub use names::{AttemptState, SessionIdentifier, TokenGeneration, claim_sequence, is_sealed};
pub use seal::{LONGEST_SEALED_STEP, SHORTEST_SEALED_STEP, associated_data, open_step, seal_step};
pub use sealed::{SealedRead, SealedSteps};
pub use session_step::{SessionWrite, write_named_session_step, write_session_step};

#[cfg(test)]
mod tests;
