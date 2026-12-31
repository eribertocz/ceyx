//! The values a filter offers (CON-9.14).

use ceyx_contracts::error::{ErrorCode, Failure};

use super::{Call, answered, call, extended, queries, told};
use crate::PlannedRequest;

/// A call that asks for the members of the filter `f1` with `params`, over `filters` and `view`.
fn members(filters: &str, view: &str, params: &str) -> Call {
    let mut call = call(&[]);
    call.definition = format!(r#","filters":[{filters}]"#);
    call.view = format!(r#","filters":{{{view}}}"#);
    call.asks = format!(
        r#"{{"ask":"a","part":"members","filter":"f1","sequence":0,"params":{{{params}}}}}"#
    );
    call
}

/// A filter `id` on `field` with `rest`.
fn filter(id: &str, field: &str, rest: &str) -> String {
    format!(
        r#"{{"id":"{id}","fields":[{{"reference":"{field}"}}],"control":"list","scope":{{"level":"dashboard"}}{rest}}}"#
    )
}

/// The value `x`.
const X: &str = r#"{"form":"values","values":["x"]}"#;

#[test]
fn con_9_14_a_list_is_the_values_of_its_field_narrowed_by_a_search() {
    let region = filter("f1", "STORES.REGION", "");
    let plan = members(&region, "", "").plan();
    assert_eq!(queries(&plan), [r#"{"field":"STORES.REGION"}"#]);
    assert!(matches!(plan.queries[0].request, PlannedRequest::Values(_)));
    let (parts, calculations) = answered(&plan, 0);
    assert_eq!(told(parts), ["members 0: REGION=members/0"]);
    assert_eq!(parts[0].columns[0].label, "Region");
    assert!(calculations.is_empty());
    let searched = members(&region, "", r#""search":"O'x""#).plan();
    let expected = r#"{"contains":"O'x","field":"STORES.REGION"}"#;
    assert_eq!(queries(&searched), [expected]);
    let empty = members(&region, "", r#""search":"""#).plan();
    assert_eq!(empty.queries, plan.queries);
}

#[test]
fn con_9_14_dsh_2_31_the_values_of_a_child_are_those_under_its_parents() {
    let parent = r#","parent":"f2""#;
    let filters = |second: &str, third: &str| {
        let chain = [
            filter("f1", "STORES.NAME", parent),
            filter("f2", second, r#","parent":"f3""#),
            filter("f3", third, ""),
        ];
        chain.join(",")
    };
    let view = format!(r#""f2":{X},"f3":{X}"#);
    let same = filters("STORES.REGION", "STORES.NAME");
    let plan = members(&same, &view, r#""with_data":true"#).plan();
    let expected = r#"{"field":"STORES.NAME","filter":"\"STORES\".\"REGION\" IN ('x') AND \"STORES\".\"NAME\" IN ('x')"}"#;
    // It says nothing of the data: every value of a child has some (DSH-2.10).
    assert_eq!(queries(&plan), [expected]);
    // One text reads one dataset: the values are then a query of their own.
    let two = filters("STORES.REGION", "SALES.CHANNEL");
    let plan = members(&two, &view, r#""search":"a""#).plan();
    let query = extended(
        r#""dimensions":["STORES.NAME"],"filters":["\"STORES\".\"REGION\" IN ('x')"]"#,
        r#""filters":["\"SALES\".\"CHANNEL\" IN ('x')","CONTAINS(LOWER(\"STORES\".\"NAME\"), LOWER('a'))"],"limit":1000,"order_by":[{"direction":"asc","nulls":"last","output":"NAME"}],"#,
    );
    assert_eq!(queries(&plan), [query]);
}

#[test]
fn con_9_14_dsh_2_10_with_data_a_second_query_is_under_the_other_filters() {
    let filters = [
        filter("f1", "STORES.REGION", ""),
        filter("f2", "STORES.NAME", ""),
        filter("f3", "SALES.CHANNEL", ""),
    ]
    .join(",");
    let view = format!(r#""f1":{X},"f2":{X},"f3":{X}"#);
    let plan = members(&filters, &view, r#""with_data":true"#).plan();
    let (parts, _) = answered(&plan, 0);
    let expected = [
        "members 0: REGION=members/0",
        "has_data 1: REGION_1=members/0",
    ];
    assert_eq!(told(parts), expected);
    // Of the filters of its own dataset, and never of its own value.
    let with_data = extended(
        r#""dimensions":["STORES.REGION"],"filters":["\"STORES\".\"NAME\" IN ('x')"]"#,
        r#""limit":1000,"order_by":[{"direction":"asc","nulls":"last","output":"REGION"}],"#,
    );
    assert_eq!(queries(&plan)[1], with_data);
}

#[test]
fn con_9_6_con_9_9_a_filter_that_is_not_there_or_has_no_list_is_refused() {
    let day = filter("f1", "SALES.DAY", "");
    let invalid = Failure::new(ErrorCode::VIEW_PART_INVALID);
    assert_eq!(members(&day, "", r#""search":"a""#).refused(), invalid);
    let gone = filter("f1", "GONE.FIELD", "");
    assert_eq!(members(&gone, "", "").refused(), invalid);
    let other = filter("f2", "SALES.DAY", "");
    let not_found = Failure::new(ErrorCode::VIEW_PANEL_NOT_FOUND);
    assert_eq!(members(&other, "", "").refused(), not_found);
}
