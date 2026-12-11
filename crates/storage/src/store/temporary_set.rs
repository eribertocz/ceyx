//! A set of temporary credentials (STO-4.19): a key identifier, a secret key, a session token
//! and an expiry.

use std::fmt;
use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;

use super::s3_time::parse_expiry;
use super::signing_keys::SigningKeys;
use super::static_keys::checked;

/// The time before its expiry from which a set is renewed (STO-4.19).
const RENEWAL_MARGIN: Duration = Duration::from_mins(5);

/// A failed attempt to obtain a set (STO-4.19). It carries nothing: no value read to obtain a
/// set is ever kept in a failure (ADM-6.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct AttemptFailed;

/// A set of temporary credentials. Its `Debug` shows no value (ENG-3.10).
pub(super) struct TemporarySet {
    /// The key identifier.
    key_identifier: String,
    /// The secret key.
    secret_key: String,
    /// The session token.
    session_token: String,
    /// The instant it expires.
    expiry: WallTime,
}

/// The four texts of an answer, before they are checked.
pub(super) struct AnswerValues {
    /// The key identifier.
    pub(super) key_identifier: String,
    /// The secret key.
    pub(super) secret_key: String,
    /// The session token.
    pub(super) session_token: String,
    /// The expiry, as written in the answer.
    pub(super) expiry: String,
}

impl TemporarySet {
    /// The set of `values`, each checked as a static key is, and the expiry read as RFC 3339 in
    /// UTC.
    ///
    /// # Errors
    ///
    /// [`AttemptFailed`] when a value is empty or not visible ASCII, or the expiry is not an
    /// instant of the form STO-4.19 accepts.
    pub(super) fn new(values: AnswerValues) -> Result<Self, AttemptFailed> {
        let valid = |value: String| checked(value).map_err(|_| AttemptFailed);
        Ok(Self {
            key_identifier: valid(values.key_identifier)?,
            secret_key: valid(values.secret_key)?,
            session_token: valid(values.session_token)?,
            expiry: parse_expiry(values.expiry.as_bytes()).ok_or(AttemptFailed)?,
        })
    }

    /// Whether less than 5 minutes remain before its expiry at `now` (STO-4.19).
    pub(super) fn is_due_for_renewal(&self, now: WallTime) -> bool {
        (now + RENEWAL_MARGIN).is_none_or(|limit| limit > self.expiry)
    }

    /// Whether it has expired at `now`.
    pub(super) fn has_expired(&self, now: WallTime) -> bool {
        now >= self.expiry
    }
}

impl SigningKeys for TemporarySet {
    fn key_identifier(&self) -> &str {
        &self.key_identifier
    }

    fn secret_key(&self) -> &str {
        &self.secret_key
    }

    fn session_token(&self) -> Option<&str> {
        Some(&self.session_token)
    }
}

impl fmt::Debug for TemporarySet {
    /// `TemporarySet { .. }`: never a value of the set (STO-4.19, ENG-3.10).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TemporarySet")
            .finish_non_exhaustive()
    }
}
