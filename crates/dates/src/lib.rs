//! Dates (8.5, number 6): the door of calendar arithmetic and time zones.
//!
//! The planner resolves relative dates through [`Calendar`] against the reference time of the
//! session (PRI-12): nothing here reads a clock.

mod calendar;
mod period;
mod refusal;

pub use calendar::Calendar;
pub use period::{CalendarUnit, DayRange, TimeZoneName};
pub use refusal::DatesRefusal;

#[cfg(test)]
mod tests;
