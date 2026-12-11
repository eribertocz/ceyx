//! Signature Version 4 of a request to the store (STO-4.13): a pure function of the method,
//! the address, the headers, the hash of the body, the time, the region and the keys.

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::Failure;
use ceyx_crypto::{hmac_sha256, sha256};

use super::s3_time::amz_date;
use super::signing_keys::SigningKeys;

/// The algorithm of the signature.
const ALGORITHM: &str = "AWS4-HMAC-SHA256";

/// The service the requests are signed for.
const SERVICE: &str = "s3";

/// The last part of the scope of a credential.
const TERMINATOR: &str = "aws4_request";

/// The length of the date part of an `x-amz-date`, `YYYYMMDD`.
const DATE_LENGTH: usize = 8;

/// The hexadecimal digits of a hash or a signature, in lowercase.
const LOWERCASE_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// The hexadecimal digits, in uppercase for an encoded byte.
const UPPERCASE_DIGITS: &[u8; 16] = b"0123456789ABCDEF";

/// What a request signs.
pub(super) struct SignedParts<'a> {
    /// The method: `GET`, `PUT` or `DELETE`.
    pub(super) method: &'a str,
    /// The path of the address, not encoded, starting with `/`.
    pub(super) path: &'a str,
    /// The query parameters, not encoded, in any order.
    pub(super) query: &'a [(String, String)],
    /// The signed headers, each name in lowercase, with the value it is sent with.
    pub(super) headers: &'a [(String, String)],
    /// The SHA-256 of the body, in lowercase hexadecimal.
    pub(super) body_hash: &'a str,
}

/// The value of `authorization` for `parts`, signed at `time` for `region` with `keys`.
///
/// # Errors
///
/// `CYX_INTERNAL` when `time` is outside the years 0 to 9999.
pub(super) fn authorization(
    parts: &SignedParts<'_>,
    time: WallTime,
    region: &str,
    keys: &dyn SigningKeys,
) -> Result<String, Failure> {
    let stamp = amz_date(time).ok_or_else(Failure::internal)?;
    let date = stamp.get(..DATE_LENGTH).ok_or_else(Failure::internal)?;
    let scope = format!("{date}/{region}/{SERVICE}/{TERMINATOR}");
    let (canonical, signed_names) = canonical_request(parts);
    let string_to_sign = format!(
        "{ALGORITHM}\n{stamp}\n{scope}\n{}",
        hex(&sha256(canonical.as_bytes()))
    );
    let signing_key = [region, SERVICE, TERMINATOR].iter().fold(
        hmac_sha256(
            format!("AWS4{}", keys.secret_key()).as_bytes(),
            date.as_bytes(),
        ),
        |key, part| hmac_sha256(&key, part.as_bytes()),
    );
    let signature = hex(&hmac_sha256(&signing_key, string_to_sign.as_bytes()));
    Ok(format!(
        "{ALGORITHM} Credential={}/{scope}, SignedHeaders={signed_names}, Signature={signature}",
        keys.key_identifier()
    ))
}

/// The canonical request of `parts` and the names of its signed headers, joined by `;`.
fn canonical_request(parts: &SignedParts<'_>) -> (String, String) {
    let mut headers: Vec<(String, String)> = parts
        .headers
        .iter()
        .map(|(name, value)| (name.to_ascii_lowercase(), trimmed(value)))
        .collect();
    headers.sort();
    let canonical_headers = headers
        .iter()
        .fold(String::new(), |mut lines, (name, value)| {
            lines.push_str(name);
            lines.push(':');
            lines.push_str(value);
            lines.push('\n');
            lines
        });
    let signed_names = headers
        .iter()
        .map(|(name, _)| name.as_str())
        .collect::<Vec<_>>()
        .join(";");
    let canonical = format!(
        "{}\n{}\n{}\n{canonical_headers}\n{signed_names}\n{}",
        parts.method,
        canonical_path(parts.path),
        canonical_query(parts.query),
        parts.body_hash
    );
    (canonical, signed_names)
}

/// `path` encoded segment by segment.
pub(super) fn canonical_path(path: &str) -> String {
    path.split('/').map(encoded).collect::<Vec<_>>().join("/")
}

/// The query of `parameters`: each name and value encoded, sorted, joined by `&`.
pub(super) fn canonical_query(parameters: &[(String, String)]) -> String {
    let mut encoded_pairs: Vec<(String, String)> = parameters
        .iter()
        .map(|(name, value)| (encoded(name), encoded(value)))
        .collect();
    encoded_pairs.sort();
    encoded_pairs
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join("&")
}

/// `text` with every byte outside `A`–`Z`, `a`–`z`, `0`–`9`, `-`, `_`, `.` and `~` written as
/// `%XX` in uppercase: the encoding of RFC 3986 that the signature and the body of the token
/// service use (STO-4.20).
pub(super) fn encoded(text: &str) -> String {
    let mut written = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            written.push(char::from(byte));
        } else {
            written.push('%');
            written.push(char::from(UPPERCASE_DIGITS[usize::from(byte >> 4)]));
            written.push(char::from(UPPERCASE_DIGITS[usize::from(byte & 0x0f)]));
        }
    }
    written
}

/// `value` without its leading and trailing spaces, each run of spaces inside made one.
fn trimmed(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The lowercase hexadecimal text of `bytes`.
pub(super) fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0x0f])
        .map(|digit| char::from(LOWERCASE_DIGITS[usize::from(digit)]))
        .collect()
}
