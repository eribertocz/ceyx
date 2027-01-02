//! Ceyx sessions: their identifier, what is kept, their ends and use, and the checks of every
//! request (SGN-4).
//!
//! A session is made at the end of a sign-in ([`Sessions::create`], [`NewSession`]): its
//! identifier is 256 bits of the randomness port, new at every sign-in, carried by the session
//! cookie and by nothing else (SGN-4.1, SGN-1.6). The server keeps per session the person, the
//! role, the groups used, the kind, the device kind ([`device_kind`], SGN-4.15), the tokens,
//! when it started, when it was last used and the provider's `sid` ([`SessionRecord`],
//! SGN-4.2), sealed in the sequence named by the digest of the identifier. Its creation is
//! announced in the feed and followed by `done`; its later steps, the end included
//! ([`Sessions::end`]), by their notice, so every server's index knows it (SGN-4.10).
//!
//! [`Sessions::of_request`] finds the session of a request by its cookie alone, from memory
//! when held (SGN-4.10), and refuses a request without a valid session with `not_signed_in`:
//! `CYX_SIGN_SESSION_ENDED` for a session that ended, by time ([`SessionLimits`], SGN-4.3,
//! SGN-4.9) or otherwise, `CYX_SIGN_REQUIRED` otherwise (SGN-4.5). A session whose issuer is no
//! longer configured ends at its next use ([`ConfiguredIssuers`], REL-5.6).
//! Only an act of the person ([`session_use`]) moves "last used" (SGN-4.8). "Now" comes from the
//! clock port (SGN-1.6).
//!
//! The openings of dashboards live with the session, each with its ticket of Accipiter
//! ([`StoredOpening`], CON-9.11, SGN-5.6), and are written by the name of its sequence
//! ([`Sessions::change_named`]).
//!
//! Nothing here logs or prints an identifier, a cookie or a token (SGN-1.3, ENG-3.10).

mod create;
mod device;
mod end;
mod header;
mod issuers;
mod limits;
mod named;
mod openings;
mod record;
mod request;
mod sessions;
mod usage;

pub use create::{CreatedSession, NewSession};
pub use device::device_kind;
pub use issuers::ConfiguredIssuers;
pub use limits::SessionLimits;
pub use openings::{
    MOST_OPENINGS, OPENING_LIFE, OPENING_USE_PERIOD, OpeningChange, StoredOpening, change_opening,
    keep_opening, new_open,
};
pub use record::{SessionRecord, SessionTokens};
pub use sessions::{Sessions, ValidSession};
pub use usage::session_use;

#[cfg(test)]
pub(crate) mod tests;
