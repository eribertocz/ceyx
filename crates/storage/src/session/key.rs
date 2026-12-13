//! The keys that protect stored sessions, and their identifiers (SGN-4.12, CFG-3.24).

use std::fmt;

use ceyx_contracts::error::Failure;
use ceyx_crypto::{SealingKey, sha256};

/// The ASCII bytes the identifier of a key starts from (SGN-4.12).
const IDENTIFIER_LABEL: &[u8] = b"ceyx.keys.sessions";

/// The identifier of a key of `keys.sessions` (SGN-4.12): the first 8 bytes of the SHA-256 of
/// `ceyx.keys.sessions` followed by the 32 bytes of the key. It is never configured.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyIdentifier([u8; 8]);

impl KeyIdentifier {
    /// The identifier of the key of the 32 bytes `key`.
    #[must_use]
    pub fn of(key: &[u8; 32]) -> Self {
        let mut message = IDENTIFIER_LABEL.to_vec();
        message.extend_from_slice(key);
        let digest = sha256(&message);
        let mut identifier = [0; 8];
        identifier.copy_from_slice(&digest[..8]);
        Self(identifier)
    }

    /// The identifier whose bytes are `bytes`, as the first 8 bytes of a sealed step carry it.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 8]) -> Self {
        Self(bytes)
    }

    /// The 8 bytes of the identifier.
    #[must_use]
    pub const fn bytes(&self) -> [u8; 8] {
        self.0
    }
}

/// One key of `keys.sessions` and its identifier. Its `Debug` shows only the identifier
/// (ENG-3.10).
struct SessionKey {
    /// The identifier of the key.
    identifier: KeyIdentifier,
    /// The key.
    key: SealingKey,
}

/// The keys of `keys.sessions` in the order of the configuration (SGN-4.12): the first seals
/// every new step; each one opens the steps sealed with it. Their `Debug` shows only their
/// identifiers.
pub struct SessionKeys {
    /// The first key of the configuration.
    first: SessionKey,
    /// The others, in the order of the configuration.
    others: Vec<SessionKey>,
}

impl SessionKeys {
    /// The keys of the configured values of `keys.sessions` (the bytes each secret exposes),
    /// each exactly 64 lowercase hexadecimal digits (SGN-4.12), the first first.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when there is no value or a value is not of that form: the
    /// configuration refuses both before a server starts (CFG-3.24), so either is a defect.
    pub fn from_configured(values: &[&[u8]]) -> Result<Self, Failure> {
        let mut keys = values.iter().copied().map(session_key);
        let first = keys.next().ok_or_else(Failure::internal)??;
        let others = keys.collect::<Result<_, _>>()?;
        Ok(Self { first, others })
    }

    /// The identifier and the key that seal every new step (SGN-4.12).
    pub(super) const fn sealing(&self) -> (KeyIdentifier, &SealingKey) {
        (self.first.identifier, &self.first.key)
    }

    /// The configured key whose identifier is `identifier`, if any (STO-7.6).
    pub(super) fn opening(&self, identifier: KeyIdentifier) -> Option<&SealingKey> {
        std::iter::once(&self.first)
            .chain(&self.others)
            .find(|key| key.identifier == identifier)
            .map(|key| &key.key)
    }
}

impl fmt::Debug for SessionKeys {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let identifiers: Vec<KeyIdentifier> = std::iter::once(&self.first)
            .chain(&self.others)
            .map(|key| key.identifier)
            .collect();
        formatter
            .debug_tuple("SessionKeys")
            .field(&identifiers)
            .finish()
    }
}

/// The key whose value is the 64 lowercase hexadecimal digits `digits`.
fn session_key(digits: &[u8]) -> Result<SessionKey, Failure> {
    let mut bytes = [0_u8; 32];
    if digits.len() != bytes.len() * 2 {
        return Err(Failure::internal());
    }
    for (byte, pair) in bytes.iter_mut().zip(digits.chunks_exact(2)) {
        let high = digit(pair[0]).ok_or_else(Failure::internal)?;
        let low = digit(pair[1]).ok_or_else(Failure::internal)?;
        *byte = high * 16 + low;
    }
    Ok(SessionKey {
        identifier: KeyIdentifier::of(&bytes),
        key: SealingKey::from_bytes(bytes)?,
    })
}

/// The value of the lowercase hexadecimal digit `digit`.
const fn digit(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}
