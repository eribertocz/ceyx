//! The tests of the checks 2 to 6 of CON-26.8 and of the error answer (CON-30.1).

use super::{
    HttpMethod, OWN_ORIGIN, REQUEST_ID, ReleaseVersion, RouteTable, body_text, check, code, head,
    header, header_names, member, refused, route, table,
};
use crate::{AcceptedRoute, ContractMajor};

/// The header lines of a request of the browser application, with `more` after them.
fn act<'lines>(more: &[(&'lines str, &'lines str)]) -> Vec<(&'lines str, &'lines str)> {
    let mut lines = vec![("Ceyx-Request", "act")];
    lines.extend_from_slice(more);
    lines
}

#[test]
fn con_29_1_a_request_to_api_without_a_valid_ceyx_request_is_refused() {
    let table = table();
    for lines in [
        vec![],
        vec![("Ceyx-Request", "other")],
        vec![("Ceyx-Request", "act"), ("Ceyx-Request", "act")],
        vec![("Ceyx-Request", "ACT")],
        vec![("Ceyx-Request", "act ")],
        vec![("Ceyx-Request", "")],
    ] {
        let answer = refused(&table, &head("GET", "/api/v1/folders", &lines));
        assert_eq!(code(&answer), "CYX_HTTP_HEADER_MISSING");
        assert_eq!(answer.status, 403);
    }
    for value in ["act", "auto"] {
        let answer = refused(
            &table,
            &head("GET", "/api/v1/folders", &[("ceyx-request", value)]),
        );
        assert_eq!(code(&answer), "CYX_NOT_YET_AVAILABLE");
    }
}

#[test]
fn con_26_8_the_header_comes_before_the_route() {
    let answer = refused(&table(), &head("GET", "/api/v1/nothing", &[]));
    assert_eq!(code(&answer), "CYX_HTTP_HEADER_MISSING");
    let answer = refused(&table(), &head("GET", "/api", &[]));
    assert_eq!(code(&answer), "CYX_HTTP_HEADER_MISSING");
}

#[test]
fn con_29_3_a_request_with_a_cookie_from_another_origin_is_refused() {
    let table = table();
    let cookie = ("Cookie", "ceyx_session=secret-cookie");
    for lines in [
        act(&[cookie, ("Origin", "https://other.example")]),
        act(&[cookie, ("Sec-Fetch-Site", "cross-site")]),
        act(&[cookie, ("Sec-Fetch-Site", "same-site")]),
        act(&[
            ("cookie", "ceyx_session=secret-cookie"),
            ("origin", "https://other.example"),
        ]),
    ] {
        let answer = refused(&table, &head("GET", "/api/v1/folders", &lines));
        assert_eq!(code(&answer), "CYX_HTTP_ORIGIN");
        assert_eq!(answer.status, 403);
    }
    for lines in [
        act(&[
            cookie,
            ("Sec-Fetch-Site", "same-origin"),
            ("Origin", OWN_ORIGIN),
        ]),
        act(&[cookie, ("Sec-Fetch-Site", "none")]),
        act(&[cookie]),
        act(&[("Origin", "https://other.example")]),
        act(&[("Sec-Fetch-Site", "cross-site")]),
    ] {
        let answer = refused(&table, &head("GET", "/api/v1/folders", &lines));
        assert_eq!(code(&answer), "CYX_NOT_YET_AVAILABLE");
    }
}

#[test]
fn con_26_5_con_30_5_an_unknown_path_and_an_unknown_method_answer_alike() {
    let table = table();
    let path = refused(&table, &head("GET", "/api/v1/nothing", &act(&[])));
    let method = refused(&table, &head("PUT", "/api/v1/folders", &act(&[])));
    assert_eq!(code(&path), "CYX_HTTP_ROUTE_NOT_FOUND");
    assert_eq!(path.status, 404);
    assert_eq!(path, method);
}

#[test]
fn con_26_5_paths_outside_the_table_are_not_found() {
    let table = table();
    for (method, path) in [
        ("POST", "/healthz"),
        ("GET", "/assets"),
        ("GET", "/public/x"),
    ] {
        let answer = refused(&table, &head(method, path, &[]));
        assert_eq!(code(&answer), "CYX_HTTP_ROUTE_NOT_FOUND", "{method} {path}");
        assert_eq!(header(&answer, "Ceyx-Contract-Version"), None);
    }
}

#[test]
fn con_26_7_con_30_1_err_2_1_con_29_5_con_29_7_the_answer_of_a_later_route() {
    let answer = refused(&table(), &head("GET", "/api/v1/folders", &act(&[])));
    assert_eq!(answer.status, 501);
    assert_eq!(
        body_text(&answer),
        concat!(
            r#"{"available_in":"0.99.0","class":"not_yet_available","code":"CYX_NOT_YET_AVAILABLE","#,
            r#""contract":"ceyx.error","contract_version":"1.0.0","#,
            r#""message":"This function is not available in this version.","#,
            r#""request_id":"01938f2a-5b6c-7d8e-9f01-23456789abcd","source":"ceyx","status":501,"#,
            r#""title":"This function is not available in this version.","#,
            r#""type":"urn:ceyx:error:cyx_not_yet_available"}"#,
        )
    );
    assert_eq!(
        answer.headers,
        [
            ("Ceyx-Request-Id", "01938f2a-5b6c-7d8e-9f01-23456789abcd"),
            ("Cache-Control", "no-store"),
            ("Ceyx-Contract-Version", "1"),
            ("Content-Type", "application/problem+json"),
        ]
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
    );
}

#[test]
fn con_29_4_a_contract_version_that_is_not_supported_is_refused() {
    let table = table();
    for versions in [
        vec!["2"],
        vec!["01"],
        vec!["1", "1"],
        vec!["x"],
        vec![""],
        vec!["1 "],
    ] {
        let mut lines = act(&[]);
        lines.extend(
            versions
                .iter()
                .map(|version| ("Ceyx-Contract-Version", *version)),
        );
        let answer = refused(&table, &head("GET", "/api/v1/folders", &lines));
        assert_eq!(
            code(&answer),
            "CYX_HTTP_VERSION_UNSUPPORTED",
            "{versions:?}"
        );
        assert_eq!(answer.status, 400);
        assert!(body_text(&answer).contains(r#""accepted":[1],"#));
        assert_eq!(
            header(&answer, "Ceyx-Contract-Version").as_deref(),
            Some("1")
        );
    }
    let lines = act(&[("ceyx-contract-version", "1")]);
    let answer = refused(&table, &head("GET", "/api/v1/folders", &lines));
    assert_eq!(code(&answer), "CYX_NOT_YET_AVAILABLE");
}

#[test]
fn con_29_4_the_contract_version_is_checked_under_program_too() {
    let lines = [("Ceyx-Contract-Version", "2")];
    let answer = refused(&table(), &head("GET", "/program/v1/folders", &lines));
    assert_eq!(code(&answer), "CYX_HTTP_VERSION_UNSUPPORTED");
    let answer = refused(&table(), &head("GET", "/healthz", &lines));
    assert_eq!(code(&answer), "CYX_NOT_YET_AVAILABLE");
}

#[test]
fn con_26_7_a_route_of_the_program_door_is_not_yet_available() {
    let table = table();
    for (method, path) in [
        ("GET", "/program/v1/folders"),
        ("POST", "/program/v1/intents"),
    ] {
        let answer = refused(&table, &head(method, path, &[]));
        assert_eq!(code(&answer), "CYX_NOT_YET_AVAILABLE");
        assert_eq!(member(&answer, "available_in"), "0.15.0");
        assert_eq!(
            header(&answer, "Ceyx-Contract-Version").as_deref(),
            Some("1")
        );
    }
}

#[test]
fn con_26_7_con_29_4_screens_and_routes_outside_api_say_their_version() {
    let table = table();
    let answer = refused(&table, &head("GET", "/api/v1/public/dashboard", &act(&[])));
    assert_eq!(member(&answer, "available_in"), "0.16.0");
    for path in ["/healthz", "/", "/some/screen"] {
        let answer = refused(&table, &head("GET", path, &[]));
        assert_eq!(member(&answer, "available_in"), "0.99.0", "{path}");
        assert_eq!(
            header_names(&answer),
            ["Ceyx-Request-Id", "Cache-Control", "Content-Type"]
        );
    }
}

#[test]
fn con_26_8_a_request_that_passes_every_check_is_accepted() {
    let routes = vec![route(
        HttpMethod::Get,
        "/api/v1/now",
        ReleaseVersion::new(0, 1, 0),
    )];
    let table = RouteTable::new(routes, ReleaseVersion::new(0, 1, 0)).unwrap();
    let accepted = check(
        &table,
        &head("GET", "/api/v1/now", &act(&[])),
        OWN_ORIGIN,
        REQUEST_ID,
    )
    .unwrap();
    let AcceptedRoute::Route(found) = accepted.route else {
        panic!("not a route");
    };
    assert_eq!(found.pattern.as_str(), "/api/v1/now");
    assert_eq!(accepted.contract_major, Some(ContractMajor::One));
    let accepted = check(&table, &head("GET", "/x", &[]), OWN_ORIGIN, REQUEST_ID).unwrap();
    assert_eq!(accepted.route, AcceptedRoute::Screen);
    assert_eq!(accepted.contract_major, None);
}
