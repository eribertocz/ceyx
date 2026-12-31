//! Which queries go first, and which panels are there (CON-9.3, CON-9.6, CON-2.7).

use ceyx_contracts::error::{ErrorCode, Failure};

use super::{Call, call, queries, values};
use crate::AskPlan;

/// The data of a card of the metric `metric`.
fn of(metric: &str) -> String {
    format!(r#"{{"places":{{"value":[{{"metric":{{"reference":"{metric}"}}}}]}}}}"#)
}

/// A call with four cards, `pa` to `pd`, of four metrics.
fn four() -> Call {
    let data = ["NET", "COST", "ORDERS", "MARGIN"].map(of);
    let panels = ["pa", "pb", "pc", "pd"];
    let panels: Vec<(&str, &str, &str)> = panels
        .iter()
        .zip(&data)
        .map(|(id, data)| (*id, "kpi", data.as_str()))
        .collect();
    call(&panels)
}

/// A placement of `panel` at `row` and `column`, with `rest`.
fn placement(panel: &str, row: u32, column: u32, rest: &str) -> String {
    format!(r#"{{"panel":"{panel}","column":{column},"columns":1,"row":{row},"rows":1{rest}}}"#)
}

/// The metrics `call` asks for, in the order of its queries.
fn asked(call: &Call) -> Vec<String> {
    let metric = |query: &String| {
        let rest = query.strip_prefix(r#"{"metrics":[""#).unwrap();
        rest.strip_suffix(r#""]}"#).unwrap().to_owned()
    };
    queries(&call.plan()).iter().map(metric).collect()
}

#[test]
fn con_9_3_the_queries_go_in_reading_order_and_what_is_prefetched_goes_last() {
    let mut call = four();
    let placed = [("pa", 9, 1), ("pb", 1, 13), ("pc", 1, 1), ("pd", 10, 1)];
    let placed = placed.map(|(panel, row, column)| placement(panel, row, column, ""));
    call.placements = placed.join(",");
    assert_eq!(asked(&call), ["ORDERS", "COST", "NET", "MARGIN"]);
    let prefetched = values("pc").replace('}', r#","prefetch":true}"#);
    call.asks = [prefetched, values("pd"), values("pa")].join(",");
    assert_eq!(asked(&call), ["NET", "MARGIN", "ORDERS"]);
    // Each plan is in the place of its ask all the same.
    let plan = call.plan();
    let of_ask = plan.asks.iter().map(|ask| match ask {
        AskPlan::Answered { parts, .. } => parts[0].query.0,
        other => panic!("{other:?}"),
    });
    assert_eq!(of_ask.collect::<Vec<_>>(), [2, 1, 0]);
}

#[test]
fn con_9_3_two_panels_that_need_the_same_query_give_one() {
    let net = of("NET");
    let plan = call(&[("pa", "kpi", &net), ("pb", "kpi", &net)]).plan();
    assert_eq!(plan.queries.len(), 1);
    assert_eq!(plan.asks[0], plan.asks[1]);
}

#[test]
fn con_9_4_the_plan_does_not_depend_on_the_sequence_of_an_ask() {
    let call = four();
    let mut later = call.clone();
    later.asks = later.asks.replace(r#""sequence":0"#, r#""sequence":41"#);
    assert_eq!(later.plan(), call.plan());
}

#[test]
fn con_9_6_con_9_8_a_panel_hidden_by_a_condition_is_not_found_on_that_screen_or_state() {
    let not_found = Failure::new(ErrorCode::VIEW_PANEL_NOT_FOUND);
    let is_shown = |call: &Call| match &call.plan().asks[0] {
        AskPlan::Answered { .. } => true,
        AskPlan::Refused(failure) => {
            assert_eq!(*failure, not_found);
            false
        }
        AskPlan::WaitingForFilter(_) => panic!("nothing is required"),
    };
    let net = of("NET");
    let filters = r#","filters":[{"id":"f1","fields":[{"reference":"STORES.REGION"}],"control":"list","scope":{"level":"dashboard"}}],"choices":[{"id":"k1","label":"K","kind":"date_level","options":[{"date_level":"day"},{"date_level":"month"}],"default":1}]"#;
    let shown = |test: &str, screen: &'static str, view: &str| {
        let mut call = call(&[("p1", "kpi", &net)]);
        call.screen = screen;
        call.view = view.to_owned();
        call.definition = filters.to_owned();
        call.placements = placement("p1", 1, 1, &format!(r#","visible_when":[{test}]"#));
        let direct = is_shown(&call);
        // The same inside a container.
        let inside = call.placements.clone();
        call.panels = format!(
            r#"{},{{"contract":"ceyx.panel","contract_version":"1.0.0","id":"box","type":"container_plain","placements":[{inside}]}}"#,
            call.panels
        );
        call.placements = placement("box", 1, 1, "");
        assert_eq!(is_shown(&call), direct, "{test} {screen}");
        direct
    };
    let one = r#","filters":{"f1":{"form":"values","values":["x"]}}"#;
    let two = r#","filters":{"f1":{"form":"values","values":["x","y"]}}"#;
    let except = r#","filters":{"f1":{"form":"all_except","values":["x"]}}"#;
    let phone = r#"{"screen_is":"phone"}"#;
    assert!(shown(phone, "phone", ""));
    assert!(!shown(phone, "computer", ""));
    assert!(shown(r#"{"screen_is":"tablet"}"#, "tablet", ""));
    for (test, expected) in [
        ("filter_has_value", [false, true, true, true]),
        ("filter_has_no_value", [true, false, false, false]),
        ("filter_has_one_value", [false, true, false, false]),
    ] {
        let test = format!(r#"{{"{test}":"f1"}}"#);
        let found = ["", one, two, except].map(|view| shown(&test, "computer", view));
        assert_eq!(found, expected, "{test}");
    }
    let choice = |option: u32| format!(r#"{{"choice_is":{{"choice":"k1","option":{option}}}}}"#);
    assert!(shown(&choice(1), "computer", ""));
    assert!(!shown(&choice(0), "computer", ""));
    assert!(shown(&choice(0), "computer", r#","choices":{"k1":0}"#));
    assert!(!shown(&[phone, &choice(1)].join(","), "computer", ""));
}

#[test]
fn con_2_17_the_option_taken_in_a_choice_is_what_the_panel_asks() {
    let by_day = r#"{"places":{"value":[{"metric":{"reference":"NET"}}],"by":[{"field":{"reference":"SALES.DAY"},"date_level":"day"}]}}"#;
    let mut call = call(&[("p1", "line", by_day)]);
    let choice = |id: &str, kind: &str, options: &str, target: &str| {
        format!(
            r#"{{"id":"{id}","label":"C","kind":"{kind}","options":[{options}],"default":0,"targets":[{{"panel":"p1"{target}}}]}}"#
        )
    };
    let choices = [
        choice(
            "k1",
            "metric",
            r#"{"item":{"reference":"NET"}},{"item":{"reference":"OLD","id":"m-cost"}}"#,
            r#","place":"value","position":0"#,
        ),
        choice(
            "k2",
            "date_level",
            r#"{"date_level":"day"},{"date_level":"year"}"#,
            r#","place":"by","position":0"#,
        ),
        choice(
            "k3",
            "panel_type",
            r#"{"panel_type":"line"},{"panel_type":"scatter"}"#,
            "",
        ),
    ];
    call.definition = format!(r#","choices":[{}]"#, choices.join(","));
    call.view = r#","choices":{"k1":1,"k2":1}"#.to_owned();
    let query = queries(&call.plan()).remove(0);
    // CON-3.2: by its identifier, whatever its name was.
    assert!(query.contains(r#""metrics":["COST"]"#), "{query}");
    assert!(query.contains(r#""grain":"year""#), "{query}");
    call.view = r#","choices":{"k3":1}"#.to_owned();
    assert_eq!(call.refused(), Failure::new(ErrorCode::VIEW_PART_INVALID));
}

#[test]
fn con_9_9_what_is_wrong_with_one_ask_never_stops_the_others() {
    let mut call = four();
    call.asks = [values("pa"), values("nobody"), values("pb")].join(",");
    let plan = call.plan();
    assert!(matches!(plan.asks[1], AskPlan::Refused(_)));
    assert_eq!(asked(&call), ["NET", "COST"]);
}

#[test]
fn con_9_7_a_session_in_no_zone_is_a_defect_and_asks_nothing() {
    let mut call = four();
    call.zone = "Europe/Nowhere";
    let plan = call.plan();
    assert!(plan.queries.is_empty());
    let defect = AskPlan::Refused(Failure::internal());
    assert_eq!(
        plan.asks,
        [defect.clone(), defect.clone(), defect.clone(), defect]
    );
}
