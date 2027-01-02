//! Whether an access token is one Accipiter will take (SGN-5.2): asked at sign-in and after every
//! renewal, first by the token itself, then once by Accipiter.
//!
//! - [`TokenAcceptance`]: what is known of a token, kept with the session.
//! - [`AccipiterTokens`]: the port by which a sign-in and a renewal ask; [`TokenCheck`] is the real
//!   one, and [`NoAccipiter`] that of an installation without one.
//!
//! What a token says is read here without trusting it for anything else: only Accipiter verifies it.
//! Nothing here logs or prints a token or a claim (SGN-1.3).

mod acceptance;
mod check;
mod claims;

pub use acceptance::{
    AcceptanceFuture, AccipiterTokens, CheckedToken, NoAccipiter, TokenAcceptance, TokenRefusal,
};
pub use check::{TokenCheck, no_data};

#[cfg(test)]
pub(crate) mod tests;
