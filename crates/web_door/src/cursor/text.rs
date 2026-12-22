//! The text of a cursor: writing it and reading it back (CON-31.1, CON-31.2).

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::{ErrorCode, Failure};

use super::keys::CursorKeys;

/// The most characters of a cursor (CON-31.1): the longest name, of 200 characters of 4 bytes,
/// fits.
const MOST_CURSOR_CHARACTERS: usize = 2_048;

/// The bytes of a check value.
const CHECK_BYTES: usize = 32;

/// How long a cursor is accepted after it was made: 24 hours, in milliseconds (CON-31.2).
const CURSOR_LIFE_MILLISECONDS: i128 = 24 * 60 * 60 * 1_000;

/// The nanoseconds of a millisecond.
const NANOSECONDS_PER_MILLISECOND: i128 = 1_000_000;

/// The byte that separates the fields of a cursor, and the parts its check value covers: never in an order key or an `id`.
const SEPARATOR: u8 = b'\n';

/// Where the next page of a list starts: the order key and the `id` of the last item delivered
/// (CON-31.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CursorPlace {
    /// The order key of the last item delivered.
    pub order_key: String,
    /// The `id` of the last item delivered.
    pub id: String,
}

/// The list a cursor is made for, and serves alone (CON-31.2): a route, the person it answers and
/// the parameters they asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CursorList<'a> {
    /// The route: its method and its pattern.
    pub route: &'a str,
    /// The issuer of the person.
    pub issuer: &'a str,
    /// The `sub` of the person.
    pub subject: &'a str,
    /// Every parameter of the list but `after`, in one fixed form.
    pub parameters: &'a [u8],
}

/// The cursor of `place`, made at `now` for `list`, under the first of `keys` (CON-31.2).
///
/// # Errors
///
/// [`Failure::internal`] when `place` holds the separator or the cursor would be longer than
/// 2 048 characters: the order keys and identifiers of Ceyx are shorter.
pub fn write_cursor(
    keys: &CursorKeys,
    place: &CursorPlace,
    list: &CursorList<'_>,
    now: WallTime,
) -> Result<String, Failure> {
    let fields = [place.order_key.as_bytes(), place.id.as_bytes()];
    if fields.iter().any(|field| field.contains(&SEPARATOR)) {
        return Err(Failure::internal());
    }
    let made = now
        .unix_nanoseconds()
        .div_euclid(NANOSECONDS_PER_MILLISECOND);
    let mut content = made.to_string().into_bytes();
    for field in fields {
        content.push(SEPARATOR);
        content.extend_from_slice(field);
    }
    let check = keys
        .check_value(&checked_message(&content, list))
        .ok_or_else(Failure::internal)?;
    content.extend_from_slice(&check);
    let text = hexadecimal(&content);
    if text.len() > MOST_CURSOR_CHARACTERS {
        return Err(Failure::internal());
    }
    Ok(text)
}

/// The place `text` holds, when it is a cursor that one of `keys` checks for `list`, made at most 24 hours before `now` (CON-31.1, CON-31.2).
///
/// # Errors
///
/// `CYX_HTTP_CURSOR_INVALID` for any other text.
pub fn read_cursor(
    keys: &CursorKeys,
    text: &str,
    list: &CursorList<'_>,
    now: WallTime,
) -> Result<CursorPlace, Failure> {
    let invalid = || Failure::new(ErrorCode::HTTP_CURSOR_INVALID);
    if text.is_empty() || text.len() > MOST_CURSOR_CHARACTERS {
        return Err(invalid());
    }
    let bytes = from_hexadecimal(text).ok_or_else(invalid)?;
    let split = bytes.len().checked_sub(CHECK_BYTES).ok_or_else(invalid)?;
    let (content, check) = bytes.split_at(split);
    if !keys.checks(&checked_message(content, list), check) {
        return Err(invalid());
    }
    let mut fields = content.split(|byte| *byte == SEPARATOR);
    let (Some(made), Some(order_key), Some(id), None) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return Err(invalid());
    };
    let made: i128 = std::str::from_utf8(made)
        .ok()
        .and_then(|made| made.parse().ok())
        .ok_or_else(invalid)?;
    let age = now
        .unix_nanoseconds()
        .div_euclid(NANOSECONDS_PER_MILLISECOND)
        - made;
    if age > CURSOR_LIFE_MILLISECONDS {
        return Err(invalid());
    }
    let text_of = |field: &[u8]| String::from_utf8(field.to_vec()).map_err(|_| invalid());
    Ok(CursorPlace {
        order_key: text_of(order_key)?,
        id: text_of(id)?,
    })
}

/// What the check value of a cursor covers: its `content`, then the route, the person and the
/// parameters of `list`, each after its length, so that no two lists give the same bytes.
fn checked_message(content: &[u8], list: &CursorList<'_>) -> Vec<u8> {
    let mut message = content.to_vec();
    for part in [
        list.route.as_bytes(),
        list.issuer.as_bytes(),
        list.subject.as_bytes(),
        list.parameters,
    ] {
        message.push(SEPARATOR);
        message.extend_from_slice(part.len().to_string().as_bytes());
        message.push(SEPARATOR);
        message.extend_from_slice(part);
    }
    message
}

/// The lowercase hexadecimal text of `bytes`.
fn hexadecimal(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0x0f])
        .filter_map(|digit| DIGITS.get(usize::from(digit)))
        .map(|digit| char::from(*digit))
        .collect()
}

/// The bytes the lowercase hexadecimal text `text` writes, or `None`.
fn from_hexadecimal(text: &str) -> Option<Vec<u8>> {
    let digits = text.as_bytes();
    if !digits.len().is_multiple_of(2) {
        return None;
    }
    digits
        .chunks_exact(2)
        .map(|pair| Some(digit(*pair.first()?)? * 16 + digit(*pair.get(1)?)?))
        .collect()
}

/// The value of the lowercase hexadecimal digit `digit`.
pub(super) const fn digit(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}
