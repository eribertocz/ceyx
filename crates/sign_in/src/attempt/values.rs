//! The random values of an attempt: its `state`, `nonce` and PKCE verifier (SGN-3.1, SGN-3.2),
//! and the text of a secret, which is never printed (ENG-3.10).

use std::fmt;

use ceyx_clock_and_randomness::{Randomness, random_bytes};
use ceyx_contracts::error::Failure;
use ceyx_crypto::sha256;

use super::encoding::base64url;

/// The random bytes of each value of an attempt: 256 bits.
const VALUE_BYTES: usize = 32;

/// A text that is a secret or a token: it is read only through [`SecretText::expose`], and its
/// `Debug` writes `SecretText(..)` (SGN-1.3, ENG-3.10).
#[derive(Clone, PartialEq, Eq)]
pub struct SecretText(String);

impl SecretText {
    /// The secret `text`.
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

impl fmt::Debug for SecretText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretText(..)")
    }
}

/// The `state`, `nonce` and PKCE verifier of one attempt, each 256 random bits in base64url
/// (SGN-3.2, RFC 7636 section 4.1).
pub(super) struct AttemptValues {
    /// The `state`.
    pub(super) state: SecretText,
    /// The `nonce`.
    pub(super) nonce: SecretText,
    /// The PKCE verifier.
    pub(super) verifier: SecretText,
}

impl AttemptValues {
    /// New values from `randomness`, the port of Clock and randomness (SGN-1.6).
    ///
    /// # Errors
    ///
    /// The failure of `randomness`, unchanged.
    pub(super) fn new(randomness: &dyn Randomness) -> Result<Self, Failure> {
        let value = || {
            random_bytes::<VALUE_BYTES>(randomness).map(|bytes| SecretText::new(base64url(&bytes)))
        };
        Ok(Self {
            state: value()?,
            nonce: value()?,
            verifier: value()?,
        })
    }

    /// The PKCE challenge of the verifier with the method `S256`: the base64url of its SHA-256
    /// (RFC 7636 section 4.2, SGN-3.1).
    pub(super) fn challenge(&self) -> String {
        challenge_of(&self.verifier)
    }
}

/// The `S256` challenge of `verifier` (RFC 7636 section 4.2).
pub(super) fn challenge_of(verifier: &SecretText) -> String {
    base64url(&sha256(verifier.expose().as_bytes()))
}
