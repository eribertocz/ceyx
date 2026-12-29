//! The calendar other modules ask.

use ceyx_contracts::generated::{Date, Instant};

use crate::period::{CalendarUnit, DayRange, TimeZoneName};
use crate::refusal::DatesRefusal;

/// Calendar arithmetic in a time zone, a pure function of its arguments (ENG-4.1).
pub trait Calendar: Send + Sync {
    /// The day it is at `instant` in `zone`.
    ///
    /// # Errors
    ///
    /// [`DatesRefusal`] when the zone is not known, or the day is out of the calendar.
    fn day_at(&self, instant: &Instant, zone: &TimeZoneName) -> Result<Date, DatesRefusal>;

    /// The first instant of `day` in `zone`: a day has 23 or 25 hours where the zone changes.
    ///
    /// # Errors
    ///
    /// As [`Calendar::day_at`].
    fn start_of(&self, day: &Date, zone: &TimeZoneName) -> Result<Instant, DatesRefusal>;

    /// The whole `unit` that holds `day`.
    ///
    /// # Errors
    ///
    /// [`DatesRefusal::OutOfRange`] when a day of it is out of the calendar.
    fn period_of(&self, day: &Date, unit: CalendarUnit) -> Result<DayRange, DatesRefusal>;

    /// The day `count` times `unit` after `day`, before it when negative.
    ///
    /// # Errors
    ///
    /// [`DatesRefusal::OutOfRange`] when it is out of the calendar.
    fn moved(&self, day: &Date, count: i32, unit: CalendarUnit) -> Result<Date, DatesRefusal>;
}
