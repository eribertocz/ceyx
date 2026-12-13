//! The base64url encoding without padding of JWS and JWK (RFC 7515, section 2; RFC 4648,
//! section 5): an encoding, not a cryptographic primitive.

/// The alphabet of base64url, by value.
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// The base64url text of `bytes`, without padding.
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
