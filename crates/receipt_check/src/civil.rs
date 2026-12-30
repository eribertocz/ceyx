//! Days and times of day, read from the texts of a result and of a receipt.

/// The days from 1970-01-01 to `year`-`month`-`day` of the proleptic Gregorian calendar, counted in
/// eras of 400 years that start on March 1.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let month_from_march = (month + 9) % 12;
    let day_of_year = (153 * month_from_march + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The number `digits` writes, when it is of one to nine digits and nothing else.
pub(crate) fn number(digits: &str) -> Option<i64> {
    let is_number = (1..=9).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit());
    is_number.then(|| digits.parse().ok()).flatten()
}

/// The days from 1970-01-01 to the day `text`, `YYYY-MM-DD`, whose year may have a sign and more
/// digits. A month from 1 to 12 and a day from 1 to 31 are taken as they are: who needs a day of the
/// calendar writes it again and compares.
pub(crate) fn day_number(text: &str) -> Option<i64> {
    let (rest, day) = text.rsplit_once('-')?;
    let (year, month) = rest.rsplit_once('-')?;
    let (month, day) = (number(month)?, number(day)?);
    let year = match year.strip_prefix('-') {
        Some(before) => -number(before)?,
        None => number(year)?,
    };
    ((1..=12).contains(&month) && (1..=31).contains(&day))
        .then(|| days_from_civil(year, month, day))
}

/// The seconds from midnight to `text`, `HH:MM:SS`.
pub(crate) fn second_of_day(text: &str) -> Option<i64> {
    let mut parts = text.split(':');
    let (hour, minute) = (number(parts.next()?)?, number(parts.next()?)?);
    let second = number(parts.next()?)?;
    let is_time = parts.next().is_none() && hour < 24 && minute < 60 && second < 60;
    is_time.then_some(hour * 3_600 + minute * 60 + second)
}
