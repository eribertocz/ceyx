//! For whom a call to Accipiter is made.

use std::fmt;
use std::num::NonZeroU32;

/// The access token of a person for Accipiter (SGN-5.1). Its `Debug` shows nothing of it
/// (ENG-3.10).
#[derive(Clone, PartialEq, Eq)]
pub struct AccessToken(String);

impl AccessToken {
    /// The token `text`.
    #[must_use]
    pub const fn new(text: String) -> Self {
        Self(text)
    }

    /// The text: the only way to read it.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for AccessToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AccessToken(..)")
    }
}

/// The ticket of a session of Accipiter, which follows the rules of a token (SGN-5.6). Its `Debug`
/// shows nothing of it (ENG-3.10).
#[derive(Clone, PartialEq, Eq)]
pub struct SessionTicket(String);

impl SessionTicket {
    /// The ticket `text`.
    #[must_use]
    pub const fn new(text: String) -> Self {
        Self(text)
    }

    /// The text: the only way to read it.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SessionTicket {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SessionTicket(..)")
    }
}

/// Whether Accipiter already accepted a token (SGN-5.2). Under the brake of SGN-5.7 only an
/// accepted one is sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenStanding {
    /// Accipiter answered a call with it by something else than `invalid_token`.
    Accepted,
    /// It was never sent.
    NotYetAccepted,
}

/// The `invalid_token` answers this server may receive in 60 seconds before it brakes: its share
/// of `accipiter.invalid_token_brake` (CFG-3.18) among the servers alive (SGN-5.7, ADM-5.3), which
/// the caller works out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BrakeShare(pub NonZeroU32);

/// For whom a call is made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caller {
    /// The token of the person.
    pub token: AccessToken,
    /// Whether Accipiter already accepted it.
    pub standing: TokenStanding,
    /// The share of this server of the brake, at the time of the call.
    pub brake: BrakeShare,
}
