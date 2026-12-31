//! What the calendar is asked with, and what it answers.

use ceyx_contracts::generated::Date;

/// The longest name of a time zone, in characters (CON-9.12).
const LONGEST_NAME: usize = 64;

/// The IANA name of the time zone of a session, as Accipiter gives it (CON-9.12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeZoneName(String);

impl TimeZoneName {
    /// The name `name`, or `None` when it does not have 1 to 64 characters. Whether a zone has
    /// that name is known by the [`Calendar`](crate::Calendar).
    #[must_use]
    pub fn new(name: &str) -> Option<Self> {
        (1..=LONGEST_NAME)
            .contains(&name.chars().count())
            .then(|| Self(name.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A unit of the calendar (CON-3.16).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarUnit {
    /// A day.
    Day,
    /// A week of ISO 8601, which starts on Monday.
    Week,
    /// A month.
    Month,
    /// A quarter.
    Quarter,
    /// A calendar year.
    Year,
}

/// Whole days, both ends included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayRange {
    /// The first day.
    pub first: Date,
    /// The last day, never before the first.
    pub last: Date,
}

/// How far a period is moved: `count` times `unit`, earlier when negative.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeriodShift {
    /// How many.
    pub count: i32,
    /// Of what.
    pub unit: CalendarUnit,
}
