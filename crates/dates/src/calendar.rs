//! The calendar other modules ask.

use ceyx_contracts::generated::{Date, Instant};

use crate::period::{CalendarUnit, DayRange, PeriodShift, TimeZoneName};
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

    /// The whole period of `level` that holds `day`, moved by `shift` (CHT-4.8): a day keeps its
    /// number or takes the last one of its month; a week moved by months or quarters is the one
    /// that holds its Monday moved, and one moved by years keeps its number in the year of the
    /// weeks, 52 where that year has no week 53.
    ///
    /// # Errors
    ///
    /// [`DatesRefusal::OutOfRange`] when it is out of the calendar.
    fn moved_period(
        &self,
        day: &Date,
        level: CalendarUnit,
        shift: PeriodShift,
    ) -> Result<DayRange, DatesRefusal>;

    /// How long `range` is: whole units of the largest unit it covers exactly, its number of days
    /// when it covers none (CHT-4.8).
    ///
    /// # Errors
    ///
    /// [`DatesRefusal::OutOfRange`] when a day of it is out of the calendar, or its last day is
    /// before its first.
    fn length_of(&self, range: &DayRange) -> Result<PeriodShift, DatesRefusal>;
}
