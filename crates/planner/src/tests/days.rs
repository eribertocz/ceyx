//! The days of a plan: those of the session, and those of another period (CON-9.7, CHT-4.8).

use ceyx_contracts::error::{ErrorCode, Failure};

use super::{call, member, queries, text};
use crate::PlannedRequest;
use crate::nodes::items;

/// The range each query of `plan` has, as `from/to`.
fn ranges(plan: &crate::Plan) -> Vec<String> {
    let range = |query: &crate::PlannedQuery| {
        let PlannedRequest::Query(request) = &query.request else {
            panic!("a query");
        };
        let query = member(&request.body, "query").unwrap();
        let extension = items(query, "nonportable_extensions").first();
        let range = extension
            .and_then(|extension| member(member(extension, "data")?, "date_range"))
            .map(|range| (text(range, "from").unwrap(), text(range, "to").unwrap()));
        range.map_or_else(String::new, |(from, to)| format!("{from}/{to}"))
    };
    plan.queries.iter().map(range).collect()
}

/// A relative range on the day of a sale.
fn relative(unit: &str, count: u32, include_current: bool) -> String {
    format!(
        r#""date_range":{{"field":{{"reference":"SALES.DAY"}},"relative":{{"unit":"{unit}","count":{count},"include_current":{include_current}}}}}"#
    )
}

/// The ranges of a card with the range `range` and `rest`, asked at `now` in `zone`.
fn of_card(range: &str, rest: &str, now: &'static str, zone: &'static str) -> Vec<String> {
    let data =
        format!(r#"{{"places":{{"value":[{{"metric":{{"reference":"NET"}}}}]{rest},{range}}}"#);
    let mut call = call(&[("p1", "kpi", &data)]);
    (call.now, call.zone) = (now, zone);
    ranges(&call.plan())
}

/// Each row: the reference time and the zone of the session, the unit, how many, whether with the
/// current one, and the range.
const RELATIVE: &str = "
2028-02-29T12:00:00Z UTC month 1 true 2028-02-01/2028-02-29
2026-02-28T12:00:00Z UTC month 1 true 2026-02-01/2026-02-28
2028-02-29T12:00:00Z UTC year 1 false 2027-01-01/2027-12-31
2026-03-01T03:00:00Z America/La_Paz day 1 true 2026-02-28/2026-02-28
2026-02-28T15:00:00Z Asia/Tokyo day 1 true 2026-03-01/2026-03-01
2026-12-31T23:30:00Z Europe/Madrid year 1 true 2027-01-01/2027-12-31
2026-12-31T23:30:00Z UTC year 1 true 2026-01-01/2026-12-31
2027-01-01T12:00:00Z UTC week 1 true 2026-12-28/2027-01-03
2027-01-01T12:00:00Z UTC month 2 false 2026-11-01/2026-12-31
2027-01-01T12:00:00Z UTC quarter 1 false 2026-10-01/2026-12-31
2026-03-29T21:59:59Z Europe/Madrid day 1 true 2026-03-29/2026-03-29
2026-03-29T22:00:00Z Europe/Madrid day 1 false 2026-03-29/2026-03-29
2026-10-25T22:59:59Z Europe/Madrid day 2 true 2026-10-24/2026-10-25
2026-10-25T23:00:00Z Europe/Madrid day 1 true 2026-10-26/2026-10-26
";

#[test]
fn con_9_7_a_relative_range_is_of_the_day_of_the_session_in_its_zone() {
    // The last day of February, the change of year, and the days of 23 and 25 hours of Madrid.
    for row in RELATIVE.trim().lines() {
        let [now, zone, unit, count, current, expected] = row.split(' ').collect::<Vec<_>>()[..]
        else {
            panic!("{row}");
        };
        let range = relative(unit, count.parse().unwrap(), current == "true");
        assert_eq!(of_card(&range, "}", now, zone), [expected], "{row}");
    }
}

#[test]
fn con_3_18_test_case_11_the_last_3_months_with_and_without_the_current_one() {
    let now = "2026-12-09T10:00:00Z";
    let with = of_card(&relative("month", 3, true), "}", now, "UTC");
    assert_eq!(with, ["2026-10-01/2026-12-31"]);
    let without = of_card(&relative("month", 3, false), "}", now, "UTC");
    assert_eq!(without, ["2026-09-01/2026-11-30"]);
}

#[test]
fn con_3_18_a_range_out_of_the_calendar_is_refused() {
    let data = format!(
        r#"{{"places":{{"value":[{{"metric":{{"reference":"NET"}}}}]}},{}}}"#,
        relative("year", 1_000, true)
    );
    let mut call = call(&[("p1", "kpi", &data)]);
    call.now = "0500-01-01T00:00:00Z";
    assert_eq!(call.refused(), Failure::new(ErrorCode::CON_VALUE_INVALID));
}

/// Each row: a range, the period before it, and the same period of the year before.
const COMPARED: &str = "
2026-02-01/2026-02-28 2026-01-01/2026-01-31 2025-02-01/2025-02-28
2027-02-01/2027-02-28 2027-01-01/2027-01-31 2026-02-01/2026-02-28
2028-02-01/2028-02-29 2028-01-01/2028-01-31 2027-02-01/2027-02-28
2026-01-01/2026-06-30 2025-07-01/2025-12-31 2025-01-01/2025-06-30
2024-01-01/2025-12-31 2022-01-01/2023-12-31 2023-01-01/2024-12-31
2020-12-28/2021-01-03 2020-12-21/2020-12-27 2019-12-23/2019-12-29
2026-12-01/2026-12-08 2026-11-23/2026-11-30 2025-12-01/2025-12-08
2028-02-28/2028-02-29 2028-02-26/2028-02-27 2027-02-28/2027-02-28
";

#[test]
fn cht_4_8_the_period_compared_is_moved_by_the_range_itself() {
    let rest = r#"},"comparisons":[{"id":"c1","kind":"previous_period"},{"id":"c2","kind":"same_period_last_year"}]"#;
    let compared = |range: &str| of_card(range, rest, "2026-12-09T10:00:00Z", "UTC");
    // Whole years, quarters, months and weeks, and then a number of days.
    for row in COMPARED.trim().lines() {
        let expected: Vec<&str> = row.split(' ').collect();
        let (from, to) = expected[0].split_once('/').unwrap();
        let range = format!(
            r#""date_range":{{"field":{{"reference":"SALES.DAY"}},"from":"{from}","to":"{to}"}}"#
        );
        assert_eq!(compared(&range), expected, "{row}");
    }
    // A relative range, by its own units.
    let days = compared(&relative("day", 30, true));
    assert_eq!(
        days[1..],
        ["2026-10-11/2026-11-09", "2025-11-10/2025-12-09"]
    );
    let months = compared(&relative("month", 3, true));
    assert_eq!(
        months[1..],
        ["2026-07-01/2026-09-30", "2025-10-01/2025-12-31"]
    );
}

#[test]
fn cht_4_8_menura_ctx_3a_2_the_periods_of_an_axis_are_moved_as_menura_moves_them() {
    // The cases of Menura `ctx-prior-…`: the level, the range and the comparison.
    let cases = [
        (
            "month",
            ("2024-02-10", "2024-03-31"),
            "same_period_last_year",
            "2023-02-01/2023-03-31",
        ),
        (
            "day",
            ("2024-02-29", "2024-03-31"),
            "same_period_last_year",
            "2023-02-28/2023-03-31",
        ),
        (
            "week",
            ("2020-12-28", "2021-01-03"),
            "same_period_last_year",
            "2019-12-23/2019-12-29",
        ),
        (
            "day",
            ("2024-03-01", "2024-03-31"),
            "previous_period",
            "2024-02-01/2024-02-29",
        ),
    ];
    for (level, (from, to), kind, expected) in cases {
        let data = format!(
            r#"{{"places":{{"value":[{{"metric":{{"reference":"NET"}}}}],"by":[{{"field":{{"reference":"SALES.DAY"}},"date_level":"{level}"}}]}},"date_range":{{"field":{{"reference":"SALES.DAY"}},"from":"{from}","to":"{to}"}},"comparisons":[{{"id":"c1","kind":"{kind}"}}]}}"#
        );
        let found = ranges(&call(&[("p1", "line", &data)]).plan());
        assert_eq!(found[1], expected, "{level} {from} {kind}");
    }
}

#[test]
fn kpi_1_20_test_case_13_the_trend_ends_with_the_period_of_the_end_of_the_filter() {
    let trend = |level: &str| {
        format!(r#","trend_by":[{{"field":{{"reference":"SALES.DAY"}},"date_level":"{level}"}}]}}"#)
    };
    let now = "2026-12-09T10:00:00Z";
    let of = |range: &str, rest: &str| of_card(range, rest, now, "UTC");
    let month = relative("month", 1, true);
    let found = of(&month, &trend("month"));
    assert_eq!(found, ["2026-12-01/2026-12-31", "2026-01-01/2026-12-31"]);
    let before = of(&relative("month", 1, false), &trend("week"));
    // The week that holds 30 November, and the 11 before it.
    assert_eq!(before, ["2026-11-01/2026-11-30", "2026-09-14/2026-12-06"]);
    // On another field of dates, or without any filter, it ends with today.
    let other = month.replace("SALES.DAY", "SALES.SHIPPED");
    let found = of(&other, &trend("quarter"));
    assert_eq!(found, ["2026-12-01/2026-12-31", "2024-01-01/2026-12-31"]);
    let none = of(r#""filters":[]"#, &trend("year"));
    assert_eq!(none, ["", "2015-01-01/2026-12-31"]);
}

#[test]
fn kpi_1_20_the_author_sets_the_periods_of_the_trend_and_the_other_dates_still_filter_it() {
    let data = r#"{"places":{"value":[{"metric":{"reference":"NET"}}],"trend_by":[{"field":{"reference":"SALES.DAY"},"date_level":"month"}]},"date_range":{"field":{"reference":"SALES.SHIPPED"},"from":"2026-05-01","to":"2026-05-31"}}"#;
    let mut call = call(&[("p1", "kpi", data)]);
    let look = r#","look":{"options":{"trend_periods":2}}}"#;
    call.panels = format!("{}{look}", call.panels.strip_suffix('}').unwrap());
    let plan = call.plan();
    assert_eq!(
        ranges(&plan),
        ["2026-05-01/2026-05-31", "2026-11-01/2026-12-31"]
    );
    let shipped =
        r#""filters":["\"SALES\".\"SHIPPED\" BETWEEN DATE '2026-05-01' AND DATE '2026-05-31'"]"#;
    assert!(
        queries(&plan)[1].contains(shipped),
        "{:?}",
        queries(&plan)[1]
    );
}
