//! Dates (8.5, number 6): the door of calendar arithmetic and time zones.
//!
//! The planner resolves relative dates through [`Calendar`] against the reference time of the
//! session (PRI-12): nothing here reads a clock. [`GregorianCalendar`] answers it from the time zones
//! built into the program, the same on every platform (ENG-4.1).

mod calendar;
mod gregorian;
mod period;
mod refusal;

pub use calendar::Calendar;
pub use gregorian::GregorianCalendar;
pub use period::{CalendarUnit, DayRange, PeriodShift, TimeZoneName};
pub use refusal::DatesRefusal;

#[cfg(test)]
mod tests;
