//! The forms the calendar is asked with, and its days.

use ceyx_contracts::generated::{Date, Instant};

use crate::{
    Calendar, CalendarUnit, DatesRefusal, DayRange, GregorianCalendar, PeriodShift, TimeZoneName,
};

fn date(text: &str) -> Date {
    Date::parse(text).unwrap()
}

fn zone(name: &str) -> TimeZoneName {
    TimeZoneName::new(name).unwrap()
}

fn range(first: &str, last: &str) -> DayRange {
    DayRange {
        first: date(first),
        last: date(last),
    }
}

fn shift(count: i32, unit: CalendarUnit) -> PeriodShift {
    PeriodShift { count, unit }
}

#[test]
fn con_9_12_a_time_zone_name_has_1_to_64_characters() {
    let longest = "z".repeat(64);
    for accepted in ["Europe/Madrid", "Z", longest.as_str()] {
        assert_eq!(TimeZoneName::new(accepted).unwrap().as_str(), accepted);
    }
    assert_eq!(TimeZoneName::new(""), None);
    assert_eq!(TimeZoneName::new(&"z".repeat(65)), None);
}

#[test]
fn con_9_7_the_day_of_an_instant_is_that_of_the_zone_of_the_session() {
    let calendar = GregorianCalendar::default();
    let cases = [
        ("2026-12-31T23:30:00Z", "Europe/Madrid", "2027-01-01"),
        ("2027-01-01T03:59:59.999Z", "America/La_Paz", "2026-12-31"),
        ("2027-01-01T04:00:00Z", "America/La_Paz", "2027-01-01"),
        ("2028-02-28T23:59:59Z", "UTC", "2028-02-28"),
        ("2028-02-28T15:00:00Z", "Asia/Tokyo", "2028-02-29"),
        ("2026-02-28T15:00:00Z", "Asia/Tokyo", "2026-03-01"),
        // The clock goes from 2 to 3 on this night: midnight is one hour nearer after it.
        ("2026-03-29T21:59:59Z", "Europe/Madrid", "2026-03-29"),
        ("2026-03-29T22:00:00Z", "Europe/Madrid", "2026-03-30"),
        ("2026-10-25T22:59:59Z", "Europe/Madrid", "2026-10-25"),
        ("2026-10-25T23:00:00Z", "Europe/Madrid", "2026-10-26"),
    ];
    for (instant, name, day) in cases {
        let instant = Instant::parse(instant).unwrap();
        assert_eq!(
            calendar.day_at(&instant, &zone(name)),
            Ok(date(day)),
            "{instant:?}"
        );
    }
}

#[test]
fn con_9_7_a_day_starts_at_its_first_instant_with_23_24_or_25_hours() {
    let calendar = GregorianCalendar::new();
    let cases = [
        ("2026-03-29", "Europe/Madrid", "2026-03-28T23:00:00.000Z"),
        ("2026-03-30", "Europe/Madrid", "2026-03-29T22:00:00.000Z"),
        ("2026-10-25", "Europe/Madrid", "2026-10-24T22:00:00.000Z"),
        ("2026-10-26", "Europe/Madrid", "2026-10-25T23:00:00.000Z"),
        // Here the clock goes from 0 to 1: the day starts at 1.
        ("2026-09-06", "America/Santiago", "2026-09-06T04:00:00.000Z"),
        ("2026-09-07", "America/Santiago", "2026-09-07T03:00:00.000Z"),
        ("0000-01-01", "UTC", "0000-01-01T00:00:00.000Z"),
    ];
    for (day, name, start) in cases {
        let found = calendar.start_of(&date(day), &zone(name));
        assert_eq!(found, Ok(Instant::parse(start).unwrap()), "{day} {name}");
    }
}

#[test]
fn con_9_7_a_zone_or_a_day_that_is_none_is_refused() {
    let calendar = GregorianCalendar::new();
    let instant = Instant::parse("9999-12-31T23:59:59Z").unwrap();
    let unknown = zone("Europe/Nowhere");
    assert_eq!(
        calendar.day_at(&instant, &unknown),
        Err(DatesRefusal::UnknownTimeZone)
    );
    let day = date("2026-01-01");
    assert_eq!(
        calendar.start_of(&day, &unknown),
        Err(DatesRefusal::UnknownTimeZone)
    );
    let out = Err(DatesRefusal::OutOfRange);
    assert_eq!(calendar.day_at(&instant, &zone("Asia/Tokyo")), out);
    assert_eq!(
        calendar.moved(&date("2026-02-30"), 1, CalendarUnit::Day),
        out
    );
    assert_eq!(
        calendar.moved(&date("9999-12-31"), 1, CalendarUnit::Day),
        out
    );
    assert_eq!(
        calendar.moved(&date("0000-01-01"), -1, CalendarUnit::Year),
        out
    );
    assert_eq!(calendar.moved(&day, i32::MAX, CalendarUnit::Year), out);
    let years = shift(i32::MAX, CalendarUnit::Year);
    let moved = calendar.moved_period(&day, CalendarUnit::Week, years);
    assert_eq!(moved, Err(DatesRefusal::OutOfRange));
    let backwards = calendar.length_of(&range("2026-01-02", "2026-01-01"));
    assert_eq!(backwards, Err(DatesRefusal::OutOfRange));
}

#[test]
fn con_3_16_a_period_is_a_whole_week_month_quarter_or_year() {
    let calendar = GregorianCalendar::new();
    let cases = [
        ("2028-02-29", CalendarUnit::Day, "2028-02-29", "2028-02-29"),
        (
            "2028-02-29",
            CalendarUnit::Month,
            "2028-02-01",
            "2028-02-29",
        ),
        (
            "2026-02-28",
            CalendarUnit::Month,
            "2026-02-01",
            "2026-02-28",
        ),
        ("2027-01-01", CalendarUnit::Week, "2026-12-28", "2027-01-03"),
        (
            "2026-12-31",
            CalendarUnit::Quarter,
            "2026-10-01",
            "2026-12-31",
        ),
        (
            "2026-05-17",
            CalendarUnit::Quarter,
            "2026-04-01",
            "2026-06-30",
        ),
        ("2026-12-31", CalendarUnit::Year, "2026-01-01", "2026-12-31"),
    ];
    for (day, unit, first, last) in cases {
        let found = calendar.period_of(&date(day), unit);
        assert_eq!(found, Ok(range(first, last)), "{day} {unit:?}");
    }
}

#[test]
fn cht_4_8_a_day_moves_to_the_same_number_or_to_the_last_of_the_month() {
    let calendar = GregorianCalendar::new();
    let cases = [
        ("2026-03-31", -1, CalendarUnit::Month, "2026-02-28"),
        ("2028-03-31", -1, CalendarUnit::Month, "2028-02-29"),
        ("2026-05-31", -1, CalendarUnit::Quarter, "2026-02-28"),
        ("2028-02-29", -1, CalendarUnit::Year, "2027-02-28"),
        ("2027-02-28", 1, CalendarUnit::Year, "2028-02-28"),
        ("2027-01-01", -1, CalendarUnit::Week, "2026-12-25"),
        ("2027-01-01", -1, CalendarUnit::Day, "2026-12-31"),
    ];
    for (day, count, unit, moved) in cases {
        let found = calendar.moved(&date(day), count, unit);
        assert_eq!(found, Ok(date(moved)), "{day} {count} {unit:?}");
    }
}

#[test]
fn cht_4_8_a_week_moves_by_its_monday_or_by_its_number() {
    let calendar = GregorianCalendar::new();
    let cases = [
        // Week 53 of 2020: 2019 has none, so it is week 52.
        ("2021-01-03", CalendarUnit::Year, "2019-12-23", "2019-12-29"),
        ("2026-01-01", CalendarUnit::Year, "2024-12-30", "2025-01-05"),
        // Its Monday is 26 February; a quarter before, 26 November is the Sunday of its week.
        (
            "2024-03-01",
            CalendarUnit::Quarter,
            "2023-11-20",
            "2023-11-26",
        ),
        (
            "2024-03-31",
            CalendarUnit::Month,
            "2024-02-19",
            "2024-02-25",
        ),
        ("2024-03-31", CalendarUnit::Week, "2024-03-18", "2024-03-24"),
    ];
    for (day, unit, first, last) in cases {
        let found = calendar.moved_period(&date(day), CalendarUnit::Week, shift(-1, unit));
        assert_eq!(found, Ok(range(first, last)), "{day} {unit:?}");
    }
    let month = calendar.moved_period(
        &date("2024-02-10"),
        CalendarUnit::Month,
        shift(-1, CalendarUnit::Year),
    );
    assert_eq!(month, Ok(range("2023-02-01", "2023-02-28")));
}

#[test]
fn cht_4_8_a_range_is_as_long_as_the_largest_unit_it_covers_exactly() {
    let calendar = GregorianCalendar::new();
    let cases = [
        ("2024-01-01", "2025-12-31", 2, CalendarUnit::Year),
        ("2026-01-01", "2026-06-30", 2, CalendarUnit::Quarter),
        ("2025-12-01", "2026-01-31", 2, CalendarUnit::Month),
        ("2028-02-01", "2028-02-29", 1, CalendarUnit::Month),
        ("2028-02-01", "2028-02-28", 28, CalendarUnit::Day),
        ("2026-12-28", "2027-01-10", 2, CalendarUnit::Week),
        ("2026-12-29", "2027-01-11", 14, CalendarUnit::Day),
        ("2026-03-05", "2026-03-05", 1, CalendarUnit::Day),
    ];
    for (first, last, count, unit) in cases {
        let found = calendar.length_of(&range(first, last));
        assert_eq!(found, Ok(shift(count, unit)), "{first} {last}");
    }
}
