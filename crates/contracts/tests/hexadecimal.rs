//! Property tests of the hexadecimal digits of the identity of a document (CON-1.5): ENG-5.6.

#![cfg(test)]

mod property;

use ceyx_contracts::document::DocumentIdentity;
use ceyx_contracts::document::patterns::is_identity;
use proptest::prelude::{any, prop_assert, prop_assert_eq};

/// The bytes of the lowercase hexadecimal digits `digits`, or `None` when they are not.
fn bytes_of(digits: &str) -> Option<Vec<u8>> {
    let value = |digit: u8| match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    };
    digits
        .as_bytes()
        .chunks(2)
        .map(|pair| match pair {
            [high, low] => Some(value(*high)? << 4 | value(*low)?),
            _ => None,
        })
        .collect()
}

#[test]
fn eng_5_6_hexadecimal_round_trip_of_the_identity() {
    property::check(&any::<[u8; 32]>(), |hash| {
        let identity = DocumentIdentity::of(b"", &|_| hash);
        let text = identity.as_str();
        prop_assert!(is_identity(text), "{text}");
        let digits = text.strip_prefix("sha256:").unwrap();
        prop_assert_eq!(bytes_of(digits), Some(hash.to_vec()));
        Ok(())
    });
}

#[test]
fn eng_5_6_hexadecimal_fixed_cases() {
    let identity = DocumentIdentity::of(b"", &|_| [0xab; 32]);
    assert_eq!(identity.as_str(), format!("sha256:{}", "ab".repeat(32)));
    let zero = DocumentIdentity::of(b"", &|_| [0x00; 32]);
    assert_eq!(zero.as_str(), format!("sha256:{}", "00".repeat(32)));
}
