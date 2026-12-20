//! The client key of `identity.client_key` (CFG-3.25, SGN-2.12): its PEM text read to the
//! PKCS #8 document that Crypto opens. The text and the document are never printed or logged
//! (ENG-3.10).

use ceyx_contracts::error::Failure;
use ceyx_crypto::ClientKey;

/// The line that opens the block of a PKCS #8 private key (RFC 7468 section 10).
const BEGIN: &[u8] = b"-----BEGIN PRIVATE KEY-----";

/// The line that closes it.
const END: &[u8] = b"-----END PRIVATE KEY-----";

/// The bits of one base64 digit.
const DIGIT_BITS: u32 = 6;

/// The client key of the PEM text `pem`.
///
/// # Errors
///
/// `CYX_INTERNAL` when `pem` holds no block of a key Crypto accepts: the step `secrets`
/// refuses such a key before a server starts (CFG-3.25).
pub(crate) fn client_key(pem: &[u8]) -> Result<ClientKey, Failure> {
    let document = private_key_document(pem).ok_or_else(Failure::internal)?;
    ClientKey::from_pkcs8(&document).map_err(|_| Failure::internal())
}

/// The bytes the base64 of the first block `PRIVATE KEY` of `pem` writes; `None` when there is
/// no such block or its base64 is not valid.
pub(crate) fn private_key_document(pem: &[u8]) -> Option<Vec<u8>> {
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
    let groups = text.len() / 4;
    let mut bytes = Vec::with_capacity(groups * 3);
    for (index, group) in text.chunks(4).enumerate() {
        let padding = group
            .iter()
            .rev()
            .take_while(|digit| **digit == b'=')
            .count();
        if padding > 2 || (padding > 0 && index + 1 != groups) {
            return None;
        }
        let mut value = 0_u32;
        for digit in group.get(..4 - padding)? {
            value = (value << DIGIT_BITS) | digit_value(*digit)?;
        }
        value <<= DIGIT_BITS * u32::try_from(padding).ok()?;
        let [_, first, second, third] = value.to_be_bytes();
        bytes.extend_from_slice([first, second, third].get(..3 - padding)?);
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::{base64, client_key};

    /// An invented Ed25519 key in PKCS #8, as PEM.
    const ED25519_KEY: &str = "-----BEGIN PRIVATE KEY-----\n\
                               MC4CAQAwBQYDK2VwBCIEIAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8g\n\
                               -----END PRIVATE KEY-----\n";

    #[test]
    fn sgn_2_12_the_client_key_of_its_pem_text_signs_eddsa() {
        let key = client_key(ED25519_KEY.as_bytes()).unwrap();
        assert_eq!(key.algorithm().name(), "EdDSA");
    }

    #[test]
    fn sgn_2_12_a_text_without_a_key_block_is_internal() {
        assert!(client_key(b"no key").is_err());
        assert!(client_key(b"-----BEGIN PRIVATE KEY-----\nAAAA\n").is_err());
    }

    #[test]
    fn sgn_2_12_base64_reads_padding_only_at_its_end() {
        assert_eq!(base64(b"TWE="), Some(b"Ma".to_vec()));
        assert_eq!(base64(b"TQ=="), Some(b"M".to_vec()));
        assert_eq!(base64(b"TQ==TWFu"), None);
        assert_eq!(base64(b"TWF"), None);
        assert_eq!(base64(b"T==="), None);
        assert_eq!(base64(b"TW!u"), None);
    }
}
