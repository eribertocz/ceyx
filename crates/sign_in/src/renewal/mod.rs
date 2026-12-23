//! Renewal of the access token, one at a time, and the groups read again at renewal
//! (SGN-5.3 to SGN-5.5, SGN-6.5, SGN-6.6, ROL-1.7, ROL-8.2).
//!
//! The access token of a session is renewed 60 seconds before it expires, and a token known to
//! have expired is never sent ([`renewal_due`], [`access_token_sendable`], SGN-5.3).
//!
//! [`Renewals::renew`] renews one session at a time across servers (SGN-5.4): the server that
//! creates the renewal claim of the session's token generation renews; the others watch the
//! session ([`Renewal::Watching`], [`Renewals::watch`]) and take the claim over when it has no
//! result after 30 seconds. The renewing server refreshes the tokens at the provider, proved as
//! the code exchange is (SGN-1.1). When the provider refuses, the session ends; when it cannot
//! be reached, the session goes on while its access token is valid, and the renewal is tried
//! again after 1 second, then doubling up to 60 seconds, each pause with its random part
//! ([`Renewal::Unreachable`], [`Renewals::retry`], SGN-5.5).
//!
//! Each of the three has a first part ([`Renewals::start_renew`], [`Renewals::start_watch`],
//! [`Renewals::start_retry`]) and a last one ([`Renewals::keep`]), which need the sessions of the
//! server, and between them the question to the provider ([`Renewals::ask`]), which needs nothing
//! of it: a provider that does not answer makes no request wait (REL-5.1). A session of another
//! issuer than the provider's is ended before its refresh token is read (REL-5.6).
//!
//! A server in read-only mode claims no renewal, so it uses no refresh token; a renewal the mode
//! met between its claim and its step is kept in memory and written after the mode
//! ([`Renewal::Unwritten`], [`Renewals::write_kept`], ADM-6.6).
//!
//! Each renewal is the same person (SGN-6.5): an ID token it brings passes the checks of
//! sign-in but the `nonce`, and its `iss` and `sub`, and the `sub` of the user information, are
//! the session's. The groups are read again (SGN-6.1): from the ID token, or from the user
//! information when the groups come from it or the renewal brings no ID token (SGN-6.6). The
//! role and the groups are rewritten in the session's step (SGN-6.2, ROL-1.7); a person whose
//! groups give no role any more loses the session at that renewal, before the token expires
//! (SGN-4.3, ROL-8.2). On any failure or doubt the session ends (SGN-1.2).
//!
//! Nothing here logs or prints a token, an identifier or a claim (SGN-1.3, ENG-3.10).

mod claim;
mod due;
mod end;
mod outcome;
mod parts;
mod pauses;
mod person;
mod renewals;
mod tokens;
mod write;

pub use due::{RENEWAL_AHEAD, access_token_sendable, renewal_due};
pub use outcome::{HeldClaim, KeptRenewal, Renewal, WatchedClaim};
pub use parts::{AskedRenewal, ClaimedRenewal, RenewalStart};
pub use pauses::{FIRST_PAUSE, LONGEST_PAUSE, retry_pause};
pub use renewals::{RenewalSettings, Renewals};

#[cfg(test)]
mod tests;
