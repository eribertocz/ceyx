//! A day of the calendar as a number, so that a text that is no day is refused (ADM-7.5) and
//! the days between two are counted (STO-8.4).

use ceyx_clock_and_randomness::WallTime;

/// The nanoseconds of a day.
const DAY_NANOSECONDS: i128 = 86_400_000_000_000;

/// The characters of a day, `YYYY-MM-DD`.
const DAY_CHARACTERS: usize = 10;

/// A UTC day, by the days since 1970-01-01.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Day(i64);

impl Day {
    /// The day `text`, `YYYY-MM-DD`, or `None` when it is no day of the calendar.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let year: i64 = text.get(0..4)?.parse().ok()?;
        let month: i64 = text.get(5..7)?.parse().ok()?;
        let day: i64 = text.get(8..10)?.parse().ok()?;
        let from_march = (month + 9) % 12;
        let year = if month <= 2 { year - 1 } else { year };
        let leap_days = year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400);
        let days = year * 365 + leap_days + (153 * from_march + 2) / 5 + day - 719_469;
        let read = Self(days);
        (read.text()? == text).then_some(read)
    }

    /// The day `days` days after this one, before it when negative.
    pub(crate) const fn plus(self, days: i64) -> Self {
        Self(self.0 + days)
    }

    /// The days from `earlier` to this one, negative when it is after it.
    pub(crate) const fn since(self, earlier: Self) -> i64 {
        self.0 - earlier.0
    }

    /// The day as `YYYY-MM-DD`, or `None` outside the years 0000 to 9999.
    pub(crate) fn text(self) -> Option<String> {
        WallTime::from_unix_nanoseconds(i128::from(self.0) * DAY_NANOSECONDS)
            .rfc3339()?
            .get(..DAY_CHARACTERS)
            .map(str::to_owned)
    }
}

#[cfg(test)]
mod tests {
    use super::Day;

    #[test]
    fn adm_7_15_the_days_are_counted_across_months_and_leap_years() {
        let day = |text| Day::parse(text).unwrap();
        assert_eq!(day("1970-01-01"), Day(0));
        assert_eq!(day("2024-03-01").since(day("2024-02-28")), 2);
        assert_eq!(day("2026-03-01").since(day("2026-02-28")), 1);
        assert_eq!(day("2026-12-31").plus(1).text().unwrap(), "2027-01-01");
        assert_eq!(Day::parse("2026-02-29"), None);
        assert_eq!(Day::parse("2026-13-01"), None);
        assert_eq!(Day::parse("activity"), None);
    }
}
