//! HKDF-SHA-512 (RFC 5869), against values computed by another implementation of the standard,
//! that of the Python library `hmac` with `hashlib`: RFC 5869 gives test vectors for SHA-256 and
//! SHA-1 only.

use crate::{DerivationSalt, NotDerived};

/// The key material, salt and info of test case 1 of RFC 5869.
const MATERIAL: [u8; 22] = [0x0B; 22];
const SALT: [u8; 13] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
const INFO: [u8; 10] = [0xF0, 0xF1, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6, 0xF7, 0xF8, 0xF9];

/// The 42 bytes derived.
const DERIVED: [u8; 42] = [
    0x83, 0x23, 0x90, 0x08, 0x6C, 0xDA, 0x71, 0xFB, 0x47, 0x62, 0x5B, 0xB5, 0xCE, 0xB1, 0x68, 0xE4,
    0xC8, 0xE2, 0x6A, 0x1A, 0x16, 0xED, 0x34, 0xD9, 0xFC, 0x7F, 0xE9, 0x2C, 0x14, 0x81, 0x57, 0x93,
    0x38, 0xDA, 0x36, 0x2C, 0xB8, 0xD9, 0xF9, 0x25, 0xD7, 0xCB,
];

#[test]
fn eng_7_2_rct_2_3_a_derivation_gives_the_bytes_of_the_standard() {
    let mut derived = [0; 42];
    let salt = DerivationSalt::new(&SALT);
    salt.derive(&MATERIAL, &INFO, &mut derived).unwrap();
    assert_eq!(derived, DERIVED);
}

#[test]
fn eng_7_2_a_derivation_longer_than_the_standard_allows_is_refused() {
    let salt = DerivationSalt::new(&SALT);
    let mut longest = vec![0; 255 * 64];
    assert_eq!(salt.derive(&MATERIAL, &INFO, &mut longest), Ok(()));
    longest.push(0);
    let refusal = salt.derive(&MATERIAL, &INFO, &mut longest);
    assert_eq!(refusal, Err(NotDerived));
}

#[test]
fn eng_3_10_a_salt_shows_nothing_when_printed() {
    let salt = DerivationSalt::new(b"MARKED");
    assert_eq!(format!("{salt:?}"), "DerivationSalt");
}
