//! The sealing of a stored step: AES-256-GCM with a random 96-bit nonce (SGN-4.2, STO-7.6).

use std::fmt;

use aws_lc_rs::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use ceyx_clock_and_randomness::{Randomness, random_bytes};
use ceyx_contracts::error::Failure;

/// The length of the tag of AES-256-GCM.
const TAG_LENGTH: usize = 16;

/// An AES-256-GCM key. It holds only the library's key: its bytes cannot be read back, and its
/// `Debug` never shows them (ENG-3.10, SGN-11.3).
pub struct SealingKey(LessSafeKey);

impl SealingKey {
    /// The key of `bytes`.
    ///
    /// ```
    /// use ceyx_crypto::SealingKey;
    ///
    /// let key = SealingKey::from_bytes([7; 32]).unwrap();
    /// assert_eq!(format!("{key:?}"), "SealingKey(..)");
    /// ```
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the library refuses the key.
    pub fn from_bytes(bytes: [u8; 32]) -> Result<Self, Failure> {
        UnboundKey::new(&AES_256_GCM, &bytes)
            .map(|key| Self(LessSafeKey::new(key)))
            .ok()
            .ok_or_else(Failure::internal)
    }
}

impl fmt::Debug for SealingKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SealingKey(..)")
    }
}

/// The sealed bytes did not open: a wrong key, wrong associated data, a changed byte or too few
/// bytes. An outcome, not a failure: the caller decides what it means. It says nothing about the
/// cause.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotOpened;

/// `plaintext` sealed under `key`, bound to `associated_data`: the 12 bytes of a nonce taken
/// from `randomness`, then the ciphertext, then the 16-byte tag (STO-7.6). Its length is always
/// `plaintext.len() + 28`.
///
/// ```
/// use ceyx_clock_and_randomness::ScriptedRandomness;
/// use ceyx_crypto::{SealingKey, seal};
///
/// let key = SealingKey::from_bytes([7; 32]).unwrap();
/// let randomness = ScriptedRandomness::new(vec![1; 12]);
/// let sealed = seal(&key, &randomness, b"step", b"plaintext").unwrap();
/// assert_eq!(sealed[..12], [1; 12]);
/// assert_eq!(sealed.len(), b"plaintext".len() + 28);
/// ```
///
/// # Errors
///
/// The failure of `randomness`, unchanged; [`Failure::internal`] when the library fails.
pub fn seal(
    key: &SealingKey,
    randomness: &dyn Randomness,
    associated_data: &[u8],
    plaintext: &[u8],
) -> Result<Vec<u8>, Failure> {
    let nonce = random_bytes::<NONCE_LEN>(randomness)?;
    let mut ciphertext = plaintext.to_vec();
    let tag = key
        .0
        .seal_in_place_separate_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(associated_data),
            &mut ciphertext,
        )
        .ok()
        .ok_or_else(Failure::internal)?;
    let mut sealed = Vec::with_capacity(NONCE_LEN + ciphertext.len() + TAG_LENGTH);
    sealed.extend_from_slice(&nonce);
    sealed.extend_from_slice(&ciphertext);
    sealed.extend_from_slice(tag.as_ref());
    Ok(sealed)
}

/// The plaintext of `sealed`, the bytes [`seal`] gave under `key` and `associated_data`.
///
/// ```
/// use ceyx_clock_and_randomness::ScriptedRandomness;
/// use ceyx_crypto::{NotOpened, SealingKey, open, seal};
///
/// let key = SealingKey::from_bytes([7; 32]).unwrap();
/// let randomness = ScriptedRandomness::new(vec![1; 12]);
/// let sealed = seal(&key, &randomness, b"step", b"plaintext").unwrap();
/// assert_eq!(open(&key, b"step", &sealed).unwrap(), b"plaintext");
/// assert_eq!(open(&key, b"another step", &sealed), Err(NotOpened));
/// ```
///
/// # Errors
///
/// [`NotOpened`] when `sealed` is shorter than 28 bytes or does not open under `key` and
/// `associated_data`.
pub fn open(key: &SealingKey, associated_data: &[u8], sealed: &[u8]) -> Result<Vec<u8>, NotOpened> {
    if sealed.len() < NONCE_LEN + TAG_LENGTH {
        return Err(NotOpened);
    }
    let (nonce, ciphertext_and_tag) = sealed.split_at(NONCE_LEN);
    let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| NotOpened)?;
    let mut in_out = ciphertext_and_tag.to_vec();
    let plaintext_length = key
        .0
        .open_in_place(nonce, Aad::from(associated_data), &mut in_out)
        .map_err(|_| NotOpened)?
        .len();
    in_out.truncate(plaintext_length);
    Ok(in_out)
}
