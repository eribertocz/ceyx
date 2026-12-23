//! The tests of the table itself (CON-26.5): its size, the routes of the specification and
//! the route each sample path finds.

use std::path::PathBuf;

use ceyx_http_server::{Route, RouteFound, RouteTable};

use crate::route_table;

/// The prefix of the paths of CON-27.1.
const WEB_DOOR_PREFIX: &str = "/api/v1";

/// The methods a route of the specification starts with.
const METHODS: [&str; 4] = ["GET", "POST", "PATCH", "DELETE"];

/// The text of `spec/contracts/http.md`.
fn binding_text() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spec/contracts/http.md");
    std::fs::read_to_string(path).unwrap()
}

/// The rows of the tables from the line starting `start` to the line starting `end`.
fn table_rows<'text>(text: &'text str, start: &str, end: &str) -> Vec<&'text str> {
    text.lines()
        .skip_while(|line| !line.starts_with(start))
        .take_while(|line| !line.starts_with(end))
        .filter(|line| line.starts_with('|'))
        .collect()
}

/// Every backticked `METHOD /path` of the first cell of `row`, as method and path.
fn routes_of_row(row: &str) -> Vec<(&str, &str)> {
    let first_cell = row.trim_start_matches('|').split('|').next().unwrap();
    first_cell
        .split('`')
        .skip(1)
        .step_by(2)
        .filter_map(|text| text.split_once(' '))
        .filter(|(method, path)| METHODS.contains(method) && !path.contains(' '))
        .collect()
}

/// Whether `table` holds the route `method pattern`.
fn holds(table: &RouteTable, method: &str, pattern: &str) -> bool {
    table
        .routes()
        .iter()
        .any(|route| route.method.as_str() == method && route.pattern.as_str() == pattern)
}

/// A path the pattern of `route` matches: each placeholder `x`, `…` as `x/y`.
fn sample_path(route: &Route) -> String {
    route
        .pattern
        .as_str()
        .split('/')
        .map(|segment| match segment {
            "…" => "x/y",
            placeholder if placeholder.starts_with('{') => "x",
            literal => literal,
        })
        .collect::<Vec<_>>()
        .join("/")
}

#[test]
fn con_26_5_the_table_holds_135_routes() {
    let table = route_table().unwrap();
    assert_eq!(table.routes().len(), 135);
}

#[test]
fn con_26_5_every_route_of_the_specification_is_in_the_table() {
    let text = binding_text();
    let table = route_table().unwrap();
    let web_door = table_rows(&text, "- **CON-27.1.**", "- **CON-27.2.**");
    let outside_api = table_rows(&text, "- **CON-27.3.**", "## CON-28");
    let mut count = 0;
    for row in web_door {
        for (method, path) in routes_of_row(row) {
            let pattern = format!("{WEB_DOOR_PREFIX}{path}");
            assert!(holds(&table, method, &pattern), "{method} {pattern}");
            count += 1;
        }
    }
    for row in outside_api {
        for (method, path) in routes_of_row(row) {
            if path == "/" {
                assert_eq!(table.find(method, path), RouteFound::Screen);
            } else {
                assert!(holds(&table, method, path), "{method} {path}");
            }
            count += 1;
        }
    }
    assert_eq!(count, 52 + 18);
}

#[test]
fn con_26_5_each_route_finds_itself() {
    let table = route_table().unwrap();
    for route in table.routes() {
        let path = sample_path(route);
        match table.find(route.method.as_str(), &path) {
            RouteFound::Route(found) => assert!(std::ptr::eq(found, route), "{path}"),
            other => panic!("{path}: {other:?}"),
        }
    }
}

/// The last cell of `row`: the column "From" of the tables of CON-27.
fn version_of_row(row: &str) -> &str {
    row.trim()
        .trim_end_matches('|')
        .rsplit('|')
        .next()
        .unwrap()
        .trim()
}

#[test]
fn con_27_3_con_26_7_each_route_outside_api_comes_in_the_version_of_its_row() {
    let text = binding_text();
    let table = route_table().unwrap();
    let mut count = 0;
    for row in table_rows(&text, "- **CON-27.3.**", "## CON-28") {
        for (method, path) in routes_of_row(row) {
            if path == "/" {
                assert_eq!(table.screens_from().to_string(), version_of_row(row));
                continue;
            }
            let route = table
                .routes()
                .iter()
                .find(|route| route.method.as_str() == method && route.pattern.as_str() == path)
                .unwrap();
            assert_eq!(
                route.from.to_string(),
                version_of_row(row),
                "{method} {path}"
            );
            count += 1;
        }
    }
    assert_eq!(count, 17);
}
