//! The base64url encoding without padding of JWS and JWK (RFC 7515, section 2; RFC 4648,
//! section 5): an encoding, not a cryptographic primitive.

/// The alphabet of base64url, by value.
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// The base64url text of `bytes`, without padding.
///
/// ```
/// use ceyx_crypto::{SignedContent, SigningKey, sign_compact_jws};
///
/// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
/// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
/// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
/// # let document = [prefix.as_slice(), seed].concat();
/// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
/// let key = SigningKey::from_pkcs8(&document).unwrap();
/// let jws = sign_compact_jws(&key, SignedContent::DayDigest, b"{}").unwrap();
/// // The second part of a JWS is the encoding of its payload.
/// assert_eq!(jws.split('.').nth(1), Some("e30"));
/// ```
#[must_use]
pub fn encode(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let mut group = [0_u8; 3];
        group[..chunk.len()].copy_from_slice(chunk);
        let [first, second, third] = group;
        let indices = [
            first >> 2,
            ((first & 0x03) << 4) | (second >> 4),
            ((second & 0x0f) << 2) | (third >> 6),
            third & 0x3f,
        ];
        for index in &indices[..=chunk.len()] {
            text.push(char::from(ALPHABET[usize::from(*index)]));
        }
    }
    text
}

/// The bytes of the base64url text `text`, or `None` when it is not the exact encoding of some
/// bytes: a character outside the alphabet (padding included), a length that leaves one
/// character alone, or bits left over that are not zero.
///
/// ```
/// use ceyx_contracts::document::canonical_bytes;
/// use ceyx_crypto::{
///     JsonWebKeySet, JwsRefusal, SignatureAlgorithm, SignedContent, SigningKey, public_key_set,
///     sign_compact_jws, verify_compact_jws,
/// };
///
/// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
/// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
/// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
/// # let document = [prefix.as_slice(), seed].concat();
/// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
/// let key = SigningKey::from_pkcs8(&document).unwrap();
/// let jws = sign_compact_jws(&key, SignedContent::DayDigest, b"{}").unwrap();
/// let keys = JsonWebKeySet::read(&canonical_bytes(&public_key_set(&[key]))).unwrap();
/// let verify = |token: &str| verify_compact_jws(token, &[SignatureAlgorithm::EdDsa], &keys);
/// assert_eq!(verify(&jws).unwrap().payload(), b"{}");
/// // The same payload with padding is not the exact encoding of any bytes.
/// assert_eq!(verify(&jws.replace(".e30.", ".e30=.")), Err(JwsRefusal::NotCompact));
/// ```
#[must_use]
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let values = text.bytes().map(value_of).collect::<Option<Vec<u8>>>()?;
    let mut bytes = Vec::with_capacity(values.len() * 3 / 4);
    for chunk in values.chunks(4) {
        let mut group = [0_u8; 4];
        group[..chunk.len()].copy_from_slice(chunk);
        let [first, second, third, fourth] = group;
        let left_over = match chunk.len() {
            2 => second & 0x0f,
            3 => third & 0x03,
            4 => 0,
            _ => return None,
        };
        if left_over != 0 {
            return None;
        }
        let decoded = [
            (first << 2) | (second >> 4),
            (second << 4) | (third >> 2),
            (third << 6) | fourth,
        ];
        bytes.extend_from_slice(&decoded[..chunk.len() - 1]);
    }
    Some(bytes)
}

/// The value of one character of the alphabet.
fn value_of(character: u8) -> Option<u8> {
    match character {
        b'A'..=b'Z' => Some(character - b'A'),
        b'a'..=b'z' => Some(character - b'a' + 26),
        b'0'..=b'9' => Some(character - b'0' + 52),
        b'-' => Some(62),
        b'_' => Some(63),
        _ => None,
    }
}
