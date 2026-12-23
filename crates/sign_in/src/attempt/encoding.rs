//! The encodings the requests to the provider use: base64url without padding (RFC 7636 for the
//! PKCE challenge), base64 with padding (the `Basic` scheme of RFC 7617) and the form encoding
//! of `application/x-www-form-urlencoded` (RFC 6749 appendix B).
//!
//! These are encodings, not cryptography (ENG-7.2): they arrange bytes as text.

/// The alphabet of base64url (RFC 4648 section 5).
const URL_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// The alphabet of base64 (RFC 4648 section 4).
const STANDARD_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The digits of a percent-encoded byte.
const UPPER_DIGITS: &[u8; 16] = b"0123456789ABCDEF";

/// The digits of a lowercase hexadecimal text.
const LOWER_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// `bytes` in base64url, without padding (RFC 4648 section 5, RFC 7636 appendix A).
pub(super) fn base64url(bytes: &[u8]) -> String {
    encode(bytes, URL_ALPHABET, false)
}

/// The bytes the unpadded base64url `text` writes (RFC 4648 section 5), or `None` when it is not
/// the one text that writes them (RFC 7515 section 2).
pub(crate) fn from_base64url(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len() * 3 / 4);
    for group in text.as_bytes().chunks(4) {
        let mut value = 0_u32;
        for digit in group {
            let sextet = URL_ALPHABET.iter().position(|known| known == digit)?;
            value = (value << 6) | u32::try_from(sextet).ok()?;
        }
        value <<= 6 * (4 - group.len());
        let [_, first, second, third] = value.to_be_bytes();
        bytes.extend_from_slice([first, second, third].get(..group.len() - 1)?);
    }
    (base64url(&bytes) == text).then_some(bytes)
}

/// `bytes` in base64, with padding (RFC 4648 section 4).
pub(super) fn base64(bytes: &[u8]) -> String {
    encode(bytes, STANDARD_ALPHABET, true)
}

/// `bytes` in the base64 of `alphabet`, padded with `=` when `padded`.
fn encode(bytes: &[u8], alphabet: &[u8; 64], padded: bool) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let first = group[0];
        let second = group.get(1).copied().unwrap_or(0);
        let third = group.get(2).copied().unwrap_or(0);
        let sextets = [
            first >> 2,
            ((first & 0x03) << 4) | (second >> 4),
            ((second & 0x0f) << 2) | (third >> 6),
            third & 0x3f,
        ];
        let kept = group.len() + 1;
        for sextet in &sextets[..kept] {
            text.push(char::from(alphabet[usize::from(*sextet)]));
        }
        if padded {
            for _ in kept..4 {
                text.push('=');
            }
        }
    }
    text
}

/// `bytes` as one name or value of `application/x-www-form-urlencoded`: letters, digits and
/// `*-._` stay, a space is `+`, every other byte is `%` and two uppercase digits.
pub(super) fn form_component(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len());
    for byte in bytes {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => {
                text.push(char::from(*byte));
            }
            b' ' => text.push('+'),
            _ => {
                text.push('%');
                text.push(char::from(UPPER_DIGITS[usize::from(byte >> 4)]));
                text.push(char::from(UPPER_DIGITS[usize::from(byte & 0x0f)]));
            }
        }
    }
    text
}

/// The pairs `pairs`, in their order, as `application/x-www-form-urlencoded`.
pub(super) fn form(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .map(|(name, value)| {
            format!(
                "{}={}",
                form_component(name.as_bytes()),
                form_component(value.as_bytes())
            )
        })
        .collect::<Vec<_>>()
        .join("&")
}

/// The lowercase hexadecimal digits of `bytes`.
pub(super) fn hexadecimal(bytes: &[u8]) -> String {
    bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0x0f])
        .map(|digit| char::from(LOWER_DIGITS[usize::from(digit)]))
        .collect()
}
