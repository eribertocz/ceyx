//! Cursors and pages of the lists the routes answer (CON-31).
//!
//! A cursor is an opaque text of at most 2 048 characters (CON-31.1): the lowercase
//! hexadecimal of the instant it was made, the order key and the `id` of the last item delivered,
//! followed by its check value. The check value is the HMAC-SHA-256 of those fields and of the
//! route, the person and the other parameters of the list ([`CursorList`]), under the key made from the first key of `keys.sessions`
//! ([`CursorKeys`], CON-31.2); any key of the list checks it, so any server reads a cursor any
//! server wrote. None of these is in the text: a cursor used in another list or by another
//! person, one altered, and one older than 24 hours are `CYX_HTTP_CURSOR_INVALID`. A cursor holds no value
//! of the business and nothing of another person.

mod keys;
mod text;

pub use keys::CursorKeys;
pub use text::{CursorList, CursorPlace, read_cursor, write_cursor};

#[cfg(test)]
mod tests;
