//! The algorithm of the client key (CFG-3.25, SGN-2.12): its PEM text read to the PKCS #8
//! document that Crypto opens. The text and the document are never printed (ENG-3.10).

use ceyx_crypto::ClientKey;

/// The line that opens the block of a PKCS #8 private key (RFC 7468 section 10).
const BEGIN: &[u8] = b"-----BEGIN PRIVATE KEY-----";

/// The line that closes it.
const END: &[u8] = b"-----END PRIVATE KEY-----";

/// The name of the algorithm the client key `pem` signs with (`RS256`, `ES256` or `EdDSA`),
/// or `None` when `pem` holds no block of a key Crypto accepts.
pub(super) fn client_key_algorithm(pem: &[u8]) -> Option<&'static str> {
    let document = private_key_document(pem)?;
    ClientKey::from_pkcs8(&document)
        .ok()
        .map(|key| key.algorithm().name())
}

/// The bytes the base64 of the first block `PRIVATE KEY` of `pem` writes; `None` when there is
/// no such block or its base64 is not valid.
fn private_key_document(pem: &[u8]) -> Option<Vec<u8>> {
    let mut lines = pem.split(|byte| *byte == b'\n').map(<[u8]>::trim_ascii);
    lines.by_ref().find(|line| *line == BEGIN)?;
    let mut text = Vec::new();
    for line in lines {
        if line == END {
            return base64(&text);
        }
        text.extend_from_slice(line);
    }
    None
}

/// The value of the base64 digit `digit` (RFC 4648 section 4).
fn digit_value(digit: u8) -> Option<u32> {
    let value = match digit {
        b'A'..=b'Z' => digit - b'A',
        b'a'..=b'z' => digit - b'a' + 26,
        b'0'..=b'9' => digit - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => return None,
    };
    Some(u32::from(value))
}

/// The bytes the padded base64 `text` writes (RFC 4648 section 4), or `None` when it is not
/// valid.
fn base64(text: &[u8]) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    let last = text.len() / 4;
    for (index, group) in text.chunks(4).enumerate() {
        let padding = group
            .iter()
            .rev()
            .take_while(|digit| **digit == b'=')
            .count();
        if padding > 2 || (padding > 0 && index + 1 != last) {
            return None;
        }
        let mut value = 0_u32;
        for digit in &group[..4 - padding] {
            value = (value << 6) | digit_value(*digit)?;
        }
        value <<= 6 * u32::try_from(padding).ok()?;
        let written = value.to_be_bytes();
        bytes.extend_from_slice(&written[1..4 - padding]);
    }
    Some(bytes)
}
