//! A session of an invented person.

/// A session signed in: the value of its cookie. It is held in memory only.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Session(String);

impl Session {
    /// The session of the cookie value `value`.
    pub(crate) const fn new(value: String) -> Self {
        Self(value)
    }

    /// The value of its cookie.
    pub(crate) fn cookie(&self) -> &str {
        &self.0
    }
}
