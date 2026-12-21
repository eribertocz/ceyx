//! The query of a request to `GET /signin` or `GET /signin/return`: its parameters, each value
//! percent-decoded once (RFC 3986 section 2.1).

/// The value of the query parameter `name` of the request target `target`, percent-decoded
/// once: `None` when the parameter is absent, present more than once, or not decodable as UTF-8
/// text. A parameter written without `=` has the empty value.
pub(super) fn parameter(target: &str, name: &str) -> Option<String> {
    let query = target.split_once('?').map(|(_, query)| query)?;
    let mut values = query
        .split('&')
        .map(|pair| pair.split_once('=').unwrap_or((pair, "")))
        .filter(|(pair_name, _)| *pair_name == name)
        .map(|(_, value)| value);
    let value = values.next()?;
    if values.next().is_some() {
        return None;
    }
    percent_decoded(value)
}

/// `text` with every `%` followed by two hexadecimal digits replaced by the byte they write,
/// once; `None` when a `%` is not followed by two hexadecimal digits or the bytes are not UTF-8.
pub(crate) fn percent_decoded(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while let Some(&byte) = bytes.get(index) {
        if byte == b'%' {
            let high = hexadecimal_digit(*bytes.get(index + 1)?)?;
            let low = hexadecimal_digit(*bytes.get(index + 2)?)?;
            decoded.push((high << 4) | low);
            index += 3;
        } else {
            decoded.push(byte);
            index += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

/// The value of the hexadecimal digit `digit`, in either case.
fn hexadecimal_digit(digit: u8) -> Option<u8> {
    char::from(digit)
        .to_digit(16)
        .and_then(|value| u8::try_from(value).ok())
}
