//! Property tests of the base64url encoding of JWS and JWK (RFC 7515, section 2; RFC 4648,
//! section 5) and of the determinism of what Crypto writes: ENG-5.6.
//!
//! The encoding is private to the crate; this test compiles its source file as a module of its
//! own, so that the property holds for the code the crate ships without widening its interface.

#![cfg(test)]

mod property;

#[path = "../src/base64url.rs"]
mod base64url;

use ceyx_crypto::{hmac_sha256, sha256};
use proptest::collection::vec;
use proptest::prelude::{Strategy, any, prop_assert, prop_assert_eq, prop_oneof};
use proptest::string::string_regex;

/// The characters of base64url.
const ALPHABET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Any bytes, short and long.
fn bytes() -> impl Strategy<Value = Vec<u8>> {
    prop_oneof![vec(any::<u8>(), 0..8), vec(any::<u8>(), 0..512)]
}

/// Texts of base64url characters of any length, and texts with other characters.
fn texts() -> impl Strategy<Value = String> {
    prop_oneof![
        4 => string_regex("[A-Za-z0-9_-]{0,64}").unwrap(),
        1 => string_regex("[A-Za-z0-9_+/=-]{0,16}").unwrap(),
        1 => any::<String>(),
    ]
}

#[test]
fn eng_5_6_base64url_round_trip_of_any_bytes() {
    property::check(&bytes(), |bytes| {
        let text = base64url::encode(&bytes);
        prop_assert!(
            text.chars().all(|character| ALPHABET.contains(character)),
            "{text}"
        );
        prop_assert_eq!(text.len(), (bytes.len() * 4).div_ceil(3));
        prop_assert_eq!(base64url::decode(&text), Some(bytes));
        Ok(())
    });
}

#[test]
fn eng_5_6_base64url_decodes_only_exact_encodings() {
    property::check(&texts(), |text| {
        if let Some(bytes) = base64url::decode(&text) {
            prop_assert_eq!(base64url::encode(&bytes), text);
        }
        Ok(())
    });
}

#[test]
fn eng_5_6_base64url_fixed_cases() {
    assert_eq!(base64url::encode(b""), "");
    assert_eq!(base64url::encode(&[0xfb, 0xff]), "-_8");
    assert_eq!(base64url::decode("-_8"), Some(vec![0xfb, 0xff]));
    assert_eq!(base64url::decode("-_9"), None);
    assert_eq!(base64url::decode("A"), None);
    assert_eq!(base64url::decode("AA=="), None);
}

#[test]
fn eng_5_6_crypto_determinism_of_the_digest_and_the_code() {
    property::check(&(bytes(), bytes()), |(key, message)| {
        prop_assert_eq!(sha256(&message), sha256(&message.clone()));
        prop_assert_eq!(
            hmac_sha256(&key, &message),
            hmac_sha256(&key.clone(), &message.clone())
        );
        prop_assert_eq!(
            base64url::encode(&message),
            base64url::encode(&message.clone())
        );
        Ok(())
    });
}
