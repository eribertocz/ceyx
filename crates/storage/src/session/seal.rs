//! The sealing of a step of a session, a sign-in attempt or a renewal claim, and its opening
//! (SGN-4.2, STO-7.6).

use ceyx_clock_and_randomness::Randomness;
use ceyx_contracts::error::Failure;
use ceyx_crypto::{NotOpened, open, seal};

use super::key::{KeyIdentifier, SessionKeys};
use crate::sequence::{SequenceName, StepNumber};

/// The bytes of a key identifier at the start of a sealed step (STO-7.6).
const IDENTIFIER_BYTES: usize = 8;

/// The fewest bytes of a sealed step: the key identifier, the nonce, one byte of ciphertext
/// and the tag (STO-7.6).
pub const SHORTEST_SEALED_STEP: u64 = 37;

/// The most bytes of a sealed step: the key identifier, the nonce, 5 000 000 bytes of
/// ciphertext and the tag (STO-7.6).
pub const LONGEST_SEALED_STEP: u64 = 5_000_036;

/// The associated data of step `number` of `sequence` sealed under the key `identifier`
/// (STO-7.6): the length of the sequence name in 2 bytes, big-endian; the name, one byte per
/// character; the number in 8 bytes, big-endian; the 8 bytes of the identifier.
///
/// # Errors
///
/// [`Failure::internal`] when the name is longer than 2 bytes can count, which its form
/// excludes.
pub fn associated_data(
    sequence: &SequenceName,
    number: StepNumber,
    identifier: KeyIdentifier,
) -> Result<Vec<u8>, Failure> {
    let name = sequence.as_str().as_bytes();
    let length = u16::try_from(name.len()).map_err(|_| Failure::internal())?;
    let mut data = Vec::with_capacity(2 + name.len() + 8 + IDENTIFIER_BYTES);
    data.extend_from_slice(&length.to_be_bytes());
    data.extend_from_slice(name);
    data.extend_from_slice(&number.get().to_be_bytes());
    data.extend_from_slice(&identifier.bytes());
    Ok(data)
}

/// The object of step `number` of `sequence` holding `plaintext`, the canonical bytes of its
/// `ceyx.step` (STO-7.6): sealed with AES-256-GCM under the first key of `keys`, with a nonce
/// of 12 bytes of `randomness`. The object is the key identifier, the nonce, the ciphertext and
/// the tag, and nothing else.
///
/// # Errors
///
/// The failure of `randomness`, unchanged; [`Failure::internal`] when the library fails.
pub fn seal_step(
    keys: &SessionKeys,
    randomness: &dyn Randomness,
    sequence: &SequenceName,
    number: StepNumber,
    plaintext: &[u8],
) -> Result<Vec<u8>, Failure> {
    let (identifier, key) = keys.sealing();
    let data = associated_data(sequence, number, identifier)?;
    let sealed = seal(key, randomness, &data, plaintext)?;
    let mut object = Vec::with_capacity(IDENTIFIER_BYTES + sealed.len());
    object.extend_from_slice(&identifier.bytes());
    object.extend_from_slice(&sealed);
    Ok(object)
}

/// The plaintext of `object`, read as step `number` of `sequence`, the sequence and number of
/// its name (STO-7.6): opened with the configured key whose identifier is its first 8 bytes.
///
/// # Errors
///
/// [`NotOpened`] when `object` is shorter than 37 or longer than 5 000 036 bytes, when no key
/// of `keys` has its identifier, or when the tag fails.
pub fn open_step(
    keys: &SessionKeys,
    sequence: &SequenceName,
    number: StepNumber,
    object: &[u8],
) -> Result<Vec<u8>, NotOpened> {
    let length = u64::try_from(object.len()).map_err(|_| NotOpened)?;
    if !(SHORTEST_SEALED_STEP..=LONGEST_SEALED_STEP).contains(&length) {
        return Err(NotOpened);
    }
    let (identifier, sealed) = object.split_at(IDENTIFIER_BYTES);
    let mut bytes = [0; IDENTIFIER_BYTES];
    bytes.copy_from_slice(identifier);
    let identifier = KeyIdentifier::from_bytes(bytes);
    let key = keys.opening(identifier).ok_or(NotOpened)?;
    let data = associated_data(sequence, number, identifier).map_err(|_| NotOpened)?;
    open(key, &data, sealed)
}
