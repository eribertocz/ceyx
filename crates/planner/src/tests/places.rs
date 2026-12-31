//! Labels, and the place of the definition each part of a query came from (CON-10.7, CON-13.9).

use super::{answered, call, values};
use crate::{PlanQueries, QueryPlanner};

#[test]
fn con_10_7_a_column_has_the_label_and_the_unit_of_the_catalog_or_the_reference() {
    let data = r#"{"places":{"value":[{"metric":{"reference":"NET"},"label":"Of the author"}],"secondary":[{"metric":{"reference":"NET_TO_DATE"}},{"metric":{"reference":"ORDERS"}}]}}"#;
    let plan = call(&[("p1", "kpi", data)]).plan();
    let (parts, _) = answered(&plan, 0);
    let column = |part: usize| {
        let column = &parts[part].columns[0];
        (column.label.as_str(), column.unit.as_deref())
    };
    assert_eq!(column(0), ("Net sales", Some("EUR")));
    assert_eq!(column(1), ("NET_TO_DATE", Some("EUR")));
    assert_eq!(column(2), ("Orders", None));
}

#[test]
fn con_13_9_a_place_in_a_query_is_the_place_of_the_definition_it_came_from() {
    let data = r#"{"places":{"columns":[{"field":{"reference":"STORES.REGION"}},{"field":{"reference":"SALES.DAY"},"date_level":"month"}],"values":[{"metric":{"reference":"NET"}}]},"date_range":{"field":{"reference":"SALES.DAY"},"from":"2026-01-01","to":"2026-01-31"},"filters":[{"field":{"reference":"SALES.PRICE"},"operator":"at_least","values":["1"]}]}"#;
    let mut call = call(&[("p0", "kpi", r#"{"places":{}}"#), ("p1", "table", data)]);
    call.definition = r#","filters":[{"id":"f1","fields":[{"reference":"STORES.REGION"}],"control":"list","scope":{"level":"dashboard"}}]"#.to_owned();
    call.view = r#","filters":{"f1":{"form":"values","values":["x"]}}"#.to_owned();
    call.asks = values("p1");
    let documents = call.documents();
    let plan = documents.plan();
    let planner = QueryPlanner::new();
    let place = |location: &str| {
        let found = planner.place_of(&documents.input(), &plan.queries[0], location);
        found.map(|place| place.as_str().to_owned())
    };
    let extension = "/query/nonportable_extensions/0/data";
    let cases = [
        (
            "/query/dimensions/1".to_owned(),
            "/panels/1/data/places/columns/1",
        ),
        (
            "/query/metrics/0".to_owned(),
            "/panels/1/data/places/values/0",
        ),
        ("/query/filters/0".to_owned(), "/filters/0"),
        (format!("{extension}/filters/0"), "/panels/1/data/filters/0"),
        (
            format!("{extension}/time_grains/0/grain"),
            "/panels/1/data/places/columns/1",
        ),
        (
            format!("{extension}/date_range/from"),
            "/panels/1/data/date_range",
        ),
    ];
    for (location, expected) in cases {
        assert_eq!(place(&location).as_deref(), Some(expected), "{location}");
    }
    for nowhere in [
        "",
        "/query",
        "/query/dimensions/10",
        "/query/nonportable_extensions/0",
    ] {
        assert_eq!(place(nowhere), None, "{nowhere}");
    }
    let mut other = plan.queries[0].clone();
    other.of_then = true;
    let found = planner.place_of(&documents.input(), &other, "/query/metrics/0");
    assert_eq!(found, None);
}
