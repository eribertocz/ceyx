//! The queries of a chart and of a table (CHT-4.7).

use ceyx_accipiter_client::ResultFormat;
use ceyx_contracts::error::{ErrorCode, Failure};

use super::{answered, calculated, call, extended, format_at, queries, query_at, told, values};
use crate::{Calculation, CalculationBase};

/// The first quarter of 2026, as the range of a panel.
const QUARTER: &str =
    r#""date_range":{"field":{"reference":"SALES.DAY"},"from":"2026-01-01","to":"2026-03-31"}"#;

/// The same, as a query has it.
const IN_QUARTER: &str =
    r#""date_range":{"dimension":"SALES.DAY","from":"2026-01-01","to":"2026-03-31"},"#;

/// The plan of a panel of `kind` with net sales by `by`, and `rest` in its data.
fn chart(kind: &str, by: &str, rest: &str) -> super::Call {
    let data = format!(
        r#"{{"places":{{"value":[{{"metric":{{"reference":"NET"}}}}]{by}}},{QUARTER}{rest}}}"#
    );
    call(&[("p1", kind, &data)])
}

/// The place `by` with the region.
const BY_REGION: &str = r#","by":[{"field":{"reference":"STORES.REGION"}}]"#;

/// The place `by` with the months of a sale.
const BY_MONTH: &str = r#","by":[{"field":{"reference":"SALES.DAY"},"date_level":"month"}]"#;

/// The query of net sales by region with `limit` and `order`.
fn by_region(limit: &str, order: &str) -> String {
    let members = format!(r#"{IN_QUARTER}{limit}"order_by":[{order}],"#);
    extended(
        r#""dimensions":["STORES.REGION"],"metrics":["NET"]"#,
        &members,
    )
}

/// An order of the largest first and then by region.
const LARGEST: &str = r#"{"direction":"desc","nulls":"last","output":"NET"},{"direction":"asc","nulls":"last","output":"REGION"}"#;

#[test]
fn cht_4_2_cht_4_6_bars_are_the_largest_12_in_a_total_order() {
    assert_eq!(
        queries(&chart("bar", BY_REGION, "").plan()),
        [by_region(r#""limit":12,"#, LARGEST)]
    );
    let limited = chart(
        "bar",
        BY_REGION,
        r#","limit":{"count":10,"by":{"place":"value"}}"#,
    );
    assert_eq!(
        queries(&limited.plan()),
        [by_region(r#""limit":10,"#, LARGEST)]
    );
    let by_name = r#","order":[{"by":{"place":"by"},"direction":"ascending"}]"#;
    let region = r#"{"direction":"asc","nulls":"last","output":"REGION"}"#;
    let found = queries(&chart("bar", BY_REGION, by_name).plan());
    assert_eq!(found, [by_region(r#""limit":12,"#, region)]);
}

#[test]
fn con_8_13_the_reader_changes_the_order_the_level_and_the_type() {
    let mut line = chart("line", BY_MONTH, "");
    line.view = r#","panels":{"p1":{"date_level":"quarter","order":{"by":{"place":"value","position":0},"direction":"ascending"}}}"#.to_owned();
    let expected = extended(
        r#""dimensions":["SALES.DAY"],"metrics":["NET"]"#,
        &format!(
            r#"{IN_QUARTER}"order_by":[{{"direction":"asc","nulls":"last","output":"NET"}},{{"direction":"asc","nulls":"last","output":"DAY"}}],"time_grains":[{{"dimension":"SALES.DAY","grain":"quarter"}}],"#
        ),
    );
    assert_eq!(queries(&line.plan()), [expected]);
    let mut bar = chart("bar", BY_REGION, "");
    bar.view = r#","panels":{"p1":{"type":"pie"}}"#.to_owned();
    assert_eq!(bar.plan().queries.len(), 2);
    bar.view = r#","panels":{"p1":{"type":"funnel"}}"#.to_owned();
    assert_eq!(bar.refused(), Failure::new(ErrorCode::VIEW_PART_INVALID));
}

#[test]
fn cht_4_7_a_chart_of_parts_asks_their_whole() {
    let whole = extended(r#""metrics":["NET"]"#, IN_QUARTER);
    let pie = queries(&chart("pie", BY_REGION, "").plan());
    assert_eq!(pie, [by_region("", LARGEST), whole.clone()]);
    let bar = chart("bar", BY_REGION, r#","parts_of_whole":true"#).plan();
    assert_eq!(queries(&bar), [by_region(r#""limit":12,"#, LARGEST), whole]);
    let split = format!(r#"{BY_REGION},"split_by":[{{"field":{{"reference":"SALES.CHANNEL"}}}}]"#);
    let bar = chart("bar", &split, r#","parts_of_whole":true"#).plan();
    let (parts, _) = answered(&bar, 0);
    let expected = [
        "values 0: REGION=by/0, CHANNEL=split_by/0, NET=value/0",
        "totals 1: REGION_1=by/0, NET_1=value/0",
    ];
    assert_eq!(told(parts), expected);
}

#[test]
fn cht_4_8_the_marks_of_a_line_are_compared_with_those_of_their_period_moved() {
    let plan = chart(
        "line",
        BY_MONTH,
        r#","comparisons":[{"id":"c1","kind":"same_period_last_year"}]"#,
    )
    .plan();
    let of = |from: &str, to: &str| {
        extended(
            r#""dimensions":["SALES.DAY"],"metrics":["NET"]"#,
            &format!(
                r#""date_range":{{"dimension":"SALES.DAY","from":"{from}","to":"{to}"}},"order_by":[{{"direction":"asc","nulls":"last","output":"DAY"}}],"time_grains":[{{"dimension":"SALES.DAY","grain":"month"}}],"#
            ),
        )
    };
    let expected = [
        of("2026-01-01", "2026-03-31"),
        of("2025-01-01", "2025-03-31"),
    ];
    assert_eq!(queries(&plan), expected);
    let (_, calculations) = answered(&plan, 0);
    let Some(CalculationBase::OfPart { pairing, .. }) = calculations[0].base() else {
        panic!("a base in the part");
    };
    assert!(pairing.members.is_empty());
    let periods = pairing.periods.as_ref().unwrap();
    assert_eq!((periods.output.as_str(), periods.shift.count), ("DAY", -1));
    assert_eq!(periods.zone.as_str(), "Europe/Madrid");
}

#[test]
fn cht_4_9_reference_values_are_a_line_or_a_mark_for_each_category() {
    let references = r#","reference_values":[{"id":"r1","metric":{"reference":"COST"}},{"id":"r2","metric":{"reference":"ORDERS"},"per_category":true},{"id":"r3","constant":{"value":"7","for":{"reference":"NET"},"unit":"EUR"}}],"calculations":[{"id":"k1","kind":"percent_of","of":{"place":"value"},"against":{"id":"r3"},"label":"Of seven"},{"id":"k2","kind":"difference","of":{"place":"value"},"against":{"id":"r2"}},{"id":"k3","kind":"difference","of":{"place":"value"},"against":{"id":"r1"}}]"#;
    let plan = chart("bar", BY_REGION, references).plan();
    let (parts, calculations) = answered(&plan, 0);
    let expected = [
        "values 0: REGION=by/0, NET=value/0",
        "reference 1: COST=reference_values/0",
        "reference 2: REGION_1=by/0, ORDERS=reference_values/1",
    ];
    assert_eq!(told(parts), expected);
    assert_eq!(
        query_at(&plan, 1),
        extended(r#""metrics":["COST"]"#, IN_QUARTER)
    );
    // Orders have another unit, and one line for all the bars is nobody's base.
    assert_eq!(
        calculated(calculations),
        ["k1_percentage_of = percentage_of(NET)"]
    );
    assert_eq!(calculations[0].label, "Of seven");
}

#[test]
fn cht_4_8_kpi_1_5_a_chart_is_compared_with_a_constant_without_another_query() {
    let target = |unit: &str| {
        let comparisons = format!(
            r#","comparisons":[{{"id":"c1","kind":"target","constant":{{"value":"5","for":{{"reference":"NET"}},"unit":"{unit}"}}}}]"#
        );
        let plan = chart("bar", BY_REGION, &comparisons).plan();
        assert_eq!(plan.queries.len(), 1);
        calculated(answered(&plan, 0).1)
    };
    let expected = [
        "c1_difference = difference(NET)",
        "c1_percentage_difference = percentage_difference(NET)",
        "c1_percentage_of = percentage_of(NET)",
    ];
    assert_eq!(target("EUR"), expected);
    assert!(target("USD").is_empty());
}

#[test]
fn con_10_11_the_author_calculates_between_items_and_comparisons() {
    let rest = r#","comparisons":[{"id":"c1","kind":"metric","metric":{"reference":"COST"}}],"calculations":[{"id":"k1","kind":"percent_difference","of":{"place":"value","position":0},"against":{"id":"c1"}},{"id":"k2","kind":"difference","of":{"place":"value"},"against":{"place":"value","position":1}},{"id":"k3","kind":"difference","of":{"id":"c1"},"against":{"place":"value"}},{"id":"k4","kind":"percent_difference","of":{"place":"value","position":2},"against":{"place":"value","position":2}}]"#;
    let data = format!(
        r#"{{"places":{{"value":[{{"metric":{{"reference":"NET"}}}},{{"metric":{{"reference":"COST"}}}},{{"metric":{{"reference":"MARGIN"}}}}]{BY_REGION}}},{QUARTER}{rest}}}"#
    );
    let plan = call(&[("p1", "bar", &data)]).plan();
    let (_, calculations) = answered(&plan, 0);
    let of_author: Vec<String> = calculated(calculations)
        .into_iter()
        .filter(|written| written.starts_with('k'))
        .collect();
    // Cost is there twice, so each has a name of its own.
    let expected = [
        "k1_percentage_difference = percentage_difference(NET, ceyx_column_5)",
        "k2_difference = difference(NET, ceyx_column_3)",
        // KPI-1.4: the change of a percentage.
        "k4_difference = difference(MARGIN, MARGIN)",
    ];
    assert_eq!(of_author, expected);
    assert_eq!(plan.queries.len(), 1);
}

#[test]
fn con_10_10_a_rank_is_only_over_a_complete_list() {
    let rank = r#""calculations":[{"id":"k1","kind":"rank","of":{"place":"values"},"smallest_first":true,"within_parent":true}]"#;
    let table = |rest: &str| {
        let data = format!(
            r#"{{"places":{{"columns":[{{"field":{{"reference":"STORES.REGION"}}}},{{"field":{{"reference":"STORES.NAME"}}}}],"values":[{{"metric":{{"reference":"NET"}}}}]}},{rank}{rest}}}"#
        );
        call(&[("p1", "table", &data)]).plan()
    };
    let whole = table("");
    let (_, calculations) = answered(&whole, 0);
    let expected = Calculation::Rank {
        smallest_first: true,
        within: vec!["REGION".to_owned()],
    };
    assert_eq!(calculations[0].calculation, expected);
    let cut = table(r#","limit":{"count":10}"#);
    assert!(answered(&cut, 0).1.is_empty());
}

#[test]
fn con_10_2_con_10_14_only_a_small_answer_by_construction_is_asked_in_json() {
    let format = |call: super::Call| format_at(&call.plan(), 0);
    let json = ResultFormat::Json;
    let arrow = ResultFormat::Arrow;
    assert_eq!(format(chart("bar", BY_REGION, "")), json);
    assert_eq!(format(chart("line", BY_MONTH, "")), json);
    // A pie has as many rows as members, and a line of days for 10 years 3 652.
    assert_eq!(format(chart("pie", BY_REGION, "")), arrow);
    let mut days = chart("line", &BY_MONTH.replace("month", "day"), "");
    assert_eq!(format(days.clone()), json);
    days.panels = days.panels.replace("2026-01-01", "2016-01-01");
    assert_eq!(format(days), arrow);
    let table = |limit: usize| {
        let data = format!(
            r#"{{"places":{{"columns":[{{"field":{{"reference":"STORES.REGION"}}}}]}},"limit":{{"count":{limit}}}}}"#
        );
        call(&[("p1", "table", &data)])
    };
    assert_eq!(format(table(1_999)), json);
    assert_eq!(format(table(2_000)), arrow);
}

#[test]
fn con_9_3_the_same_query_of_two_panels_is_asked_once_and_in_json_when_one_needs_it() {
    let table = format!(
        r#"{{"places":{{"columns":[{{"field":{{"reference":"SALES.DAY"}},"date_level":"month"}}],"values":[{{"metric":{{"reference":"NET"}}}}]}},"order":[{{"by":{{"place":"columns"}},"direction":"ascending"}}],{QUARTER}}}"#
    );
    let line = format!(
        r#"{{"places":{{"value":[{{"metric":{{"reference":"NET"}}}}]{BY_MONTH}}},{QUARTER}}}"#
    );
    let alone = call(&[("p1", "table", &table)]).plan();
    assert_eq!(format_at(&alone, 0), ResultFormat::Arrow);
    let both = call(&[("p1", "table", &table), ("p2", "line", &line)]).plan();
    assert_eq!(both.queries.len(), 1);
    assert_eq!(format_at(&both, 0), ResultFormat::Json);
}

#[test]
fn con_10_7_two_fields_of_one_name_have_their_own_and_a_date_time_has_a_level() {
    let data = r#"{"places":{"columns":[{"field":{"reference":"STORES.NAME"}},{"field":{"reference":"PRODUCTS.NAME"}},{"field":{"reference":"SALES.PAID_AT"}}]},"order":[{"by":{"place":"columns","position":1},"direction":"descending"}],"paths":[{"from":"SALES","to":"STORES","path":"sale_store"}]}"#;
    let plan = call(&[("p1", "table", data)]).plan();
    let expected = extended(
        r#""dimensions":[{"alias":"ceyx_column_1","field":"STORES.NAME"},{"alias":"ceyx_column_2","field":"PRODUCTS.NAME"},"SALES.PAID_AT"]"#,
        r#""order_by":[{"direction":"desc","nulls":"last","output":"ceyx_column_2"},{"direction":"asc","nulls":"last","output":"ceyx_column_1"},{"direction":"asc","nulls":"last","output":"PAID_AT"}],"paths":[{"from":"SALES","relationships":["sale_store"],"to":"STORES"}],"time_grains":[{"dimension":"SALES.PAID_AT","grain":"day"}],"#,
    );
    assert_eq!(queries(&plan), [expected]);
    let (parts, _) = answered(&plan, 0);
    let labels: Vec<&str> = parts[0]
        .columns
        .iter()
        .map(|column| column.label.as_str())
        .collect();
    assert_eq!(labels, ["Store", "Product", "Paid at"]);
}

#[test]
fn con_9_2_con_9_9_a_type_or_a_part_not_planned_is_refused() {
    let invalid = Failure::new(ErrorCode::VIEW_PART_INVALID);
    for kind in ["scatter", "heatmap", "pivot", "map", "text"] {
        let mut call = call(&[("p1", "kpi", "{}")]);
        let data = if kind == "text" {
            r#""blocks":[]"#
        } else {
            r#""data":{"places":{}}"#
        };
        call.panels = call.panels.replace(
            r#""type":"kpi","data":{}"#,
            &format!(r#""type":"{kind}",{data}"#),
        );
        assert_eq!(call.refused(), invalid, "{kind}");
    }
    let mut call = chart("bar", BY_REGION, "");
    let path = r#"[{"field":{"reference":"STORES.REGION"},"member":"North"}]"#;
    for (part, params) in [
        ("totals", r#"{"of":"grand"}"#.to_owned()),
        ("headers", r#"{"axis":"rows"}"#.to_owned()),
        (
            "block",
            r#"{"rows":{"count":1},"columns":{"count":1}}"#.to_owned(),
        ),
        ("level", format!(r#"{{"path":{path}}}"#)),
        ("count", format!(r#"{{"path":{path}}}"#)),
        ("detail_window", format!(r#"{{"mark":{path}}}"#)),
    ] {
        call.asks =
            format!(r#"{{"ask":"a","part":"{part}","panel":"p1","sequence":0,"params":{params}}}"#);
        assert_eq!(call.refused(), invalid, "{part}");
    }
    call.asks = values("p9");
    assert_eq!(
        call.refused(),
        Failure::new(ErrorCode::VIEW_PANEL_NOT_FOUND)
    );
}

#[test]
fn con_10_12_the_rows_of_then_are_matched_by_every_field() {
    let mut call = chart("bar", BY_REGION, "");
    call.has_then = true;
    let plan = call.plan();
    let (parts, calculations) = answered(&plan, 0);
    assert_eq!(told(parts)[1], "then 1: REGION=by/0, NET=value/0");
    let Some(CalculationBase::OfPart { pairing, .. }) = calculations[0].base() else {
        panic!("a base in the part");
    };
    assert_eq!(pairing.members, ["REGION"]);
    assert_eq!(pairing.periods, None);
}
