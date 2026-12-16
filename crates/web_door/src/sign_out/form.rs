//! The body of `POST /backchannel-logout`: one form parameter, `logout_token` (CON-45.7).

use ceyx_http_server::{BodyLimit, RequestBody, RequestHead};
use ceyx_sign_in::attempt::SecretText;
use ceyx_sign_in::id_token::MOST_TOKEN_BYTES;

/// The header of the media type of the body.
const CONTENT_TYPE_HEADER: &str = "Content-Type";

/// The media type of the body (CON-45.7).
const FORM_MEDIA_TYPE: &[u8] = b"application/x-www-form-urlencoded";

/// The name of the parameter, followed by `=`.
const PARAMETER: &[u8] = b"logout_token=";

/// The token of the body `body` of the request `head`, or `None` when the body is not read as
/// an `application/x-www-form-urlencoded` form of at most 16 KiB with the name of its parameter
/// (SGN-3.9) holding exactly one `logout_token`, in UTF-8 once decoded. Other parameters are
/// not read.
pub(super) async fn logout_token_of(head: &RequestHead, body: RequestBody) -> Option<SecretText> {
    if !is_form(head) {
        return None;
    }
    let largest = u64::try_from(MOST_TOKEN_BYTES + PARAMETER.len()).ok()?;
    let bytes = body.read(BodyLimit::new(largest)?).await.ok()?;
    let mut tokens = bytes
        .split(|byte| *byte == b'&')
        .filter_map(|pair| pair.strip_prefix(PARAMETER));
    let token = tokens.next()?;
    if tokens.next().is_some() {
        return None;
    }
    String::from_utf8(decoded(token)?).ok().map(SecretText::new)
}

/// Whether `head` has one `Content-Type`, the form media type, with any parameter.
fn is_form(head: &RequestHead) -> bool {
    let mut values = head
        .headers
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case(CONTENT_TYPE_HEADER))
        .map(|(_, value)| value);
    let (Some(value), None) = (values.next(), values.next()) else {
        return false;
    };
    value
        .split(|byte| *byte == b';')
        .next()
        .is_some_and(|media_type| {
            media_type
                .trim_ascii()
                .eq_ignore_ascii_case(FORM_MEDIA_TYPE)
        })
}

/// The bytes of the form value `value`: `+` is a space and `%` with two hexadecimal digits is
/// their byte; `None` for a `%` without them.
fn decoded(value: &[u8]) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(value.len());
    let mut rest = value.iter();
    while let Some(byte) = rest.next() {
        bytes.push(match byte {
            b'+' => b' ',
            b'%' => {
                let high = char::from(*rest.next()?).to_digit(16)?;
                let low = char::from(*rest.next()?).to_digit(16)?;
                u8::try_from(high * 16 + low).ok()?
            }
            other => *other,
        });
    }
    Some(bytes)
}
