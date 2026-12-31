//! The calendar over `jiff`.

use ceyx_contracts::generated::{Date, Instant};
use jiff::civil;
use jiff::tz::{TimeZone, TimeZoneDatabase};
use jiff::{Span, Timestamp, ToSpan};

use crate::calendar::Calendar;
use crate::period::{CalendarUnit, DayRange, PeriodShift, TimeZoneName};
use crate::refusal::DatesRefusal;

/// The months of a quarter.
const MONTHS_OF_A_QUARTER: i8 = 3;

/// The days of a week.
const DAYS_OF_A_WEEK: i32 = 7;

/// The Gregorian calendar with the weeks of ISO 8601, in the time zones built into the program: the
/// database of the machine is never read, so every platform gives the same day (ENG-4.1).
#[derive(Clone, Debug)]
pub struct GregorianCalendar {
    /// The time zones.
    zones: TimeZoneDatabase,
}

impl GregorianCalendar {
    /// The calendar.
    #[must_use]
    pub fn new() -> Self {
        Self {
            zones: TimeZoneDatabase::bundled(),
        }
    }

    /// The time zone named `zone`.
    fn zone(&self, zone: &TimeZoneName) -> Result<TimeZone, DatesRefusal> {
        self.zones
            .get(zone.as_str())
            .map_err(|_| DatesRefusal::UnknownTimeZone)
    }
}

impl Default for GregorianCalendar {
    fn default() -> Self {
        Self::new()
    }
}

impl Calendar for GregorianCalendar {
    fn day_at(&self, instant: &Instant, zone: &TimeZoneName) -> Result<Date, DatesRefusal> {
        let zone = self.zone(zone)?;
        let instant: Timestamp = parsed(instant.as_str())?;
        written(instant.to_zoned_datetime(zone).date())
    }

    fn start_of(&self, day: &Date, zone: &TimeZoneName) -> Result<Instant, DatesRefusal> {
        let zone = self.zone(zone)?;
        // Noon is in the day wherever its hours change, so the start asked is of this day.
        let noon = read(day)?.at(12, 0, 0, 0).to_zoned_datetime(zone);
        let start = in_range(noon.and_then(|noon| noon.start_of_day()))?;
        Instant::parse(&format!("{:.3}", start.timestamp())).ok_or(DatesRefusal::OutOfRange)
    }

    fn period_of(&self, day: &Date, unit: CalendarUnit) -> Result<DayRange, DatesRefusal> {
        whole(read(day)?, unit)
    }

    fn moved(&self, day: &Date, count: i32, unit: CalendarUnit) -> Result<Date, DatesRefusal> {
        written(shifted(read(day)?, PeriodShift { count, unit })?)
    }

    fn moved_period(
        &self,
        day: &Date,
        level: CalendarUnit,
        shift: PeriodShift,
    ) -> Result<DayRange, DatesRefusal> {
        let first = first_day(read(day)?, level)?;
        let first = if level == CalendarUnit::Week && shift.unit == CalendarUnit::Year {
            week_years_later(first, shift.count)?
        } else {
            shifted(first, shift)?
        };
        whole(first, level)
    }

    fn length_of(&self, range: &DayRange) -> Result<PeriodShift, DatesRefusal> {
        let (first, last) = (read(&range.first)?, read(&range.last)?);
        if last < first {
            return Err(DatesRefusal::OutOfRange);
        }
        let after = in_range(last.tomorrow())?;
        let days = in_range(first.until(after))?.get_days();
        let months = months_between(first, after);
        let whole = |unit| {
            Ok::<_, DatesRefusal>(
                first_day(first, unit)? == first && first_day(after, unit)? == after,
            )
        };
        let units = [
            (CalendarUnit::Year, months / 12),
            (
                CalendarUnit::Quarter,
                months / i32::from(MONTHS_OF_A_QUARTER),
            ),
            (CalendarUnit::Month, months),
            (CalendarUnit::Week, days / DAYS_OF_A_WEEK),
        ];
        for (unit, count) in units {
            if whole(unit)? {
                return Ok(PeriodShift { count, unit });
            }
        }
        Ok(PeriodShift {
            count: days,
            unit: CalendarUnit::Day,
        })
    }
}

/// `result`, or that it is out of the calendar.
fn in_range<T>(result: Result<T, jiff::Error>) -> Result<T, DatesRefusal> {
    result.map_err(|_| DatesRefusal::OutOfRange)
}

/// The value `text` writes.
fn parsed<T: std::str::FromStr<Err = jiff::Error>>(text: &str) -> Result<T, DatesRefusal> {
    in_range(text.parse())
}

/// The day `day` is; one that no month has is out of the calendar.
fn read(day: &Date) -> Result<civil::Date, DatesRefusal> {
    parsed(day.as_str())
}

/// The date of `day`, when it is of a year that a date is written in.
fn written(day: civil::Date) -> Result<Date, DatesRefusal> {
    Date::parse(&day.to_string()).ok_or(DatesRefusal::OutOfRange)
}

/// The day `shift` after `day`: the last one of the month where the month has no such day.
fn shifted(day: civil::Date, shift: PeriodShift) -> Result<civil::Date, DatesRefusal> {
    let count = i64::from(shift.count);
    let span = match shift.unit {
        CalendarUnit::Day => Span::new().try_days(count),
        CalendarUnit::Week => Span::new().try_weeks(count),
        CalendarUnit::Month => Span::new().try_months(count),
        CalendarUnit::Quarter => Span::new().try_months(count * i64::from(MONTHS_OF_A_QUARTER)),
        CalendarUnit::Year => Span::new().try_years(count),
    };
    in_range(day.checked_add(in_range(span)?))
}

/// The first day of the `unit` that holds `day`.
fn first_day(day: civil::Date, unit: CalendarUnit) -> Result<civil::Date, DatesRefusal> {
    let first = match unit {
        CalendarUnit::Day => Ok(day),
        CalendarUnit::Week => {
            day.checked_sub(i64::from(day.weekday().to_monday_zero_offset()).days())
        }
        CalendarUnit::Month => civil::Date::new(day.year(), day.month(), 1),
        CalendarUnit::Quarter => {
            let month = (day.month() - 1) / MONTHS_OF_A_QUARTER * MONTHS_OF_A_QUARTER + 1;
            civil::Date::new(day.year(), month, 1)
        }
        CalendarUnit::Year => civil::Date::new(day.year(), 1, 1),
    };
    in_range(first)
}

/// The whole `unit` that holds `day`.
fn whole(day: civil::Date, unit: CalendarUnit) -> Result<DayRange, DatesRefusal> {
    let first = first_day(day, unit)?;
    let next = shifted(first, PeriodShift { count: 1, unit })?;
    Ok(DayRange {
        first: written(first)?,
        last: written(in_range(next.yesterday())?)?,
    })
}

/// The Monday of the week with the number of the one of `monday`, `count` years of weeks later.
fn week_years_later(monday: civil::Date, count: i32) -> Result<civil::Date, DatesRefusal> {
    let week = monday.iso_week_date();
    let year = i32::from(week.year())
        .checked_add(count)
        .and_then(|year| i16::try_from(year).ok())
        .ok_or(DatesRefusal::OutOfRange)?;
    let in_year = |number| civil::ISOWeekDate::new(year, number, civil::Weekday::Monday);
    // Only week 53 may be missing.
    in_range(in_year(week.week()).or_else(|_| in_year(52))).map(civil::ISOWeekDate::date)
}

/// The months from the month of `first` to that of `after`.
fn months_between(first: civil::Date, after: civil::Date) -> i32 {
    let month_of = |day: civil::Date| i32::from(day.year()) * 12 + i32::from(day.month());
    month_of(after) - month_of(first)
}
