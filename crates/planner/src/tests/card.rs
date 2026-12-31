//! The queries of a KPI card (KPI-1.25, CON-10.19).

use ceyx_accipiter_client::ResultFormat;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{Instant, PanelResultReceiptRole as Role};

use super::{answered, calculated, call, extended, format_at, queries, query_at, told};
use crate::{AskPlan, Calculation, CalculationBase};

/// The range of dates of these cards.
const JUNE: &str =
    r#""date_range":{"field":{"reference":"SALES.DAY"},"from":"2026-06-01","to":"2026-06-30"}"#;

/// A card of net sales in June with `rest` in its data and `places` in its places.
fn card(places: &str, rest: &str) -> super::Call {
    let data = format!(
        r#"{{"places":{{"value":[{{"metric":{{"reference":"NET"}}}}]{places}}},{JUNE}{rest}}}"#
    );
    call(&[("p1", "kpi", &data)])
}

/// The query of `metric` in the days `from` to `to`.
fn in_days(metric: &str, from: &str, to: &str) -> String {
    let range = format!(r#""date_range":{{"dimension":"SALES.DAY","from":"{from}","to":"{to}"}},"#);
    extended(&format!(r#""metrics":["{metric}"]"#), &range)
}

#[test]
fn kpi_1_1_kpi_1_25_test_case_1_a_card_asks_one_query_for_each_figure() {
    let plan = card(
        r#","trend_by":[{"field":{"reference":"SALES.DAY"},"date_level":"month"}]"#,
        r#","comparisons":[{"id":"c1","kind":"previous_period"},{"id":"c2","kind":"target","metric":{"reference":"COST"}},{"id":"c3","kind":"same_period_last_year"}]"#,
    )
    .plan();
    let trend = extended(
        r#""dimensions":["SALES.DAY"],"metrics":["NET"]"#,
        r#""date_range":{"dimension":"SALES.DAY","from":"2025-07-01","to":"2026-06-30"},"order_by":[{"direction":"asc","nulls":"last","output":"DAY"}],"time_grains":[{"dimension":"SALES.DAY","grain":"month"}],"#,
    );
    let expected = [
        in_days("NET", "2026-06-01", "2026-06-30"),
        in_days("NET", "2026-05-01", "2026-05-31"),
        in_days("NET", "2025-06-01", "2025-06-30"),
        in_days("COST", "2026-06-01", "2026-06-30"),
        trend,
    ];
    assert_eq!(queries(&plan), expected);
}

#[test]
fn con_10_19_the_parts_of_a_card_are_in_order_and_no_two_columns_have_one_name() {
    let plan = card(
        r#","trend_by":[{"field":{"reference":"SALES.DAY"},"date_level":"month"}],"secondary":[{"metric":{"reference":"COST"}},{"metric":{"reference":"NET"}}],"ranking_by":[{"field":{"reference":"STORES.REGION"}}]"#,
        r#","comparisons":[{"id":"c1","kind":"target","metric":{"reference":"COST"}},{"id":"c2","kind":"metric","metric":{"reference":"ORDERS"}}]"#,
    )
    .plan();
    let (parts, _) = answered(&plan, 0);
    let expected = [
        "values 0: NET=value/0",
        "comparison 1: ORDERS=comparisons/1",
        "reference 2: COST=comparisons/0",
        "trend 3: DAY=trend_by/0, NET_1=value/0",
        // The same queries as the target and the value: nothing more is asked.
        "secondary 2: COST_1=secondary/0",
        "secondary 0: NET_2=secondary/1",
        "ranking 4: REGION=ranking_by/0, NET_3=value/0",
    ];
    assert_eq!(told(parts), expected);
    assert_eq!(plan.queries.len(), 5);
    assert!((0..5).all(|at| format_at(&plan, at) == ResultFormat::Json));
    let ranking = extended(
        r#""dimensions":["STORES.REGION"],"metrics":["NET"]"#,
        r#""date_range":{"dimension":"SALES.DAY","from":"2026-06-01","to":"2026-06-30"},"limit":3,"order_by":[{"direction":"desc","nulls":"last","output":"NET"},{"direction":"asc","nulls":"last","output":"REGION"}],"#,
    );
    assert_eq!(query_at(&plan, 4), ranking);
}

#[test]
fn kpi_1_25_three_comparisons_and_three_secondary_values_give_no_more_queries_than_figures() {
    let plan = card(
        r#","secondary":[{"metric":{"reference":"COST"}},{"metric":{"reference":"ORDERS"}},{"metric":{"reference":"MARGIN"}}]"#,
        r#","comparisons":[{"id":"c1","kind":"previous_period"},{"id":"c2","kind":"same_period_last_year"},{"id":"c3","kind":"target","constant":{"value":"5","for":{"reference":"NET"},"unit":"EUR"}}]"#,
    )
    .plan();
    // The value, two comparisons and three secondary values: a constant is not asked.
    assert_eq!(plan.queries.len(), 6);
}

#[test]
fn kpi_1_25_a_metric_of_another_period_travels_in_the_query_of_the_value() {
    let comparisons = r#","comparisons":[{"id":"c1","kind":"previous_period","context_metric":{"reference":"NET_TO_DATE"}}]"#;
    let plan = card("", comparisons).plan();
    let value = extended(
        r#""dimensions":["SALES.DAY"],"metrics":["NET","NET_TO_DATE"]"#,
        r#""date_range":{"dimension":"SALES.DAY","from":"2026-06-01","to":"2026-06-30"},"time_grains":[{"dimension":"SALES.DAY","grain":"month"}],"#,
    );
    assert_eq!(queries(&plan), [value]);
    let (parts, calculations) = answered(&plan, 0);
    let columns = "values 0: DAY=date_range/0, NET=value/0, NET_TO_DATE=comparisons/0";
    assert_eq!(told(parts), [columns]);
    let expected = [
        "c1_difference = difference(NET, NET_TO_DATE)",
        "c1_percentage_difference = percentage_difference(NET, NET_TO_DATE)",
    ];
    assert_eq!(calculated(calculations), expected);
    // Its periods are the author's: nothing has to have ended (KPI-1.2).
    assert!(calculations.iter().all(|asked| asked.not_after.is_none()));
}

#[test]
fn cht_4_8_a_comparison_without_a_range_is_not_asked_and_the_value_is() {
    let data = |comparison: &str| {
        format!(
            r#"{{"places":{{"value":[{{"metric":{{"reference":"NET"}}}}]}},"comparisons":[{{"id":"c1","kind":"target","metric":{{"reference":"COST"}}}},{comparison}]}}"#
        )
    };
    for comparison in [
        r#"{"id":"c2","kind":"previous_period"}"#,
        r#"{"id":"c2","kind":"previous_period","context_metric":{"reference":"NET_TO_DATE"}}"#,
    ] {
        let plan = call(&[("p1", "kpi", &data(comparison))]).plan();
        let AskPlan::Answered {
            parts, not_asked, ..
        } = &plan.asks[0]
        else {
            panic!("an answer");
        };
        assert_eq!(told(parts).len(), 2);
        let [missing] = not_asked.as_slice() else {
            panic!("one part: {not_asked:?}");
        };
        assert_eq!(missing.role, Role::Comparison);
        assert_eq!(missing.item.position.get(), 1);
        let no_range = Failure::new(ErrorCode::CHT_COMPARISON_NO_RANGE);
        assert_eq!(missing.failure, no_range);
    }
}

#[test]
fn kpi_1_4_the_change_of_a_percentage_is_a_difference_and_never_a_percentage_of_it() {
    let of = |metric: &str| {
        let data = format!(
            r#"{{"places":{{"value":[{{"metric":{{"reference":"{metric}"}}}}]}},{JUNE},"comparisons":[{{"id":"c1","kind":"previous_period"}}]}}"#
        );
        let plan = call(&[("p1", "kpi", &data)]).plan();
        calculated(answered(&plan, 0).1)
    };
    assert_eq!(
        of("MARGIN"),
        ["c1_difference = difference(MARGIN, MARGIN_1)"]
    );
    let change = [
        "c1_difference = difference(NET, NET_1)",
        "c1_percentage_difference = percentage_difference(NET, NET_1)",
    ];
    assert_eq!(of("NET"), change);
    // CON-10.6: nothing is calculated with a float.
    assert!(of("RATE").is_empty());
}

#[test]
fn kpi_1_5_test_case_8_nothing_is_calculated_with_another_unit() {
    let of = |target: &str| {
        let rest = format!(r#","comparisons":[{{"id":"c1","kind":"target",{target}}}]"#);
        let plan = card("", &rest).plan();
        answered(&plan, 0).1.to_vec()
    };
    let constant = |unit: &str| {
        of(&format!(
            r#""constant":{{"value":"1250.00","for":{{"reference":"NET"}}{unit}}}"#
        ))
    };
    let typed = constant(r#","unit":"EUR""#);
    let expected = [
        "c1_difference = difference(NET)",
        "c1_percentage_difference = percentage_difference(NET)",
        "c1_percentage_of = percentage_of(NET)",
    ];
    assert_eq!(calculated(&typed), expected);
    let Calculation::PercentageOf(CalculationBase::Constant(value)) = &typed[2].calculation else {
        panic!("a constant");
    };
    assert_eq!(value.as_str(), "1250.00");
    assert!(constant(r#","unit":"USD""#).is_empty());
    assert!(constant("").is_empty());
    assert!(of(r#""metric":{"reference":"DOLLARS"}"#).is_empty());
    assert_eq!(of(r#""metric":{"reference":"COST"}"#).len(), 3);
}

#[test]
fn kpi_1_2_cht_4_8_a_comparison_with_another_period_waits_for_the_end_of_its_own() {
    let rest = r#","comparisons":[{"id":"c1","kind":"previous_period"},{"id":"c2","kind":"metric","metric":{"reference":"COST"}}]"#;
    let plan = card("", rest).plan();
    let (_, calculations) = answered(&plan, 0);
    let ends = |id: &str| {
        let of_comparison = calculations
            .iter()
            .filter(|asked| asked.name.starts_with(id));
        let ends = of_comparison.map(|asked| asked.not_after.as_ref().map(Instant::as_str));
        ends.collect::<Vec<_>>()
    };
    // July starts in Madrid two hours before it does in UTC.
    assert_eq!(ends("c1"), [Some("2026-06-30T22:00:00.000Z"); 2]);
    assert_eq!(ends("c2"), [None; 2]);
}

#[test]
fn con_10_19_a_card_repeated_per_member_brings_the_row_of_each_member() {
    let plan = card(
        r#","repeat_by":[{"field":{"reference":"STORES.REGION"}}]"#,
        r#","comparisons":[{"id":"c1","kind":"previous_period"}]"#,
    )
    .plan();
    let of = |days: &str, limit: &str, order: &str| {
        extended(
            r#""dimensions":["STORES.REGION"],"metrics":["NET"]"#,
            &format!(
                r#""date_range":{{"dimension":"SALES.DAY",{days}}},"limit":{limit},"order_by":[{order}{{"direction":"asc","nulls":"last","output":"REGION"}}],"#
            ),
        )
    };
    let largest = r#"{"direction":"desc","nulls":"last","output":"NET"},"#;
    let expected = [
        of(r#""from":"2026-06-01","to":"2026-06-30""#, "12", largest),
        of(r#""from":"2026-05-01","to":"2026-05-31""#, "1001", ""),
    ];
    assert_eq!(queries(&plan), expected);
    let (parts, calculations) = answered(&plan, 0);
    assert_eq!(
        (parts[0].most_rows, parts[1].most_rows),
        (None, Some(1_000))
    );
    let Some(CalculationBase::OfPart { part, pairing, .. }) = calculations[0].base() else {
        panic!("a base in the part");
    };
    assert_eq!(part.0, 1);
    assert_eq!(pairing.members, ["REGION"]);
    assert_eq!(pairing.periods, None);
}

#[test]
fn con_10_19_a_grid_has_one_query_and_each_metric_is_compared_with_its_own_column() {
    let data = format!(
        r#"{{"places":{{"value":[{{"metric":{{"reference":"NET"}}}},{{"metric":{{"reference":"ORDERS"}}}}]}},{JUNE},"comparisons":[{{"id":"c1","kind":"previous_period","show":["percent_of"]}}]}}"#
    );
    let plan = call(&[("p1", "kpi", &data)]).plan();
    assert_eq!(plan.queries.len(), 2);
    let (parts, calculations) = answered(&plan, 0);
    let expected = [
        "values 0: NET=value/0, ORDERS=value/1",
        "comparison 1: NET_1=comparisons/0, ORDERS_1=comparisons/0",
    ];
    assert_eq!(told(parts), expected);
    let expected = [
        "c1_difference = difference(NET, NET_1)",
        "c1_percentage_difference = percentage_difference(NET, NET_1)",
        "c1_percentage_of = percentage_of(NET, NET_1)",
        "c1_difference_1 = difference(ORDERS, ORDERS_1)",
        "c1_percentage_difference_1 = percentage_difference(ORDERS, ORDERS_1)",
        "c1_percentage_of_1 = percentage_of(ORDERS, ORDERS_1)",
    ];
    assert_eq!(calculated(calculations), expected);
}

#[test]
fn con_10_12_with_another_moment_the_value_is_asked_in_its_session_too() {
    let mut call = card(r#","secondary":[{"metric":{"reference":"COST"}}]"#, "");
    call.has_then = true;
    let plan = call.plan();
    let of_then: Vec<bool> = plan.queries.iter().map(|query| query.of_then).collect();
    assert_eq!(of_then, [false, false, true]);
    // The days are those of the session of now (CON-10.12).
    assert_eq!(query_at(&plan, 0), query_at(&plan, 2));
    let (parts, calculations) = answered(&plan, 0);
    assert_eq!(told(parts)[2], "then 2: NET=value/0");
    let expected = [
        "then_difference = difference(NET, NET)",
        "then_percentage_difference = percentage_difference(NET, NET)",
    ];
    assert_eq!(calculated(calculations), expected);
}

#[test]
fn con_9_9_a_card_without_a_value_has_no_part_to_ask() {
    let invalid = Failure::new(ErrorCode::VIEW_PART_INVALID);
    for data in [
        r#"{"places":{}}"#,
        r#"{"places":{"value":[{"empty":{"accepts":"metric"}}]}}"#,
        r#"{"places":{"value":[{"metric":{"reference":"HIDDEN"}}]}}"#,
        r#"{"places":{"value":[{"metric":{"reference":"NET"}}],"secondary":[{"metric":{"reference":"HIDDEN"}}]}}"#,
        r#"{"places":{"value":[{"metric":{"reference":"NET"}}]},"comparisons":[{"id":"c1","kind":"metric","metric":{"reference":"HIDDEN"}}]}"#,
        r#"{"places":{"value":[{"metric":{"reference":"NET"}}],"trend_by":[{"field":{"reference":"STORES.REGION"}}]}}"#,
    ] {
        assert_eq!(call(&[("p1", "kpi", data)]).refused(), invalid, "{data}");
    }
}
