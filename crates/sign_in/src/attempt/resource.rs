//! The resource indicator of the authorization request (SGN-5.1, RFC 8707): the name of
//! Accipiter, when it is an absolute URI without a fragment.

/// The characters a URI has beside letters, digits, `%` and the brackets of an address of version
/// 6 (RFC 3986 section 2), without `#`, which starts a fragment.
const MARKS: &[u8] = b"-._~:/?@!$&'()*+,;=";

/// An absolute URI without a fragment, as RFC 8707 section 2 asks of `resource`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceIndicator(String);

impl ResourceIndicator {
    /// `text` as a resource indicator, or `None` when it is not an absolute URI without a
    /// fragment: Accipiter's name is then not sent (SGN-5.1).
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let (scheme, rest) = text.split_once(':')?;
        let (authority, after) = rest.strip_prefix("//").map_or(("", rest), |rest| {
            rest.split_at(rest.find(['/', '?']).unwrap_or(rest.len()))
        });
        let is_uri = is_scheme(scheme)
            && are_uri_characters(authority, b"[]")
            && are_uri_characters(after, b"");
        is_uri.then(|| Self(text.to_owned()))
    }

    /// The text of the URI, as it was configured.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Whether `text` is a scheme: a letter, then letters, digits, `+`, `-` and `.` (RFC 3986 section
/// 3.1).
fn is_scheme(text: &str) -> bool {
    text.starts_with(|first: char| first.is_ascii_alphabetic())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"+-.".contains(&byte))
}

/// Whether every character of `text` is one of a URI or of `more`, and each `%` starts an octet of
/// two hexadecimal digits (RFC 3986 section 2.1).
fn are_uri_characters(text: &str, more: &[u8]) -> bool {
    let bytes = text.as_bytes();
    bytes.iter().enumerate().all(|(index, byte)| match byte {
        b'%' => bytes
            .get(index + 1..index + 3)
            .is_some_and(|octet| octet.iter().all(u8::is_ascii_hexdigit)),
        _ => byte.is_ascii_alphanumeric() || MARKS.contains(byte) || more.contains(byte),
    })
}
