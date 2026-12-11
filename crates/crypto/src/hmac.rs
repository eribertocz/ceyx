//! Message authentication codes (ENG-7.2): the HMAC-SHA256 of the signature of storage
//! requests (STO-4.13).

use aws_lc_rs::digest::SHA256_OUTPUT_LEN;
use aws_lc_rs::hmac::{HMAC_SHA256, Key, sign};

/// The HMAC-SHA256 of `message` under `key`.
#[must_use]
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; SHA256_OUTPUT_LEN] {
    let mut code = [0; SHA256_OUTPUT_LEN];
    code.copy_from_slice(sign(&Key::new(HMAC_SHA256, key), message).as_ref());
    code
}

#[cfg(test)]
mod tests {
    use super::hmac_sha256;

    /// The lowercase hexadecimal text of `bytes`.
    fn hex(bytes: &[u8]) -> String {
        const DIGITS: &[u8; 16] = b"0123456789abcdef";
        bytes
            .iter()
            .flat_map(|byte| [byte >> 4, byte & 0x0f])
            .map(|digit| char::from(DIGITS[usize::from(digit)]))
            .collect()
    }

    #[test]
    fn sto_4_13_hmac_of_rfc_4231_test_case_2() {
        assert_eq!(
            hex(&hmac_sha256(b"Jefe", b"what do ya want for nothing?")),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }
}
