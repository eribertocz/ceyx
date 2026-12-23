//! The tests of paths, routes and the table (CON-26.5, CON-27.3).

use super::{HttpMethod, ReleaseVersion, Route, RouteTable, table};
use crate::version::decimal;
use crate::{CURRENT_VERSION, PathPattern, RouteFound};

/// The route `find` gives for `method path` in the invented table, as `method pattern`.
fn found(table: &RouteTable, method: &str, path: &str) -> Option<String> {
    match table.find(method, path) {
        RouteFound::Route(found) => Some(format!(
            "{} {}",
            found.method.as_str(),
            found.pattern.as_str()
        )),
        RouteFound::Screen => Some("screen".to_owned()),
        RouteFound::NotFound => None,
    }
}

/// The manifest of the workspace, the one place where the version is written.
const WORKSPACE: &str = include_str!("../../../../Cargo.toml");

#[test]
fn rel_3_1_adm_11_2_the_version_a_server_says_is_that_of_the_workspace() {
    let package = WORKSPACE
        .split_once("[workspace.package]")
        .map(|(_, rest)| rest)
        .unwrap();
    let written = package
        .lines()
        .find_map(|line| line.strip_prefix("version = "))
        .unwrap();
    assert_eq!(CURRENT_VERSION.to_string(), written.trim_matches('"'));
}

#[test]
fn con_26_7_each_part_of_a_version_is_read_from_its_digits() {
    let read = ["0", "4", "16", "307", "65535"].map(decimal);
    assert_eq!(read, [0, 4, 16, 307, 65_535]);
}

#[test]
fn con_26_7_release_versions_are_ordered_and_written() {
    assert!(ReleaseVersion::new(0, 14, 0) > ReleaseVersion::new(0, 9, 0));
    assert!(ReleaseVersion::new(1, 0, 0) > ReleaseVersion::new(0, 99, 99));
    assert!(ReleaseVersion::new(0, 1, 1) > ReleaseVersion::new(0, 1, 0));
    assert_eq!(ReleaseVersion::new(0, 15, 2).to_string(), "0.15.2");
}

#[test]
fn con_26_5_methods_are_read_exactly() {
    assert_eq!(HttpMethod::parse("GET"), Some(HttpMethod::Get));
    assert_eq!(HttpMethod::parse("POST"), Some(HttpMethod::Post));
    assert_eq!(HttpMethod::parse("PATCH"), Some(HttpMethod::Patch));
    assert_eq!(HttpMethod::parse("DELETE"), Some(HttpMethod::Delete));
    for text in ["get", "PUT", "HEAD", "GET ", ""] {
        assert_eq!(HttpMethod::parse(text), None, "{text}");
    }
}

#[test]
fn con_26_5_patterns_outside_the_form_are_internal() {
    for text in [
        "/a//b", "a/b", "/…/b", "/{Name}", "", "/a/", "/{}", "/{a", "/a…",
    ] {
        let failure = PathPattern::parse(text).err().unwrap();
        assert_eq!(failure.code_text(), "CYX_INTERNAL", "{text}");
    }
    for text in ["/", "/a", "/a/{b_c}", "/a/…", "/{a}/…", "/.well-known/x"] {
        assert!(PathPattern::parse(text).is_ok(), "{text}");
    }
}

#[test]
fn con_26_5_two_routes_with_one_method_and_pattern_are_internal() {
    let routes = vec![
        Route::new(HttpMethod::Get, "/a", ReleaseVersion::new(0, 2, 0)).unwrap(),
        Route::new(HttpMethod::Get, "/a", ReleaseVersion::new(0, 3, 0)).unwrap(),
    ];
    let failure = RouteTable::new(routes, ReleaseVersion::new(0, 2, 0))
        .err()
        .unwrap();
    assert_eq!(failure.code_text(), "CYX_INTERNAL");
    let routes = vec![
        Route::new(HttpMethod::Get, "/a", ReleaseVersion::new(0, 2, 0)).unwrap(),
        Route::new(HttpMethod::Post, "/a", ReleaseVersion::new(0, 2, 0)).unwrap(),
    ];
    assert!(RouteTable::new(routes, ReleaseVersion::new(0, 2, 0)).is_ok());
}

#[test]
fn con_26_5_placeholders_and_the_rest_match_non_empty_segments() {
    let table = table();
    let assets = Some("GET /assets/{file}".to_owned());
    assert_eq!(found(&table, "GET", "/assets/x"), assets);
    assert_eq!(found(&table, "GET", "/assets/x?v=1"), assets);
    assert_eq!(found(&table, "GET", "/assets/"), None);
    assert_eq!(found(&table, "GET", "/assets/x/y"), None);
    let model = Some("GET /api/v1/model/…".to_owned());
    assert_eq!(found(&table, "GET", "/api/v1/model/x"), model);
    assert_eq!(found(&table, "GET", "/api/v1/model/x/y/z"), model);
    assert_eq!(found(&table, "GET", "/api/v1/model"), None);
    assert_eq!(found(&table, "GET", "/api/v1/model/"), None);
    assert_eq!(found(&table, "GET", "/api/v1/model/x//y"), None);
    assert_eq!(found(&table, "GET", "/api/v1/folders/"), None);
    assert_eq!(found(&table, "GET", "/api/v1/%66olders"), None);
}

#[test]
fn con_26_5_a_known_path_with_another_method_is_not_found() {
    let table = table();
    assert_eq!(found(&table, "POST", "/healthz"), None);
    assert_eq!(found(&table, "PUT", "/api/v1/folders"), None);
    assert_eq!(found(&table, "get", "/healthz"), None);
}

#[test]
fn con_27_3_every_other_get_path_is_a_screen() {
    let table = table();
    let screen = Some("screen".to_owned());
    for path in [
        "/",
        "/some/screen",
        "/apix",
        "/programs",
        "/dashboards/x?y=1",
        "/x/",
    ] {
        assert_eq!(found(&table, "GET", path), screen, "{path}");
    }
    for path in [
        "/api",
        "/api/x",
        "/program",
        "/assets",
        "/public/x",
        "/signin/x",
        "/signout",
        "/backchannel-logout",
        "/healthz/x",
        "/readyz",
        "/.well-known",
        "/contracts",
        "/tokens/x",
        "/pieces",
        "/downloads",
    ] {
        assert_eq!(found(&table, "GET", path), None, "{path}");
    }
    assert_eq!(found(&table, "POST", "/some/screen"), None);
    assert_eq!(found(&table, "GET", "some/screen"), None);
}

#[test]
fn con_26_5_the_pattern_of_the_root_matches_only_the_root() {
    let routes = vec![Route::new(HttpMethod::Post, "/", ReleaseVersion::new(0, 2, 0)).unwrap()];
    let table = RouteTable::new(routes, ReleaseVersion::new(0, 2, 0)).unwrap();
    assert_eq!(found(&table, "POST", "/"), Some("POST /".to_owned()));
    assert_eq!(found(&table, "POST", "/?a"), Some("POST /".to_owned()));
    assert_eq!(found(&table, "POST", "//"), None);
    assert_eq!(found(&table, "POST", "/a"), None);
}

#[test]
fn con_26_5_the_first_route_of_the_table_answers() {
    let routes = vec![
        Route::new(HttpMethod::Get, "/a/{b}", ReleaseVersion::new(0, 2, 0)).unwrap(),
        Route::new(HttpMethod::Get, "/a/b", ReleaseVersion::new(0, 3, 0)).unwrap(),
    ];
    let table = RouteTable::new(routes, ReleaseVersion::new(0, 2, 0)).unwrap();
    assert_eq!(found(&table, "GET", "/a/b"), Some("GET /a/{b}".to_owned()));
    assert_eq!(table.routes().len(), 2);
    assert_eq!(table.screens_from(), ReleaseVersion::new(0, 2, 0));
}
