//! Hashes (ENG-7.2).

use aws_lc_rs::digest::{SHA256, SHA256_OUTPUT_LEN, digest};

/// The SHA-256 of `bytes`.
///
/// ```
/// use ceyx_crypto::sha256;
///
/// let hash = sha256(b"abc");
/// assert_eq!(hash[..4], [0xba, 0x78, 0x16, 0xbf]);
/// assert_eq!(hash[28..], [0xf2, 0x00, 0x15, 0xad]);
/// ```
#[must_use]
pub fn sha256(bytes: &[u8]) -> [u8; SHA256_OUTPUT_LEN] {
    let mut hash = [0; SHA256_OUTPUT_LEN];
    hash.copy_from_slice(digest(&SHA256, bytes).as_ref());
    hash
}
