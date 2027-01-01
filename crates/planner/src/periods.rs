//! The days of a range, resolved in the session (CON-3.18, CON-9.7), and those of a comparison
//! (CHT-4.8). The planner knows no other "today" than that of the session (PRI-12).

use ceyx_contracts::document::Node;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{Date, Instant, OpeningSession};
use ceyx_dates::{
    Calendar, CalendarUnit, DatesRefusal, DayRange, GregorianCalendar, PeriodShift, TimeZoneName,
};

use crate::body::level_of;
use crate::clause::Days;
use crate::nodes::{boolean, count, text};

/// The calendar of the session: its zone and its today.
#[derive(Clone, Debug)]
pub(crate) struct Today<'a> {
    /// The calendar.
    pub(crate) calendar: &'a GregorianCalendar,
    /// The time zone of the session.
    pub(crate) zone: TimeZoneName,
    /// The day of its reference time.
    pub(crate) day: Date,
}

/// The failure of a range out of the calendar.
fn out_of_range(_: DatesRefusal) -> Failure {
    Failure::new(ErrorCode::CON_VALUE_INVALID)
}

impl<'a> Today<'a> {
    /// The calendar of `session`; `None` when its zone is not known.
    pub(crate) fn new(calendar: &'a GregorianCalendar, session: &OpeningSession) -> Option<Self> {
        let zone = TimeZoneName::new(&session.time_zone)?;
        let day = calendar.day_at(&session.reference_time, &zone).ok()?;
        Some(Self {
            calendar,
            zone,
            day,
        })
    }

    /// The days of the range `node`: from a day to another, or a relative one (CON-3.18).
    pub(crate) fn range(&self, node: &Node) -> Result<Days, Failure> {
        let day = |name| text(node, name).and_then(Date::parse);
        match crate::nodes::member(node, "relative") {
            Some(relative) => self.relative(relative),
            None => Ok(Days {
                from: day("from"),
                to: day("to"),
                length: None,
            }),
        }
    }

    /// The days of the relative range `node`: `count` whole units, the last of them the one that
    /// holds today or the one before it.
    pub(crate) fn relative(&self, node: &Node) -> Result<Days, Failure> {
        let invalid = || Failure::new(ErrorCode::CON_VALUE_INVALID);
        let unit = text(node, "unit").and_then(level_of).ok_or_else(invalid)?;
        let count = count(node, "count").and_then(|count| i32::try_from(count).ok());
        let count = count.filter(|count| *count > 0).ok_or_else(invalid)?;
        let before = i32::from(boolean(node, "include_current") == Some(false));
        let found = self.units(&self.day, unit, before + count - 1, before);
        let DayRange { first, last } = found.map_err(out_of_range)?;
        Ok(Days {
            from: Some(first),
            to: Some(last),
            length: Some(PeriodShift { count, unit }),
        })
    }

    /// The whole units from the one `from` units before that of `day` to the one `to` units before.
    fn units(
        &self,
        day: &Date,
        unit: CalendarUnit,
        from: i32,
        to: i32,
    ) -> Result<DayRange, DatesRefusal> {
        let whole = |before: i32| {
            let shift = PeriodShift {
                count: -before,
                unit,
            };
            self.calendar.moved_period(day, unit, shift)
        };
        Ok(DayRange {
            first: whole(from)?.first,
            last: whole(to)?.last,
        })
    }

    /// The `count` periods of `level` that end with the one that holds `day` (KPI-1.20).
    pub(crate) fn last_periods(
        &self,
        day: &Date,
        level: CalendarUnit,
        count: usize,
    ) -> Result<DayRange, Failure> {
        let before = i32::try_from(count).unwrap_or(i32::MAX).saturating_sub(1);
        self.units(day, level, before, 0).map_err(out_of_range)
    }

    /// Whether `days` have at most `most` periods of `level`; not when an end is open.
    pub(crate) fn has_at_most(&self, days: &Days, level: CalendarUnit, most: usize) -> bool {
        let (Some(from), Some(to)) = (&days.from, &days.to) else {
            return false;
        };
        let after = PeriodShift {
            count: i32::try_from(most).unwrap_or(i32::MAX),
            unit: level,
        };
        let next = self.calendar.moved_period(from, level, after);
        next.is_ok_and(|next| next.first.as_str() > to.as_str())
    }

    /// How a range is compared with another period, and the days of that one, moved by the rule of
    /// CHT-4.8. `level` is that of the axis; without one, the periods are the largest the range
    /// covers exactly, so that a whole month is compared with a whole month.
    ///
    /// `None` when the range is open or the other period is out of the calendar.
    pub(crate) fn compared(
        &self,
        days: &Days,
        kind: ComparedPeriod,
        level: Option<CalendarUnit>,
    ) -> Option<Compared> {
        let range = DayRange {
            first: days.from.clone()?,
            last: days.to.clone()?,
        };
        let covered = self.calendar.length_of(&range).ok()?;
        let length = days.length.unwrap_or(covered);
        let shift = match kind {
            ComparedPeriod::SameOfLastYear => PeriodShift {
                count: -1,
                unit: CalendarUnit::Year,
            },
            ComparedPeriod::Previous => PeriodShift {
                count: -length.count,
                ..length
            },
        };
        let level = level.unwrap_or(length.unit);
        let moved = |day: &Date| self.calendar.moved_period(day, level, shift).ok();
        Some(Compared {
            days: Days {
                from: Some(moved(&range.first)?.first),
                to: Some(moved(&range.last)?.last),
                length: None,
            },
            level,
            shift,
        })
    }

    /// The unit `days` is exactly one of.
    pub(crate) fn single_unit(&self, days: &Days) -> Option<CalendarUnit> {
        let range = DayRange {
            first: days.from.clone()?,
            last: days.to.clone()?,
        };
        let length = self.calendar.length_of(&range).ok()?;
        (length.count == 1).then_some(length.unit)
    }

    /// The instant the last of `days` ends at (CHT-4.4).
    pub(crate) fn end_of(&self, days: &Days) -> Option<Instant> {
        let next = self.calendar.moved(days.to.as_ref()?, 1, CalendarUnit::Day);
        self.calendar.start_of(&next.ok()?, &self.zone).ok()
    }
}

/// The period a range is compared with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ComparedPeriod {
    /// `previous_period`.
    Previous,
    /// `same_period_last_year`.
    SameOfLastYear,
}

/// The other period of a comparison.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Compared {
    /// Its days.
    pub(crate) days: Days,
    /// The level of the periods moved.
    pub(crate) level: CalendarUnit,
    /// How far they were moved.
    pub(crate) shift: PeriodShift,
}
