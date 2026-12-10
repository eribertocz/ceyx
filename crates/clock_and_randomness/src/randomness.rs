//! The port of randomness (ENG-4.2).

use ceyx_contracts::error::Failure;

/// A source of random bytes. The real one is in Crypto; this crate makes none (ENG-7.2).
pub trait Randomness: Send + Sync {
    /// Fills `bytes` with random bytes.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the source cannot give bytes.
    fn fill(&self, bytes: &mut [u8]) -> Result<(), Failure>;
}

/// `N` random bytes of `randomness`.
///
/// # Errors
///
/// The failure of [`Randomness::fill`].
pub fn random_bytes<const N: usize>(randomness: &dyn Randomness) -> Result<[u8; N], Failure> {
    let mut bytes = [0; N];
    randomness.fill(&mut bytes)?;
    Ok(bytes)
}
