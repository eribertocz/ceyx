//! A range of days of the activity log, `from` to `to`, both included: at most 31 days, `to`
//! not before `from` (CON-67.6, CON-67.7).

use ceyx_contracts::generated::Date;

/// The most days of a range (CON-67.6, CON-67.7).
const MOST_DAYS: i64 = 31;

/// The days of a range, each `YYYY-MM-DD`, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DayRange {
    /// The days, the first `from` and the last `to`.
    days: Vec<String>,
}

/// What is wrong with a range: the parameter the error names (CON-31.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RangeInvalid {
    /// `from` is missing or not a date.
    From,
    /// `to` is missing, not a date, before `from`, or more than 31 days after it.
    To,
}

impl RangeInvalid {
    /// The name of the parameter.
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::From => "from",
            Self::To => "to",
        }
    }
}

impl DayRange {
    /// The range of `from` and `to`.
    ///
    /// # Errors
    ///
    /// The parameter that is wrong: `from` first, then `to`.
    pub(super) fn of(from: Option<&str>, to: Option<&str>) -> Result<Self, RangeInvalid> {
        let first = from
            .and_then(Date::parse)
            .and_then(|date| civil_days(date.as_str()))
            .ok_or(RangeInvalid::From)?;
        let last = to
            .and_then(Date::parse)
            .and_then(|date| civil_days(date.as_str()))
            .ok_or(RangeInvalid::To)?;
        if last < first || last - first >= MOST_DAYS {
            return Err(RangeInvalid::To);
        }
        let days = (first..=last)
            .map(day_text)
            .collect::<Option<Vec<_>>>()
            .ok_or(RangeInvalid::To)?;
        Ok(Self { days })
    }

    /// The days, in order.
    pub(super) fn days(&self) -> &[String] {
        &self.days
    }

    /// The first day.
    pub(super) fn first(&self) -> &str {
        self.days.first().map_or("", String::as_str)
    }

    /// The last day.
    pub(super) fn last(&self) -> &str {
        self.days.last().map_or("", String::as_str)
    }
}

/// The days since 1970-01-01 of the day `text`, `YYYY-MM-DD` (the civil calendar).
fn civil_days(text: &str) -> Option<i64> {
    let year: i64 = text.get(0..4)?.parse().ok()?;
    let month: i64 = text.get(5..7)?.parse().ok()?;
    let day: i64 = text.get(8..10)?.parse().ok()?;
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month_from_march = (month + 9) % 12;
    let day_of_year = (153 * month_from_march + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    (day_text(days)? == text).then_some(days)
}

/// The day `days` after 1970-01-01, `YYYY-MM-DD`.
fn day_text(days: i64) -> Option<String> {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (0..=9_999)
        .contains(&year)
        .then(|| format!("{year:04}-{month:02}-{day:02}"))
}

#[cfg(test)]
mod tests {
    use super::{DayRange, RangeInvalid};

    #[test]
    fn con_67_6_con_67_7_a_range_holds_at_most_31_days_and_to_is_not_before_from() {
        let range = DayRange::of(Some("2026-12-30"), Some("2027-01-02")).unwrap();
        assert_eq!(
            range.days(),
            ["2026-12-30", "2026-12-31", "2027-01-01", "2027-01-02"]
        );
        assert_eq!(
            DayRange::of(Some("2026-02-01"), Some("2026-03-03"))
                .unwrap()
                .days()
                .len(),
            31
        );
        assert_eq!(
            DayRange::of(Some("2026-02-01"), Some("2026-03-04")),
            Err(RangeInvalid::To)
        );
        assert_eq!(
            DayRange::of(Some("2026-12-07"), Some("2026-12-06")),
            Err(RangeInvalid::To)
        );
        assert_eq!(
            DayRange::of(Some("2026-02-30"), Some("2026-03-01")),
            Err(RangeInvalid::From)
        );
        assert_eq!(
            DayRange::of(None, Some("2026-03-01")),
            Err(RangeInvalid::From)
        );
        assert_eq!(
            DayRange::of(Some("2026-03-01"), None),
            Err(RangeInvalid::To)
        );
        assert_eq!(RangeInvalid::To.name(), "to");
    }
}
