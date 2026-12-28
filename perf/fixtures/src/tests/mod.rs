//! The tests of the fixtures: their sizes, their queries, and the fingerprint against the
//! vectors Accipiter publishes (its `conformance/golden/fingerprint/`, of 0.9.0).

use std::collections::BTreeSet;

use serde_json::Value;

use crate::cell::Cell;
use crate::column::{Column, LogicalType};
use crate::dashboards::Dashboard;
use crate::fixture::Fixture;
use crate::question::Question;
use crate::{Built, dates, fingerprint};

/// The questions of `dashboard` for each panel, in order.
fn questions_by_panel(dashboard: Dashboard) -> Vec<usize> {
    let mut panels: Vec<(String, usize)> = Vec::new();
    for question in dashboard.questions() {
        let panel = question.name.split('/').next().unwrap().to_owned();
        match panels.last_mut() {
            Some((last, count)) if *last == panel => *count += 1,
            _ => panels.push((panel, 1)),
        }
    }
    panels.into_iter().map(|(_, count)| count).collect()
}

/// How many panels of `dashboard` are of each type of `types`.
fn panels_of(dashboard: Dashboard, types: &[&str]) -> Vec<usize> {
    let definition = dashboard.definition();
    let panels = definition["panels"].as_array().unwrap();
    let of = |wanted: &str| {
        panels
            .iter()
            .filter(|panel| panel["type"] == wanted)
            .count()
    };
    assert_eq!(
        types.iter().map(|wanted| of(wanted)).sum::<usize>(),
        panels.len()
    );
    types.iter().map(|wanted| of(wanted)).collect()
}

#[test]
fn prf_2_7_dashboard_a_has_12_panels_and_30_queries() {
    let counts = panels_of(Dashboard::A, &["kpi", "line", "bar", "pie"]);
    assert_eq!(counts, [4, 4, 3, 1]);
    let by_panel = questions_by_panel(Dashboard::A);
    assert_eq!(by_panel, [3, 3, 3, 3, 2, 2, 2, 2, 3, 3, 2, 2]);
    assert_eq!(by_panel.iter().sum::<usize>(), 30);
}

#[test]
fn prf_2_8_dashboard_b_has_25_panels_50_queries_and_3_filters() {
    let counts = panels_of(Dashboard::B, &["kpi", "line", "bar", "pie", "table"]);
    assert_eq!(counts, [6, 6, 6, 3, 4]);
    assert_eq!(questions_by_panel(Dashboard::B).iter().sum::<usize>(), 50);
    let definition = Dashboard::B.definition();
    assert_eq!(definition["filters"].as_array().unwrap().len(), 3);
    assert_eq!(definition["interactions"]["cross_filter_mode"], "filter");
    // PRF-1.5 measures results of at most 500 rows.
    let most = Dashboard::B
        .questions()
        .iter()
        .map(|question| question.rows.count())
        .max();
    assert!(most.unwrap() <= 500);
}

#[test]
fn prf_2_7_prf_2_8_no_two_queries_of_a_dashboard_are_one() {
    for dashboard in [Dashboard::A, Dashboard::B] {
        let questions = dashboard.questions();
        let keys: BTreeSet<String> = questions.iter().map(Question::key).collect();
        assert_eq!(keys.len(), questions.len());
    }
}

#[test]
fn prf_2_9_the_table_has_2_000_000_rows_of_50_columns_in_pages() {
    let pages = Fixture::ReferenceTable.questions();
    assert_eq!(
        pages.iter().map(|page| page.rows.count()).sum::<usize>(),
        2_000_000
    );
    assert!(pages.iter().all(|page| page.columns.len() == 50));
    let keys: BTreeSet<String> = pages.iter().map(Question::key).collect();
    assert_eq!(keys.len(), pages.len());
    // A page asks for the orders after the last one of the page before.
    let last = pages[0].rows.row(pages[0].rows.count() - 1);
    assert_eq!(last[0], Cell::Integer(2_000));
    assert!(pages[1].key().contains("sales.order_number > 2000"));
    assert_eq!(pages[1].rows.row(0)[0], Cell::Integer(2_001));
}

#[test]
fn prf_2_10_the_pivot_has_1_000_rows_50_columns_and_100_000_cells() {
    let pivot = Fixture::ReferencePivot.questions().swap_remove(0);
    let count = pivot.rows.count();
    let members = |places: std::ops::Range<usize>| -> BTreeSet<String> {
        let row = |place| pivot.rows.row(place)[places.clone()].to_vec();
        (0..count)
            .map(|place| format!("{:?}", row(place)))
            .collect()
    };
    assert_eq!(members(0..3).len(), 1_000);
    assert_eq!(members(3..4).len(), 50);
    assert_eq!(members(0..4).len(), count);
    let metrics = pivot.columns.len() - 4;
    assert_eq!(count * metrics, 100_000);
}

#[test]
fn prf_2_11_the_filters_of_the_map_leave_exactly_their_points() {
    let [every, kinds, district] = Fixture::ReferenceMap.questions().try_into().ok().unwrap();
    assert_eq!(every.rows.count(), 1_000_000);
    assert_eq!(kinds.rows.count(), 250_000);
    assert_eq!(district.rows.count(), 50_000);
    let members: BTreeSet<String> = (0..1_000)
        .map(|place| format!("{:?}", every.rows.row(place)[2]))
        .collect();
    assert_eq!(members.len(), 8);
    // What a filter leaves is what it names, and is among all the points.
    let is_kept = |row: &[Cell]| matches!(&row[2], Cell::Text(kind) if kind == "Kind 01" || kind == "Kind 02");
    let mut kept = (0..)
        .map(|place| every.rows.row(place))
        .filter(|row| is_kept(row));
    for place in 0..1_000 {
        assert_eq!(Some(kinds.rows.row(place)), kept.next());
    }
    let last = district.rows.row(49_999);
    assert_eq!(last, every.rows.row(999_847));
}

#[test]
fn prf_2_6_the_same_query_has_the_same_result_in_every_dashboard() {
    let (a, b) = (Dashboard::A.questions(), Dashboard::B.questions());
    let mut shared = 0;
    for one in &a {
        for other in b.iter().filter(|other| other.key() == one.key()) {
            let (one, other) = (one.built().unwrap(), other.built().unwrap());
            assert_eq!(one.fingerprint, other.fingerprint);
            assert_eq!(one.arrow, other.arrow);
            shared += 1;
        }
    }
    assert!(shared > 0);
}

/// A vector of Accipiter: its columns, its rows and its fingerprint.
fn vector(text: &str) -> (Vec<Column>, Vec<Vec<Cell>>, String) {
    let vector: Value = serde_json::from_str(text).unwrap();
    let columns = vector["columns"].as_array().unwrap().iter().map(|column| {
        let logical_type = match column["type"]["type"].as_str().unwrap() {
            "text" => LogicalType::Text,
            "integer" => LogicalType::Integer,
            other => panic!("the fixtures have no {other}"),
        };
        Column {
            name: column["name"].as_str().unwrap().to_owned(),
            logical_type,
            nullable: column["nullable"].as_bool().unwrap(),
        }
    });
    let cell = |value: &Value| match (&value["text"], &value["integer"]) {
        (Value::String(text), _) => Cell::Text(text.clone()),
        (_, Value::String(digits)) => Cell::Integer(digits.parse().unwrap()),
        _ => Cell::Null,
    };
    let rows = vector["rows"].as_array().unwrap().iter();
    let rows = rows.map(|row| row.as_array().unwrap().iter().map(cell).collect());
    let signed = vector["fingerprint"].as_str().unwrap().to_owned();
    (columns.collect(), rows.collect(), signed)
}

#[test]
fn prf_2_12_the_fingerprint_is_that_of_the_vectors_of_accipiter() {
    for text in [
        include_str!("accipiter/empty.json"),
        include_str!("accipiter/one-row.json"),
        include_str!("accipiter/repeated-row.json"),
        include_str!("accipiter/rows-in-order.json"),
        include_str!("accipiter/rows-in-another-order.json"),
    ] {
        let (columns, rows, signed) = vector(text);
        assert_eq!(fingerprint(&columns, &rows).unwrap(), signed);
    }
}

#[test]
fn prf_2_12_every_type_is_written_as_accipiter_writes_it() {
    let columns = [
        Column::nullable("text", LogicalType::Text),
        Column::nullable("integer", LogicalType::Integer),
        Column::nullable("decimal", LogicalType::Decimal),
        Column::nullable("float", LogicalType::Float),
        Column::nullable("date", LogicalType::Date),
    ];
    let rows = vec![
        vec![
            Cell::Text("a \"b\"".to_owned()),
            Cell::Integer(-7),
            Cell::Decimal(-5),
            Cell::Float(41.25),
            Cell::Date(dates::days_since_epoch(2026, 2, 28)),
        ],
        vec![Cell::Null; 5],
        vec![
            Cell::Text(String::new()),
            Cell::Integer(0),
            Cell::Decimal(125_000_050),
            Cell::Float(40.0),
            Cell::Date(-1),
        ],
    ];
    let built = Built::of(&columns, &rows).unwrap();
    assert_eq!(
        built.json_rows.unwrap(),
        concat!(
            r#"[["a \"b\"",-7,"-0.05",41.25,"2026-02-28"],[null,null,null,null,null],"#,
            r#"["",0,"1250000.50",40,"1969-12-31"]]"#
        )
    );
}

#[test]
fn prf_2_6_the_days_go_there_and_back() {
    for (year, month, day, text) in [
        (1970, 1, 1, "1970-01-01"),
        (2000, 2, 29, "2000-02-29"),
        (2024, 12, 31, "2024-12-31"),
        (2100, 3, 1, "2100-03-01"),
    ] {
        assert_eq!(
            dates::written(dates::days_since_epoch(year, month, day)),
            text
        );
    }
}

/// The bytes that `text` writes in hexadecimal, its spaces apart.
fn bytes_of(text: &str) -> Vec<u8> {
    let digits: String = text.split_whitespace().collect();
    (0..digits.len() / 2)
        .map(|place| u8::from_str_radix(&digits[place * 2..place * 2 + 2], 16).unwrap())
        .collect()
}

/// The canonical bytes of each type, written by hand from the table of RCP-3.3 of Accipiter: the
/// tag, then the value in network order.
#[test]
fn prf_2_12_the_bytes_of_every_type_are_those_of_the_table_of_accipiter() {
    for (cell, written) in [
        (Cell::Null, "00"),
        (Cell::Text("aé".to_owned()), "05 00000003 61 c3a9"),
        (Cell::Integer(1_250), "02 000000000000000000000000000004e2"),
        (Cell::Integer(-7), "02 fffffffffffffffffffffffffffffff9"),
        // 1250000.50 and -0.05, of scale 2.
        (
            Cell::Decimal(125_000_050),
            "03 02 00000000000000000000000007735972",
        ),
        (Cell::Decimal(-5), "03 02 fffffffffffffffffffffffffffffffb"),
        // 41.25 is 1.2890625 by 2 to the 5th: exponent 0x404, fraction 0x4a.
        (Cell::Float(41.25), "04 4044a00000000000"),
        (Cell::Float(-0.0), "04 0000000000000000"),
        // 2000-01-01 is the day 10 957.
        (
            Cell::Date(dates::days_since_epoch(2000, 1, 1)),
            "06 00002acd",
        ),
        (Cell::Date(-1), "06 ffffffff"),
    ] {
        let mut encoded = Vec::new();
        cell.encode(&mut encoded);
        assert_eq!(encoded, bytes_of(written), "{cell:?}");
    }
}

#[test]
fn prf_2_12_a_changed_value_is_there_whatever_the_first_row_holds() {
    let (mut questions, mut nulls) = (Dashboard::A.questions(), 0);
    questions.extend(Dashboard::B.questions());
    for question in &questions {
        let first = question.rows.row(0);
        nulls += usize::from(first.last() == Some(&Cell::Null));
        let right = question.built().unwrap();
        let changed = question.built_with_a_changed_value("signed").unwrap();
        assert_ne!(changed.json_rows, right.json_rows, "{}", question.name);
        assert_eq!(changed.fingerprint, "signed");
    }
    assert!(nulls > 0, "a first row ends with a null");
    let none: Vec<Vec<Cell>> = Vec::new();
    questions[0].rows = std::sync::Arc::new(none);
    assert!(questions[0].built_with_a_changed_value("signed").is_err());
}
