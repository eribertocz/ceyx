//! The names of the sealed sequences, by the digest of their identifiers (STO-2.3, STO-7.6).

use std::fmt;

use ceyx_contracts::error::Failure;
use ceyx_crypto::sha256;

use crate::sequence::SequenceName;

/// The prefix of the sequence of a session (STO-2.3).
const SESSIONS: &str = "sessions/";

/// The prefix of the sequence of a sign-in attempt (STO-2.3).
const SIGN_IN_ATTEMPTS: &str = "sign_in_attempts/";

/// The prefix of the sequence of a renewal claim (STO-2.3).
const RENEWAL_CLAIMS: &str = "renewal_claims/";

/// The largest token generation (STO-7.2).
const LARGEST_GENERATION: u64 = 999_999_999_999;

/// The identifier of a session: its 256 random bits (SGN-4.1). Its `Debug` never shows them
/// (ENG-3.10).
#[derive(Clone, PartialEq, Eq)]
pub struct SessionIdentifier([u8; 32]);

impl SessionIdentifier {
    /// The identifier whose bytes are `bytes`.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// The name of the session's sequence (STO-2.3): `sessions/` and the 64 lowercase
    /// hexadecimal digits of the SHA-256 of its 32 bytes, never the identifier (STO-7.6).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the name is not a sequence name, which its form excludes.
    pub fn sequence(&self) -> Result<SequenceName, Failure> {
        SequenceName::new(&format!("{SESSIONS}{}", self.digest()))
    }

    /// The 64 lowercase hexadecimal digits of the SHA-256 of the identifier.
    fn digest(&self) -> String {
        hexadecimal(&sha256(&self.0))
    }
}

impl fmt::Debug for SessionIdentifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SessionIdentifier(..)")
    }
}

/// The identifier of a sign-in attempt: the bytes of its `state` as sent to the provider
/// (SGN-3.2, STO-7.6). Its `Debug` never shows them (ENG-3.10).
#[derive(Clone, PartialEq, Eq)]
pub struct AttemptState(Vec<u8>);

impl AttemptState {
    /// The attempt whose `state` has the bytes `bytes`.
    #[must_use]
    pub const fn from_bytes(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// The name of the attempt's sequence (STO-2.3): `sign_in_attempts/` and the 64 lowercase
    /// hexadecimal digits of the SHA-256 of the bytes of its `state` (STO-7.6).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the name is not a sequence name, which its form excludes.
    pub fn sequence(&self) -> Result<SequenceName, Failure> {
        SequenceName::new(&format!(
            "{SIGN_IN_ATTEMPTS}{}",
            hexadecimal(&sha256(&self.0))
        ))
    }
}

impl fmt::Debug for AttemptState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AttemptState(..)")
    }
}

/// A generation of the tokens of a session: 1 for those a sign-in obtains, one higher at each
/// renewal, up to 999 999 999 999 (STO-7.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TokenGeneration(u64);

impl TokenGeneration {
    /// The generation of the tokens a sign-in obtains (STO-7.2).
    pub const FIRST: Self = Self(1);

    /// The generation `generation`, or `None` outside 1 to 999 999 999 999.
    #[must_use]
    pub const fn new(generation: u64) -> Option<Self> {
        if generation >= 1 && generation <= LARGEST_GENERATION {
            Some(Self(generation))
        } else {
            None
        }
    }

    /// The generation.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// The generation a renewal of this one writes, or `None` after the last (STO-7.2).
    #[must_use]
    pub const fn next(self) -> Option<Self> {
        Self::new(self.0 + 1)
    }
}

/// The name of the renewal claim of the tokens of generation `generation` of the session
/// `session` (STO-2.3, STO-7.2): `renewal_claims/`, the digits of the session's sequence, `/`
/// and the generation in decimal without leading zeros.
///
/// # Errors
///
/// [`Failure::internal`] when the name is not a sequence name, which its form excludes.
pub fn claim_sequence(
    session: &SessionIdentifier,
    generation: TokenGeneration,
) -> Result<SequenceName, Failure> {
    SequenceName::new(&format!(
        "{RENEWAL_CLAIMS}{}/{}",
        session.digest(),
        generation.get()
    ))
}

/// Whether the steps of `sequence` are sealed (STO-7.6, STO-11.19): a sequence under
/// `sessions/`, `sign_in_attempts/` or `renewal_claims/`.
#[must_use]
pub fn is_sealed(sequence: &SequenceName) -> bool {
    [SESSIONS, SIGN_IN_ATTEMPTS, RENEWAL_CLAIMS]
        .iter()
        .any(|prefix| sequence.as_str().starts_with(prefix))
}

/// The lowercase hexadecimal digits of `bytes`.
pub(super) fn hexadecimal(bytes: &[u8]) -> String {
    bytes
        .iter()
        .fold(String::new(), |text, byte| text + &format!("{byte:02x}"))
}
