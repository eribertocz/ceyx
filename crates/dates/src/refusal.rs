//! Why a date cannot be worked out.

/// The calendar has no answer. It is not a code: the module that asks turns it into its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatesRefusal {
    /// No time zone has the name.
    UnknownTimeZone,
    /// The day is outside the years 0000 to 9999 that a date is written in (CON-1.12).
    OutOfRange,
}
