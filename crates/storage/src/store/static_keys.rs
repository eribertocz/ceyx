//! The static keys of the store (STO-4.7, STO-4.17): read once, at start, and never shown.

use std::fmt;

use ceyx_contracts::error::Failure;

use super::failures::unavailable;
use super::signing_keys::SigningKeys;

/// The variable of the key identifier.
const KEY_IDENTIFIER_VARIABLE: &str = "AWS_ACCESS_KEY_ID";

/// The variable of the secret key.
const SECRET_KEY_VARIABLE: &str = "AWS_SECRET_ACCESS_KEY";

/// The variable of the optional session token.
const SESSION_TOKEN_VARIABLE: &str = "AWS_SESSION_TOKEN";

/// The static keys of the store: a key identifier, a secret key and an optional session token.
/// Its `Debug` shows none of them (STO-4.17).
pub struct StaticKeys {
    /// The key identifier.
    key_identifier: String,
    /// The secret key.
    secret_key: String,
    /// The session token, when the keys are temporary.
    session_token: Option<String>,
}

impl StaticKeys {
    /// The keys of the variables `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and, when it is
    /// set, `AWS_SESSION_TOKEN`, each read through `variable`. A running server passes
    /// `|name| std::env::var(name).ok()`.
    ///
    /// # Errors
    ///
    /// `CYX_STO_UNAVAILABLE` when a key is missing, or a value is empty or holds a space or a
    /// character outside visible ASCII.
    pub fn from_environment(variable: &dyn Fn(&str) -> Option<String>) -> Result<Self, Failure> {
        let session_token = variable(SESSION_TOKEN_VARIABLE).map(checked).transpose()?;
        Ok(Self {
            key_identifier: checked(variable(KEY_IDENTIFIER_VARIABLE).ok_or_else(unavailable)?)?,
            secret_key: checked(variable(SECRET_KEY_VARIABLE).ok_or_else(unavailable)?)?,
            session_token,
        })
    }

    /// The keys of a file of exactly two lines, the key identifier and then the secret key,
    /// with one final line end (`\n` or `\r\n`) allowed.
    ///
    /// # Errors
    ///
    /// `CYX_STO_UNAVAILABLE` when the text is not two such lines, or a line is empty or holds a
    /// space or a character outside visible ASCII.
    pub fn from_file_text(text: &str) -> Result<Self, Failure> {
        let text = text
            .strip_suffix("\r\n")
            .or_else(|| text.strip_suffix('\n'))
            .unwrap_or(text);
        let (first, second) = text.split_once('\n').ok_or_else(unavailable)?;
        let first = first.strip_suffix('\r').unwrap_or(first);
        Ok(Self {
            key_identifier: checked(first.to_owned())?,
            secret_key: checked(second.to_owned())?,
            session_token: None,
        })
    }
}

impl SigningKeys for StaticKeys {
    fn key_identifier(&self) -> &str {
        &self.key_identifier
    }

    fn secret_key(&self) -> &str {
        &self.secret_key
    }

    fn session_token(&self) -> Option<&str> {
        self.session_token.as_deref()
    }
}

impl fmt::Debug for StaticKeys {
    /// `StaticKeys { .. }`: never a key (STO-4.17, ENG-3.10).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("StaticKeys").finish_non_exhaustive()
    }
}

/// `value` when it is not empty and every character is visible ASCII, without spaces: a value
/// that can be sent in a header. The values of a temporary set are checked the same way
/// (STO-4.19).
pub(super) fn checked(value: String) -> Result<String, Failure> {
    if !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_graphic()) {
        Ok(value)
    } else {
        Err(unavailable())
    }
}
