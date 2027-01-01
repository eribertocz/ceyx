//! The derivation of bytes from other bytes (RFC 5869), which the public fingerprint of a result
//! hashes each row with (ENG-7.2, RCT-2.3).

use std::fmt;

use aws_lc_rs::hkdf::{HKDF_SHA512, KeyType, Salt};

/// The salt of a derivation with HKDF-SHA-512, ready for any number of them. It shows nothing when
/// printed (ENG-3.10).
pub struct DerivationSalt(Salt);

/// The library derived nothing: more bytes were asked than the 16 320 of the standard. An outcome,
/// not a failure: the caller decides what it means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotDerived;

/// The length asked, as the library reads it.
struct Length(usize);

impl KeyType for Length {
    fn len(&self) -> usize {
        self.0
    }
}

impl DerivationSalt {
    /// The salt `value`.
    ///
    /// ```
    /// use ceyx_crypto::DerivationSalt;
    ///
    /// assert_eq!(format!("{:?}", DerivationSalt::new(b"salt")), "DerivationSalt");
    /// ```
    #[must_use]
    pub fn new(value: &[u8]) -> Self {
        Self(Salt::new(HKDF_SHA512, value))
    }

    /// Fills `derived` with the bytes derived from `material` and `info`.
    ///
    /// ```
    /// use ceyx_crypto::DerivationSalt;
    ///
    /// let salt = DerivationSalt::new(b"salt");
    /// let (mut first, mut second) = ([0; 64], [0; 64]);
    /// salt.derive(b"a row", b"info", &mut first).unwrap();
    /// salt.derive(b"another row", b"info", &mut second).unwrap();
    /// assert_ne!(first, second);
    /// ```
    ///
    /// # Errors
    ///
    /// [`NotDerived`] when `derived` is longer than 16 320 bytes.
    pub fn derive(
        &self,
        material: &[u8],
        info: &[u8],
        derived: &mut [u8],
    ) -> Result<(), NotDerived> {
        self.0
            .extract(material)
            .expand(&[info], Length(derived.len()))
            .and_then(|output| output.fill(derived))
            .map_err(|_| NotDerived)
    }
}

impl fmt::Debug for DerivationSalt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("DerivationSalt")
    }
}
