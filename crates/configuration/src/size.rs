//! A size of the file (CFG-1.3).

use std::cmp::Ordering;
use std::hash::{Hash, Hasher};

use crate::amount::parse_amount;

/// The units of a size and their bytes: powers of 1024.
const UNITS: [(&str, u64); 3] = [("KiB", 1 << 10), ("MiB", 1 << 20), ("GiB", 1 << 30)];

/// A size written `<integer><unit>`, the unit one of `KiB`, `MiB`, `GiB`, case exact
/// (CFG-1.3). It keeps its text as written; equality and order use its bytes (`1024KiB`
/// equals `1MiB`).
#[derive(Clone, Debug)]
pub struct Size {
    /// The bytes.
    bytes: u64,
    /// The text as written.
    text: String,
}

impl Size {
    /// The size written `text`, or `None` when it is not in the form or does not fit.
    ///
    /// ```
    /// use ceyx_configuration::Size;
    ///
    /// assert_eq!(Size::parse("1024KiB"), Size::parse("1MiB"));
    /// assert_eq!(Size::parse("1mib"), None);
    /// ```
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = parse_amount(text, &UNITS)?;
        Some(Self {
            bytes,
            text: text.to_owned(),
        })
    }

    /// The bytes.
    ///
    /// ```
    /// use ceyx_configuration::Size;
    ///
    /// assert_eq!(Size::parse("2KiB").unwrap().as_bytes(), 2_048);
    /// ```
    #[must_use]
    pub const fn as_bytes(&self) -> u64 {
        self.bytes
    }

    /// The text as written.
    ///
    /// ```
    /// use ceyx_configuration::Size;
    ///
    /// assert_eq!(Size::parse("1024KiB").unwrap().as_text(), "1024KiB");
    /// ```
    #[must_use]
    pub fn as_text(&self) -> &str {
        &self.text
    }
}

impl PartialEq for Size {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl Eq for Size {}

impl PartialOrd for Size {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Size {
    fn cmp(&self, other: &Self) -> Ordering {
        self.bytes.cmp(&other.bytes)
    }
}

impl Hash for Size {
    fn hash<State: Hasher>(&self, state: &mut State) {
        self.bytes.hash(state);
    }
}
