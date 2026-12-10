//! A duration of the file (CFG-1.3).

use std::cmp::Ordering;
use std::hash::{Hash, Hasher};

use crate::amount::parse_amount;

/// The units of a duration and their milliseconds.
const UNITS: [(&str, u64); 5] = [
    ("ms", 1),
    ("s", 1_000),
    ("m", 60_000),
    ("h", 3_600_000),
    ("d", 86_400_000),
];

/// A duration written `<integer><unit>`, the unit one of `ms`, `s`, `m`, `h`, `d` (CFG-1.3).
/// It keeps its text as written; equality and order use its milliseconds (`60s` equals `1m`).
#[derive(Clone, Debug)]
pub struct Duration {
    /// The whole milliseconds.
    milliseconds: u64,
    /// The text as written.
    text: String,
}

impl Duration {
    /// The duration written `text`, or `None` when it is not in the form or does not fit.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let milliseconds = parse_amount(text, &UNITS)?;
        Some(Self {
            milliseconds,
            text: text.to_owned(),
        })
    }

    /// The whole milliseconds.
    #[must_use]
    pub const fn as_milliseconds(&self) -> u64 {
        self.milliseconds
    }

    /// The text as written.
    #[must_use]
    pub fn as_text(&self) -> &str {
        &self.text
    }
}

impl PartialEq for Duration {
    fn eq(&self, other: &Self) -> bool {
        self.milliseconds == other.milliseconds
    }
}

impl Eq for Duration {}

impl PartialOrd for Duration {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Duration {
    fn cmp(&self, other: &Self) -> Ordering {
        self.milliseconds.cmp(&other.milliseconds)
    }
}

impl Hash for Duration {
    fn hash<State: Hasher>(&self, state: &mut State) {
        self.milliseconds.hash(state);
    }
}
