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

/// A unit of a duration, for the constants of a registry.
#[derive(Clone, Copy, Debug)]
pub(crate) enum DurationUnit {
    /// `ms`.
    Milliseconds,
    /// `s`.
    Seconds,
    /// `m`.
    Minutes,
    /// `h`.
    Hours,
    /// `d`.
    Days,
}

impl Duration {
    /// The duration of `amount` units `unit`, written `<amount><unit>`: a constant of a
    /// registry. It cannot overflow: `u32::MAX` days fit in a `u64` of milliseconds.
    pub(crate) fn whole(amount: u32, unit: DurationUnit) -> Self {
        let (unit_text, factor) = match unit {
            DurationUnit::Milliseconds => UNITS[0],
            DurationUnit::Seconds => UNITS[1],
            DurationUnit::Minutes => UNITS[2],
            DurationUnit::Hours => UNITS[3],
            DurationUnit::Days => UNITS[4],
        };
        Self {
            milliseconds: u64::from(amount) * factor,
            text: format!("{amount}{unit_text}"),
        }
    }

    /// The duration written `text`, or `None` when it is not in the form or does not fit.
    ///
    /// ```
    /// use ceyx_configuration::Duration;
    ///
    /// assert_eq!(Duration::parse("60s"), Duration::parse("1m"));
    /// assert_eq!(Duration::parse("1 minute"), None);
    /// ```
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let milliseconds = parse_amount(text, &UNITS)?;
        Some(Self {
            milliseconds,
            text: text.to_owned(),
        })
    }

    /// The whole milliseconds.
    ///
    /// ```
    /// use ceyx_configuration::Duration;
    ///
    /// assert_eq!(Duration::parse("2h").unwrap().as_milliseconds(), 7_200_000);
    /// ```
    #[must_use]
    pub const fn as_milliseconds(&self) -> u64 {
        self.milliseconds
    }

    /// The text as written.
    ///
    /// ```
    /// use ceyx_configuration::Duration;
    ///
    /// assert_eq!(Duration::parse("60s").unwrap().as_text(), "60s");
    /// ```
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
