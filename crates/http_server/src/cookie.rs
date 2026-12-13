//! The cookies Ceyx sets, and no other (ADM-8.5): the session cookie (8.2, SGN-4.1) and the
//! cookie of a sign-in attempt (SGN-3.2). The password cookie of a public link (CON-18.9)
//! comes with 0.15.0. Each holds 256 random bits and nothing else.

use std::fmt;

use ceyx_clock_and_randomness::{Randomness, random_bytes};
use ceyx_contracts::error::Failure;

use crate::request::RequestHead;

/// The bytes of the random bits of a cookie: 256 bits (SGN-3.2, SGN-4.1).
const COOKIE_BYTES: usize = 32;

/// The life of the cookie of a sign-in attempt, in seconds: 10 minutes (SGN-3.2).
const SIGN_IN_LIFE_SECONDS: u32 = 600;

/// The header of the cookies a request sends.
const COOKIE_HEADER: &str = "Cookie";

/// The digits of the text of a cookie value.
const DIGITS: &[u8; 16] = b"0123456789abcdef";

/// A cookie Ceyx sets (ADM-8.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CookieName {
    /// `__Host-Http-ceyx-session`: the session (8.2, SGN-4.1).
    Session,
    /// `__Host-ceyx-signin`: a sign-in attempt (SGN-3.2).
    SignInAttempt,
}

impl CookieName {
    /// The name of the cookie.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Session => "__Host-Http-ceyx-session",
            Self::SignInAttempt => "__Host-ceyx-signin",
        }
    }

    /// The attributes of the cookie after its value: `Path=/`, `Secure`, `HttpOnly`, its
    /// `SameSite`, and never `Domain`.
    const fn attributes(self) -> &'static str {
        match self {
            Self::Session => "Path=/; Secure; HttpOnly; SameSite=Strict",
            Self::SignInAttempt => "Path=/; Secure; HttpOnly; SameSite=Lax",
        }
    }

    /// The life of the cookie in seconds, when it has one; the session cookie lives as long
    /// as the browser keeps it.
    const fn life_seconds(self) -> Option<u32> {
        match self {
            Self::Session => None,
            Self::SignInAttempt => Some(SIGN_IN_LIFE_SECONDS),
        }
    }
}

/// The value of a cookie: 256 random bits, written as 64 lowercase hexadecimal digits. It is
/// never printed: its `Debug` writes `CookieValue(..)` (ENG-3.10).
#[derive(Clone, PartialEq, Eq)]
pub struct CookieValue([u8; COOKIE_BYTES]);

impl CookieValue {
    /// A new value of random bits from `randomness`, the port of Clock and randomness.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when `randomness` gives no bytes.
    pub fn new(randomness: &dyn Randomness) -> Result<Self, Failure> {
        random_bytes(randomness).map(Self)
    }

    /// The random bits of the value, for the digest the server keeps (SGN-3.2).
    #[must_use]
    pub const fn bits(&self) -> &[u8; COOKIE_BYTES] {
        &self.0
    }

    /// The text of the value.
    fn text(&self) -> String {
        self.0
            .iter()
            .flat_map(|byte| [byte >> 4, byte & 0x0f])
            .map(|digit| char::from(DIGITS[usize::from(digit)]))
            .collect()
    }

    /// The value whose text is `text`, or `None` when it is not 64 lowercase hexadecimal
    /// digits.
    fn parse(text: &[u8]) -> Option<Self> {
        let digit = |character: u8| DIGITS.iter().position(|known| *known == character);
        if text.len() != COOKIE_BYTES * 2 {
            return None;
        }
        let mut bits = [0; COOKIE_BYTES];
        for (byte, pair) in bits.iter_mut().zip(text.chunks_exact(2)) {
            let high = u8::try_from(digit(pair[0])?).ok()?;
            let low = u8::try_from(digit(pair[1])?).ok()?;
            *byte = (high << 4) | low;
        }
        Some(Self(bits))
    }
}

impl fmt::Debug for CookieValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("CookieValue(..)")
    }
}

/// A `Set-Cookie` of an answer: a cookie set to a value, or cleared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetCookie {
    /// The cookie set to the value.
    Set(CookieName, CookieValue),
    /// The cookie cleared: empty, with a life of 0.
    Clear(CookieName),
}

impl SetCookie {
    /// The value of the `Set-Cookie` header line.
    pub(crate) fn header_value(&self) -> String {
        match self {
            Self::Set(name, value) => {
                let life = name
                    .life_seconds()
                    .map(|seconds| format!("; Max-Age={seconds}"))
                    .unwrap_or_default();
                format!(
                    "{}={}; {}{life}",
                    name.as_str(),
                    value.text(),
                    name.attributes()
                )
            }
            Self::Clear(name) => format!("{}=; {}; Max-Age=0", name.as_str(), name.attributes()),
        }
    }
}

/// The value of the cookie `name` that `head` sends: `None` when it sends none, sends it more
/// than once, or sends a value that is not one Ceyx could have set.
#[must_use]
pub fn request_cookie(head: &RequestHead, name: CookieName) -> Option<CookieValue> {
    let mut found = head
        .values(COOKIE_HEADER)
        .flat_map(|line| line.split(|byte| *byte == b';'))
        .map(<[u8]>::trim_ascii)
        .filter_map(|pair| {
            let separator = pair.iter().position(|byte| *byte == b'=')?;
            let (pair_name, value) = pair.split_at(separator);
            (pair_name == name.as_str().as_bytes()).then(|| &value[1..])
        });
    let value = found.next()?;
    if found.next().is_some() {
        return None;
    }
    CookieValue::parse(value)
}
