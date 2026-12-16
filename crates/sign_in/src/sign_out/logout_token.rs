//! The logout token of a back-channel sign-out (SGN-7.2, CON-45.7): checked as the ID token
//! is by SGN-3.9 to SGN-3.13 and SGN-3.15, then what it carries.

use std::fmt;

use ceyx_contracts::document::Node;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_index::session::SessionPerson;

use crate::attempt::SecretText;
use crate::id_token::{CheckedLogoutToken, LogoutTokenExpectations, check_logout_token};

/// The member of `events` that makes a token a logout token (CON-45.7).
pub const BACK_CHANNEL_EVENT: &str = "http://schemas.openid.net/event/backchannel-logout";

/// The sessions a logout token names (SGN-7.2).
#[derive(Clone, PartialEq, Eq)]
pub enum LogoutTarget {
    /// The sessions of the provider's session `sid`.
    Sid(String),
    /// The sessions of the person, when the token has no `sid`.
    Person(SessionPerson),
}

/// A logout token accepted (SGN-7.2): the pair (`iss`, `jti`) that names it and the sessions it
/// names. Its `Debug` shows none of them (SGN-1.3).
#[derive(Clone, PartialEq, Eq)]
pub struct LogoutToken {
    /// `iss`, the configured issuer.
    pub issuer: String,
    /// `jti`.
    pub jti: String,
    /// The sessions it names.
    pub target: LogoutTarget,
}

impl fmt::Debug for LogoutTarget {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sid(_) => formatter.write_str("Sid(..)"),
            Self::Person(_) => formatter.write_str("Person(..)"),
        }
    }
}

impl fmt::Debug for LogoutToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("LogoutToken(..)")
    }
}

/// Reads the logout token `token` against `expected` (SGN-7.2, CON-45.7): it passes SGN-3.9 to
/// SGN-3.13 and SGN-3.15; its `events` is an object whose member [`BACK_CHANNEL_EVENT`] is an
/// object; it has a `jti`, a `sub` or a `sid`, each a text, and no `nonce`. Its `typ` is not
/// read.
///
/// # Errors
///
/// `CYX_SIGN_TOKEN_INVALID` when any of these fails, without saying which.
pub fn read_logout_token(
    token: &SecretText,
    expected: &LogoutTokenExpectations<'_>,
) -> Result<LogoutToken, Failure> {
    let checked = check_logout_token(token, expected).map_err(|_| token_invalid())?;
    let carries_event = matches!(
        checked.claim("events"),
        Some(Node::Object(events)) if events
            .iter()
            .any(|(name, value)| name == BACK_CHANNEL_EVENT && matches!(value, Node::Object(_)))
    );
    let jti = match checked.claim("jti") {
        Some(Node::Text(jti)) => jti.clone(),
        _ => return Err(token_invalid()),
    };
    let target = target_of(&checked, expected.issuer)?;
    if !carries_event || checked.claim("nonce").is_some() {
        return Err(token_invalid());
    }
    Ok(LogoutToken {
        issuer: expected.issuer.to_owned(),
        jti,
        target,
    })
}

/// The sessions `checked` names: those of its `sid`, else those of the person of `issuer` and
/// its `sub`.
///
/// # Errors
///
/// `CYX_SIGN_TOKEN_INVALID` when `sid` or `sub` is present and not a text, or when both are
/// absent.
fn target_of(checked: &CheckedLogoutToken, issuer: &str) -> Result<LogoutTarget, Failure> {
    let text_of = |name| match checked.claim(name) {
        None => Ok(None),
        Some(Node::Text(value)) => Ok(Some(value.clone())),
        Some(_) => Err(token_invalid()),
    };
    match (text_of("sid")?, text_of("sub")?) {
        (Some(sid), _) => Ok(LogoutTarget::Sid(sid)),
        (None, Some(subject)) => Ok(LogoutTarget::Person(SessionPerson::new(
            issuer.to_owned(),
            subject,
        ))),
        (None, None) => Err(token_invalid()),
    }
}

/// `CYX_SIGN_TOKEN_INVALID` (CON-45.7).
fn token_invalid() -> Failure {
    Failure::new(ErrorCode::SIGN_TOKEN_INVALID)
}
