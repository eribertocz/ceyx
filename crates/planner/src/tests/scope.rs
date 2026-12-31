//! What filters a panel (DSH-2, SEL-2, CON-2.16, CON-3.18).

use ceyx_contracts::error::{ErrorCode, Failure};

use super::{Call, call, queries, values};
use crate::AskPlan;

/// The data of a card of net sales with `rest`.
fn net(rest: &str) -> String {
    format!(r#"{{"places":{{"value":[{{"metric":{{"reference":"NET"}}}}]}}{rest}}}"#)
}

/// A filter `id` on the fields `fields` with the scope `scope` and `rest`.
fn filter(id: &str, fields: &[&str], scope: &str, rest: &str) -> String {
    let fields: Vec<String> = fields
        .iter()
        .map(|field| format!(r#"{{"reference":"{field}"}}"#))
        .collect();
    format!(
        r#"{{"id":"{id}","fields":[{}],"control":"list","scope":{{{scope}}}{rest}}}"#,
        fields.join(",")
    )
}

/// The filters of `call` and the values of the view.
fn filtered(call: &mut Call, filters: &[String], view: &str) {
    call.definition = format!(r#","filters":[{}]"#, filters.join(","));
    call.view = format!(r#","filters":{{{view}}}"#);
}

/// The text of the condition Region = North.
const NORTH: &str = r#""\"STORES\".\"REGION\" IN ('North')""#;

/// The value North.
const IS_NORTH: &str = r#"{"form":"values","values":["North"]}"#;

#[test]
fn dsh_2_28_a_filter_reaches_the_panels_of_its_scope_and_no_other() {
    let panels = ["pa", "pb", "pc"].map(|id| (id, "kpi", net("")));
    let panels = panels
        .each_ref()
        .map(|(id, kind, data)| (*id, *kind, data.as_str()));
    let mut call = call(&panels);
    let tabs = r#","structure":[{"tab_group":{"id":"gg","name":"G","children":[{"tab_group":{"id":"g2","name":"I","children":[{"tab":"t1"}]}}],"own_tab":"t2"}},{"tab":"t3"}],"tabs":[{"id":"t1","name":"1","placements":[{"panel":"pa","column":1,"columns":1,"row":1,"rows":1}]},{"id":"t2","name":"2","placements":[{"panel":"pb","column":1,"columns":1,"row":1,"rows":1}]},{"id":"t3","name":"3","placements":[{"panel":"pc","column":1,"columns":1,"row":1,"rows":1}]}]"#;
    let reached = |call: &mut Call, scope: &str| {
        filtered(
            call,
            &[filter("f1", &["STORES.REGION"], scope, "")],
            &format!(r#""f1":{IS_NORTH}"#),
        );
        call.definition.push_str(tabs);
        let plan = call.plan();
        let is_filtered = |ask: &AskPlan| match ask {
            AskPlan::Answered { parts, .. } => queries(&plan)[parts[0].query.0].contains(NORTH),
            other => panic!("{other:?}"),
        };
        plan.asks.iter().map(is_filtered).collect::<Vec<_>>()
    };
    let cases = [
        (r#""level":"dashboard""#, [true, true, true]),
        (
            r#""level":"dashboard","remove":["pb"]"#,
            [true, false, true],
        ),
        (r#""level":"tab_group","target":"gg""#, [true, true, false]),
        (r#""level":"tab_group","target":"g2""#, [true, false, false]),
        (r#""level":"tab","target":"t3""#, [false, false, true]),
        (
            r#""level":"tab","target":"t3","add":["pa"]"#,
            [true, false, true],
        ),
        (r#""level":"panel","target":"pb""#, [false, true, false]),
    ];
    for (scope, expected) in cases {
        assert_eq!(reached(&mut call, scope), expected, "{scope}");
    }
}

#[test]
fn dsh_2_21_a_filter_applies_by_the_first_of_its_fields_that_the_data_has() {
    let of = |metric: &str, fields: &[&str]| {
        let data = net("").replace("NET", metric);
        let mut call = call(&[("p1", "kpi", &data)]);
        let filter = filter("f1", fields, r#""level":"dashboard""#, "");
        filtered(
            &mut call,
            &[filter],
            r#""f1":{"form":"values","values":["x"]}"#,
        );
        queries(&call.plan()).remove(0)
    };
    // Stock reaches only the stores.
    assert_eq!(of("STOCK", &["SALES.CHANNEL"]), r#"{"metrics":["STOCK"]}"#);
    let equivalent = of("STOCK", &["SALES.CHANNEL", "STORES.NAME"]);
    assert!(
        equivalent.contains(r#"\"STORES\".\"NAME\" IN ('x')"#),
        "{equivalent}"
    );
    let first = of("NET", &["SALES.CHANNEL", "STORES.NAME"]);
    assert!(
        first.contains(r#"\"SALES\".\"CHANNEL\" IN ('x')"#),
        "{first}"
    );
}

#[test]
fn con_10_4_dsh_2_16_a_required_filter_without_a_value_asks_nothing() {
    let data = net("");
    let mut call = call(&[("p1", "kpi", &data)]);
    let required = |id, field| {
        filter(
            id,
            &[field],
            r#""level":"dashboard""#,
            r#","required":true"#,
        )
    };
    let filters = [
        required("f1", "STORES.REGION"),
        required("f2", "SALES.CHANNEL"),
        required("f3", "GONE.FIELD"),
    ];
    let waiting = |call: &Call| {
        let mut plan = call.plan();
        match plan.asks.remove(0) {
            AskPlan::WaitingForFilter(ids) => {
                assert!(plan.queries.is_empty());
                ids.iter().map(|id| id.as_str().to_owned()).collect()
            }
            AskPlan::Answered { .. } => Vec::new(),
            refused @ AskPlan::Refused(_) => panic!("{refused:?}"),
        }
    };
    filtered(&mut call, &filters, r#""f1":{"form":"all"}"#);
    assert_eq!(waiting(&call), ["f1", "f2"]);
    filtered(&mut call, &filters, &format!(r#""f1":{IS_NORTH}"#));
    assert_eq!(waiting(&call), ["f2"]);
    let both = format!(r#""f1":{IS_NORTH},"f2":{{"form":"value","value":"web"}}"#);
    filtered(&mut call, &filters, &both);
    assert!(waiting(&call).is_empty());
}

#[test]
fn con_8_10_test_case_7_each_form_of_a_value_is_its_condition() {
    let data = net("");
    let of = |field: &str, value: &str| {
        let mut call = call(&[("p1", "kpi", &data)]);
        let filter = filter("f1", &[field], r#""level":"dashboard""#, "");
        filtered(&mut call, &[filter], &format!(r#""f1":{value}"#));
        queries(&call.plan()).remove(0)
    };
    assert_eq!(
        of("STORES.REGION", r#"{"form":"all"}"#),
        r#"{"metrics":["NET"]}"#
    );
    let price = |value: &str| {
        let query = of("SALES.PRICE", value);
        let text = query
            .strip_prefix(r#"{"filters":["\"SALES\".\"PRICE\" "#)
            .unwrap();
        text.strip_suffix(r#""],"metrics":["NET"]}"#)
            .unwrap()
            .to_owned()
    };
    assert_eq!(
        price(r#"{"form":"range","from":"1","to":"2"}"#),
        "BETWEEN 1 AND 2"
    );
    assert_eq!(price(r#"{"form":"at_least","from":"1"}"#), ">= 1");
    assert_eq!(price(r#"{"form":"at_most","to":"2"}"#), "<= 2");
    let except = of("STORES.REGION", r#"{"form":"all_except","values":["a"]}"#);
    assert!(
        except.contains("OR \\\"STORES\\\".\\\"REGION\\\" IS NULL)"),
        "{except}"
    );
    let gift = of("SALES.IS_GIFT", r#"{"form":"value","value":true}"#);
    assert!(gift.contains(r#"\"IS_GIFT\" = TRUE"#), "{gift}");
    // CON-3.18, case 10: whole days, in the zone of the query; Menura reads the instants.
    let paid = of(
        "SALES.PAID_AT",
        r#"{"form":"range","from":"2026-03-01","to":"2026-03-31"}"#,
    );
    let range =
        r#""date_range":{"dimension":"SALES.PAID_AT","from":"2026-03-01","to":"2026-03-31"}"#;
    assert!(paid.contains(range), "{paid}");
    let open = of("SALES.DAY", r#"{"form":"at_least","from":"2026-03-01"}"#);
    assert!(open.contains(r#"\"DAY\" >= DATE '2026-03-01'"#), "{open}");
}

#[test]
fn con_8_10_a_value_that_does_not_fit_its_field_is_refused() {
    let data = net("");
    let mut call = call(&[("p1", "kpi", &data)]);
    let filter = filter("f1", &["STORES.REGION"], r#""level":"dashboard""#, "");
    let relative = r#""f1":{"form":"relative","unit":"day","count":1,"include_current":true}"#;
    filtered(&mut call, &[filter], relative);
    assert_eq!(call.refused(), Failure::new(ErrorCode::CON_OPERATOR_TYPE));
}

#[test]
fn con_3_18_test_case_12_the_range_of_a_panel_takes_the_place_of_the_filter_on_its_field() {
    let data = net(
        r#","date_range":{"field":{"reference":"SALES.DAY"},"from":"2026-01-01","to":"2026-01-31"}"#,
    );
    let mut call = call(&[("p1", "kpi", &data)]);
    let dates = filter(
        "f1",
        &["SALES.DAY"],
        r#""level":"dashboard""#,
        r#","required":true"#,
    );
    let region = filter("f2", &["STORES.REGION"], r#""level":"dashboard""#, "");
    let own = r#""date_range":{"dimension":"SALES.DAY","from":"2026-01-01","to":"2026-01-31"}"#;
    let day = r#"{"form":"range","from":"2025-01-01","to":"2025-01-31"}"#;
    for view in [
        format!(r#""f1":{day},"f2":{IS_NORTH}"#),
        format!(r#""f2":{IS_NORTH}"#),
    ] {
        filtered(&mut call, &[dates.clone(), region.clone()], &view);
        let query = queries(&call.plan()).remove(0);
        assert!(query.contains(own) && query.contains(NORTH), "{query}");
        assert!(!query.contains("2025"), "{query}");
    }
}

#[test]
fn con_3_7_the_conditions_of_two_datasets_are_two_texts() {
    let data = net(
        r#","filters":[{"field":{"reference":"SALES.CHANNEL"},"operator":"is_empty"},{"field":{"reference":"STORES.REGION"},"operator":"is_empty"}]"#,
    );
    let query = queries(&call(&[("p1", "kpi", &data)]).plan()).remove(0);
    let first = r#"{"filters":["\"SALES\".\"CHANNEL\" IS NULL"],"metrics""#;
    assert!(query.starts_with(first), "{query}");
    let second = r#""data":{"filters":["\"STORES\".\"REGION\" IS NULL"],"namespace""#;
    assert!(query.contains(second), "{query}");
}

/// Two cards and a bar chart by region, with a selection of `mode` made in the chart, and `rest`
/// after the definition.
fn selected(selection: &str, rest: &str) -> Vec<String> {
    let net = net("");
    let by = r#"{"places":{"value":[{"metric":{"reference":"NET"}}],"by":[{"field":{"reference":"STORES.REGION"}}]}}"#;
    let mut call = call(&[("pa", "kpi", &net), ("pb", "bar", by), ("pc", "bar", by)]);
    call.view = format!(r#","selections":[{{"panel":"pb",{selection}}}]"#);
    call.definition = rest.to_owned();
    call.asks = [values("pa"), values("pc")].join(",");
    queries(&call.plan())
}

#[test]
fn sel_2_4_con_8_11_a_selection_filters_the_panels_that_are_not_divided_by_its_field() {
    let members = r#""kind":"members","mode":"filter","field":{"reference":"STORES.REGION"},"values":["North"]"#;
    let found = selected(members, "");
    assert!(found[0].contains(NORTH), "{found:?}");
    assert!(!found[1].contains("North"), "{found:?}");
    for mode in ["highlight", "compare\",\"group\":\"a"] {
        let other = members.replace("filter", mode);
        assert!(!selected(&other, "")[0].contains("North"), "{mode}");
    }
    let off = r#","interactions":{"cross_filter":[{"from":"pb","to":"pa","on":false}]}"#;
    assert!(!selected(members, off)[0].contains("North"));
    let except = members.replace("\"values\"", "\"all_except\"");
    assert!(
        selected(&except, "")[0].contains("NOT ("),
        "{:?}",
        selected(&except, "")
    );
}

#[test]
fn con_8_11_test_case_9_a_range_and_an_area_filter_the_others() {
    let range = r#""kind":"range","mode":"filter","field":{"reference":"SALES.DAY"},"from":"2026-01-01","to":"2026-01-31""#;
    let found = &selected(range, "")[0];
    assert!(
        found.contains("BETWEEN DATE '2026-01-01' AND DATE '2026-01-31'"),
        "{found}"
    );
    let area = r#""kind":"area","mode":"filter","fields":[{"field":{"reference":"SALES.PRICE"},"from":"1","to":"2"},{"field":{"reference":"SALES.DAY"},"from":"2026-01-01","to":"2026-01-31"}]"#;
    let found = &selected(area, "")[0];
    assert!(found.contains("\\\"PRICE\\\" BETWEEN 1 AND 2"), "{found}");
    assert!(found.contains("BETWEEN DATE"), "{found}");
}

#[test]
fn con_8_9_test_case_37_a_detail_tab_is_filtered_by_what_it_received() {
    let data = net("");
    let mut call = call(&[("p1", "kpi", &data)]);
    let received = format!(
        r#"{{"filters":[{{"field":{{"reference":"SALES.CHANNEL"}},"value":{{"form":"all"}}}},{{"field":{{"reference":"STORES.REGION"}},"value":{IS_NORTH}}}],"path":[{{"field":{{"reference":"SALES.CHANNEL"}},"member":"web"}},{{"field":{{"reference":"SALES.IS_GIFT"}},"member":true}}]}}"#
    );
    call.view = format!(r#","tab":{{"id":"t1","received":{received}}}"#);
    let query = queries(&call.plan()).remove(0);
    for text in [NORTH, r#"\"CHANNEL\" = 'web'"#, r#"\"IS_GIFT\" = TRUE"#] {
        assert!(query.contains(text), "{query}");
    }
    call.view = format!(r#","tab":{{"id":"t9","received":{received}}}"#);
    assert_eq!(queries(&call.plan()), [r#"{"metrics":["NET"]}"#]);
}
