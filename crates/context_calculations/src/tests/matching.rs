//! The rows of two results, matched.

use ceyx_contracts::document::AccipiterValue;
use ceyx_contracts::generated::{PanelResultElementType as Type, PanelResultPair};
use ceyx_dates::{CalendarUnit, PeriodShift};
use ceyx_planner::{Calculation, Pairing};

use super::{asked, cell, column, held, number, of_part, periods, rows, said};
use crate::{Calculate, CalculationRefusal, ExactCalculations};

/// Each pair as `now-then`, with its status.
fn written(pairs: &[PanelResultPair]) -> Vec<String> {
    let row = |row: Option<ceyx_contracts::document::SafeInteger>| {
        row.map_or(String::new(), |row| row.get().to_string())
    };
    pairs
        .iter()
        .map(|pair| {
            format!(
                "{}-{} {}",
                row(pair.now),
                row(pair.then),
                pair.status.as_str()
            )
        })
        .collect()
}

/// The pairing by the columns `members`.
fn by(members: &[&str]) -> Pairing {
    Pairing {
        members: members.iter().map(|name| (*name).to_owned()).collect(),
        periods: None,
    }
}

#[test]
fn con_10_12_test_case_11_a_member_only_now_or_only_then_has_no_difference() {
    let columns = [column("region", Type::Text), column("sales", Type::Decimal)];
    let now = rows(&[&["North", "30"], &["", "8"], &["West", "5"]]);
    let then = rows(&[&["South", "7"], &["", "4"], &["North", "20"]]);
    let (now, then) = (held(&columns, &now), held(&columns, &then));
    let calculations = ExactCalculations::new();
    let pairing = by(&["region"]);
    let pairs = calculations.pairs(&pairing, &now, &then).unwrap();
    assert_eq!(
        written(&pairs),
        ["0-2 both", "1-1 both", "2- new", "-0 gone"]
    );
    let difference = asked("sales", Calculation::Difference(of_part("sales", pairing)));
    let column = calculations.paired_column(&difference, &pairs, &now, &then);
    let column = column.unwrap();
    assert_eq!(said(&column), ["10", "4", "no_basis", "no_basis"]);
    assert_eq!(column.of, ["sales_1", "sales_1"]);
}

#[test]
fn con_10_19_test_case_32_a_card_is_compared_with_the_row_of_its_own_member() {
    let columns = [column("region", Type::Text), column("sales", Type::Decimal)];
    let now = rows(&[&["North", "30"], &["South", "20"], &["West", "10"]]);
    let then = rows(&[&["West", "8"], &["North", "40"]]);
    let (now, then) = (held(&columns, &now), held(&columns, &then));
    let calculations = ExactCalculations::new();
    let pairs = calculations.pairs(&by(&["region"]), &now, &then).unwrap();
    let base = of_part("sales", by(&["region"]));
    let change = asked("sales", Calculation::PercentageDifference(base));
    let column = calculations
        .paired_column(&change, &pairs, &now, &then)
        .unwrap();
    assert_eq!(said(&column), ["-25.000000", "no_basis", "25.000000"]);
}

#[test]
fn con_10_19_a_card_is_compared_with_the_only_row_of_a_part() {
    let columns = [column("sales", Type::Integer)];
    let (now, then) = ([vec![number(12.0)]], [vec![number(10.0)]]);
    let calculations = ExactCalculations::new();
    let base = of_part("sales", Pairing::default());
    let difference = asked("sales", Calculation::Difference(base));
    let of = |then: &[Vec<AccipiterValue>]| {
        let (now, then) = (held(&columns, &now), held(&columns, then));
        let pairs = calculations
            .pairs(&Pairing::default(), &now, &then)
            .unwrap();
        let column = calculations.paired_column(&difference, &pairs, &now, &then);
        said(&column.unwrap()).join(" ")
    };
    assert_eq!(of(&then), "2");
    assert_eq!(of(&[]), "no_basis");
}

#[test]
fn cht_4_8_a_period_is_compared_with_itself_moved() {
    let columns = [column("day", Type::Date), column("sales", Type::Integer)];
    let calculations = ExactCalculations::new();
    let matched = |level, unit, now: &[&[&str]], then: &[&[&str]]| {
        let shift = PeriodShift { count: -1, unit };
        let pairing = Pairing {
            members: Vec::new(),
            periods: Some(periods("day", level, shift)),
        };
        let (now, then) = (rows(now), rows(then));
        let pairs = calculations.pairs(&pairing, &held(&columns, &now), &held(&columns, &then));
        written(&pairs.unwrap())
    };
    // The last three days of March have the last one of February, and no value has none.
    let found = matched(
        CalendarUnit::Day,
        CalendarUnit::Month,
        &[
            &["2026-03-28", "1"],
            &["2026-03-30", "1"],
            &["2026-03-31", "1"],
            &["", "1"],
        ],
        &[&["2026-02-27", "1"], &["2026-02-28", "1"], &["", "1"]],
    );
    assert_eq!(
        found,
        ["0-1 both", "1-1 both", "2-1 both", "3-2 both", "-0 gone"]
    );
    // Menura CTX-3a.2: week 53 of 2020 has week 52 of 2019.
    let found = matched(
        CalendarUnit::Week,
        CalendarUnit::Year,
        &[&["2020-12-28", "1"]],
        &[&["2019-12-23", "1"]],
    );
    assert_eq!(found, ["0-0 both"]);
    // Instants are the days of the zone of the session: midnight in Madrid.
    let found = matched(
        CalendarUnit::Month,
        CalendarUnit::Year,
        &[
            &["2026-03-31T22:00:00.000000Z", "1"],
            &["2026-02-01T00:00:00.000000", "1"],
        ],
        &[
            &["2025-03-31T22:00:00.000000Z", "1"],
            &["2025-02-01T00:00:00.000000", "1"],
        ],
    );
    assert_eq!(found, ["0-0 both", "1-1 both"]);
}

#[test]
fn cht_4_8_a_column_that_holds_no_periods_is_refused() {
    let columns = [column("day", Type::Text)];
    let shift = PeriodShift {
        count: -1,
        unit: CalendarUnit::Year,
    };
    let refused = |value: AccipiterValue, name: &str| {
        let pairing = Pairing {
            members: Vec::new(),
            periods: Some(periods(name, CalendarUnit::Day, shift)),
        };
        let rows = [vec![value]];
        let result = held(&columns, &rows);
        ExactCalculations::new()
            .pairs(&pairing, &result, &result)
            .unwrap_err()
    };
    let not_periods = CalculationRefusal::NotPeriods;
    assert_eq!(refused(cell("North"), "day"), not_periods);
    assert_eq!(refused(cell("0000-05-01"), "day"), not_periods);
    assert_eq!(refused(number(1.0), "day"), not_periods);
    assert_eq!(
        refused(cell("2026-01-01"), "other"),
        CalculationRefusal::ColumnMissing
    );
}

#[test]
fn con_10_12_no_two_different_members_are_taken_for_one() {
    let columns = [column("one", Type::Text), column("two", Type::Text)];
    let object = |name: &str| AccipiterValue::Object(vec![(name.to_owned(), number(1.0))]);
    let now = [
        vec![cell("a1:b"), cell("c")],
        vec![number(1.0), AccipiterValue::Boolean(true)],
        vec![
            AccipiterValue::List(vec![cell("x"), cell("y")]),
            object("days"),
        ],
    ];
    let then = [
        vec![cell("a"), cell("1:bc")],
        vec![cell("1"), AccipiterValue::Boolean(true)],
        vec![AccipiterValue::List(vec![cell("xy")]), object("days")],
        vec![
            AccipiterValue::List(vec![cell("x"), cell("y")]),
            object("months"),
        ],
    ];
    let (now, then) = (held(&columns, &now), held(&columns, &then));
    let calculations = ExactCalculations::new();
    let pairing = by(&["one", "two"]);
    let pairs = calculations.pairs(&pairing, &now, &then).unwrap();
    assert!(
        pairs
            .iter()
            .all(|pair| pair.now.is_none() || pair.then.is_none())
    );
    let same = calculations.pairs(&pairing, &now, &now).unwrap();
    assert_eq!(written(&same), ["0-0 both", "1-1 both", "2-2 both"]);
}
