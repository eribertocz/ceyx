//! The keys that make and check the check value of a cursor (CON-31.2).

use std::fmt;

use ceyx_configuration::{KeyPath, SecretValue, Secrets};
use ceyx_contracts::error::Failure;
use ceyx_crypto::hmac_sha256;

/// The ASCII bytes each key of a cursor is made from (CON-31.2).
const CURSOR_LABEL: &[u8] = b"ceyx cursor";

/// The keys of cursors: for each key of `keys.sessions`, in the order of the configuration, the
/// HMAC-SHA-256 of `ceyx cursor` under it (CON-31.2). The first makes every check value; each
/// one checks. Their `Debug` shows only how many there are (ENG-3.10).
pub struct CursorKeys {
    /// The keys, the first first.
    keys: Vec<[u8; 32]>,
}

impl CursorKeys {
    /// The keys of the configured values of `keys.sessions` (the bytes each secret exposes), each
    /// exactly 64 lowercase hexadecimal digits (CFG-3.24), the first first.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when there is no value or a value is not of that form: the
    /// configuration refuses both before a server starts (CFG-3.24), so either is a defect.
    pub fn from_configured(values: &[&[u8]]) -> Result<Self, Failure> {
        let keys = values
            .iter()
            .map(|digits| {
                key_bytes(digits)
                    .map(|key| hmac_sha256(&key, CURSOR_LABEL))
                    .ok_or_else(Failure::internal)
            })
            .collect::<Result<Vec<_>, _>>()?;
        if keys.is_empty() {
            return Err(Failure::internal());
        }
        Ok(Self { keys })
    }

    /// The keys of the values of `keys.sessions` in `secrets` (CFG-3.24).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when `keys.sessions` has no value or one is not of its form,
    /// which the configuration refuses before a server starts.
    pub fn from_secrets(secrets: &Secrets) -> Result<Self, Failure> {
        let key = KeyPath::from_parts("keys", "sessions").ok_or_else(Failure::internal)?;
        let values = secrets.list(&key).ok_or_else(Failure::internal)?;
        let bytes: Vec<&[u8]> = values.iter().map(SecretValue::expose).collect();
        Self::from_configured(&bytes)
    }

    /// The check value of `message` under the first key.
    pub(super) fn check_value(&self, message: &[u8]) -> Option<[u8; 32]> {
        self.keys.first().map(|key| hmac_sha256(key, message))
    }

    /// Whether `value` is the check value of `message` under one of the keys.
    pub(super) fn checks(&self, message: &[u8], value: &[u8]) -> bool {
        self.keys
            .iter()
            .any(|key| same_bytes(&hmac_sha256(key, message), value))
    }
}

impl fmt::Debug for CursorKeys {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("CursorKeys")
            .field(&self.keys.len())
            .finish()
    }
}

/// Whether `first` and `second` hold the same bytes, compared in a time that depends only on
/// their lengths.
fn same_bytes(first: &[u8], second: &[u8]) -> bool {
    first.len() == second.len()
        && first
            .iter()
            .zip(second)
            .fold(0_u8, |difference, (left, right)| {
                difference | (left ^ right)
            })
            == 0
}

/// The 32 bytes the 64 lowercase hexadecimal digits `digits` write, or `None`.
fn key_bytes(digits: &[u8]) -> Option<[u8; 32]> {
    let mut bytes = [0_u8; 32];
    if digits.len() != bytes.len() * 2 {
        return None;
    }
    for (byte, pair) in bytes.iter_mut().zip(digits.chunks_exact(2)) {
        let high = super::text::digit(*pair.first()?)?;
        let low = super::text::digit(*pair.get(1)?)?;
        *byte = high * 16 + low;
    }
    Some(bytes)
}
