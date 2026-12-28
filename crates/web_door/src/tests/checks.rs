//! The checks of a request with the real table of 0.3.0 (CON-26.7, CON-26.8, CON-29.3).

use ceyx_http_server::{Answer, ReleaseVersion, RequestHead, RouteFound, check};
use uuid::Uuid;

use crate::route_table;

/// The request identifier of every test.
const REQUEST_ID: Uuid = Uuid::from_u128(0x0193_8f2a_5b6c_7d8e_9f01_2345_6789_abcd);

/// The origin of the server of every test.
const OWN_ORIGIN: &str = "https://ceyx.example";

/// The path of a route of 0.9.0, later than this version.
const LATER: &str = "/api/v1/entries/x/views";

/// The answer of the checks with the real table to `method target` with `headers`, which
/// the test knows to be refused; it holds no value of the request (CON-29.5).
fn answer(method: &str, target: &str, headers: &[(&str, &str)]) -> Answer {
    let head = RequestHead {
        method: method.to_owned(),
        target: target.to_owned(),
        headers: headers
            .iter()
            .map(|(name, value)| ((*name).to_owned(), value.as_bytes().to_vec()))
            .collect(),
    };
    let table = route_table().unwrap();
    let answer = check(&table, &head, OWN_ORIGIN, REQUEST_ID).err().unwrap();
    let mut written = String::from_utf8_lossy(&answer.body).into_owned();
    for (name, value) in &answer.headers {
        written.push_str(name);
        written.push_str(value);
    }
    for value in ["other.example", "secret-cookie"] {
        assert!(!written.contains(value), "the answer holds {value}");
    }
    if target.len() > 1 {
        assert!(!written.contains(target), "the answer holds the path");
    }
    answer
}

/// The text of the member `name` of the body of `answer`, a string.
fn member(answer: &Answer, name: &str) -> String {
    let body = std::str::from_utf8(&answer.body).unwrap();
    let start = format!("\"{name}\":\"");
    let from = body.find(&start).unwrap() + start.len();
    let length = body[from..].find('"').unwrap();
    body[from..from + length].to_owned()
}

/// The value of the header `name` of `answer`, if it has one.
fn header<'answer>(answer: &'answer Answer, name: &str) -> Option<&'answer str> {
    answer
        .headers
        .iter()
        .find(|(header_name, _)| header_name == name)
        .map(|(_, value)| value.as_str())
}

#[test]
fn con_29_3_con_29_5_the_origin_with_a_cookie_on_the_real_table() {
    let cookie = ("Cookie", "ceyx_session=secret-cookie");
    let act = ("Ceyx-Request", "act");
    let other = answer(
        "GET",
        LATER,
        &[act, cookie, ("Origin", "https://other.example")],
    );
    assert_eq!(member(&other, "code"), "CYX_HTTP_ORIGIN");
    let cross = answer(
        "GET",
        LATER,
        &[act, cookie, ("Sec-Fetch-Site", "cross-site")],
    );
    assert_eq!(member(&cross, "code"), "CYX_HTTP_ORIGIN");
    let same = [
        act,
        cookie,
        ("Sec-Fetch-Site", "same-origin"),
        ("Origin", OWN_ORIGIN),
    ];
    let same = answer("GET", LATER, &same);
    assert_eq!(member(&same, "code"), "CYX_NOT_YET_AVAILABLE");
    let without_cookie = answer("GET", LATER, &[act, ("Origin", "https://other.example")]);
    assert_eq!(member(&without_cookie, "code"), "CYX_NOT_YET_AVAILABLE");
}

#[test]
fn con_26_7_con_30_1_err_2_1_con_29_5_con_29_7_a_later_route() {
    let answer = answer("GET", LATER, &[("Ceyx-Request", "act")]);
    assert_eq!(answer.status, 501);
    assert_eq!(
        std::str::from_utf8(&answer.body).unwrap(),
        concat!(
            r#"{"available_in":"0.9.0","class":"not_yet_available","code":"CYX_NOT_YET_AVAILABLE","#,
            r#""contract":"ceyx.error","contract_version":"1.0.0","#,
            r#""message":"This function is not available in this version.","#,
            r#""request_id":"01938f2a-5b6c-7d8e-9f01-23456789abcd","source":"ceyx","status":501,"#,
            r#""title":"This function is not available in this version.","#,
            r#""type":"urn:ceyx:error:cyx_not_yet_available"}"#,
        )
    );
    let names: Vec<&str> = answer
        .headers
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "Ceyx-Request-Id",
            "Cache-Control",
            "Ceyx-Contract-Version",
            "Content-Type"
        ]
    );
    assert_eq!(header(&answer, "Cache-Control"), Some("no-store"));
    assert_eq!(
        header(&answer, "Content-Type"),
        Some("application/problem+json")
    );
}

#[test]
fn con_29_4_the_contract_version_on_the_real_table() {
    let act = ("Ceyx-Request", "act");
    for versions in [vec!["2"], vec!["01"], vec!["1", "1"]] {
        let mut lines = vec![act];
        lines.extend(
            versions
                .iter()
                .map(|version| ("Ceyx-Contract-Version", *version)),
        );
        let refused = answer("GET", LATER, &lines);
        assert_eq!(member(&refused, "code"), "CYX_HTTP_VERSION_UNSUPPORTED");
        assert_eq!(refused.status, 400);
        assert!(
            std::str::from_utf8(&refused.body)
                .unwrap()
                .contains(r#""accepted":[1],"#)
        );
    }
    let accepted = answer("GET", LATER, &[act, ("Ceyx-Contract-Version", "1")]);
    assert_eq!(member(&accepted, "code"), "CYX_NOT_YET_AVAILABLE");
}

#[test]
fn con_26_7_the_program_door_comes_in_0_15_0() {
    for (method, path) in [
        ("GET", "/program/v1/folders"),
        ("POST", "/program/v1/intents"),
    ] {
        let answer = answer(method, path, &[]);
        assert_eq!(member(&answer, "code"), "CYX_NOT_YET_AVAILABLE");
        assert_eq!(member(&answer, "available_in"), "0.15.0");
    }
    let later = answer("POST", "/program/v1/host/x/relay", &[]);
    assert_eq!(member(&later, "available_in"), "0.17.0");
}

#[test]
fn con_26_7_the_routes_of_0_5_0_are_no_longer_of_a_later_version() {
    let table = route_table().unwrap();
    for (method, path) in [
        ("GET", "/api/v1/entries/x/versions"),
        ("GET", "/api/v1/entries/x/versions/x"),
        ("GET", "/api/v1/entries/x/draft"),
        ("POST", "/api/v1/opens"),
        ("DELETE", "/api/v1/opens/x"),
        ("POST", "/api/v1/opens/x/panels"),
        ("DELETE", "/api/v1/opens/x/calls/x/asks/x"),
        ("GET", "/api/v1/opens/x/receipt"),
    ] {
        let head = RequestHead {
            method: method.to_owned(),
            target: path.to_owned(),
            headers: vec![("Ceyx-Request".to_owned(), b"act".to_vec())],
        };
        let checked = check(&table, &head, OWN_ORIGIN, REQUEST_ID);
        assert!(checked.is_ok(), "{method} {path}");
    }
}

#[test]
fn con_26_7_con_29_4_public_links_and_later_routes_outside_api() {
    let public = answer(
        "GET",
        "/api/v1/public/dashboard",
        &[("Ceyx-Request", "act")],
    );
    assert_eq!(member(&public, "available_in"), "0.16.0");
    let downloads = answer("GET", "/downloads/x", &[]);
    assert_eq!(member(&downloads, "available_in"), "0.8.0");
    assert_eq!(header(&downloads, "Ceyx-Contract-Version"), None);
}

#[test]
fn con_26_7_screens_and_health_pass_the_checks() {
    let table = route_table().unwrap();
    for path in ["/healthz", "/readyz", "/", "/some/screen"] {
        let head = RequestHead {
            method: "GET".to_owned(),
            target: path.to_owned(),
            headers: Vec::new(),
        };
        assert!(
            check(&table, &head, OWN_ORIGIN, REQUEST_ID).is_ok(),
            "{path}"
        );
    }
}

#[test]
fn con_26_8_no_request_reaches_a_route_after_this_version() {
    let table = route_table().unwrap();
    let mut later = 0;
    for route in table.routes() {
        let head = RequestHead {
            method: route.method.as_str().to_owned(),
            target: route
                .pattern
                .as_str()
                .replace('…', "x")
                .replace(['{', '}'], ""),
            headers: vec![("Ceyx-Request".to_owned(), b"act".to_vec())],
        };
        let checked = check(&table, &head, OWN_ORIGIN, REQUEST_ID);
        if route.from > ceyx_http_server::CURRENT_VERSION {
            later += 1;
            let refused = checked.err().unwrap();
            let body = std::str::from_utf8(&refused.body).unwrap();
            assert!(body.contains("CYX_NOT_YET_AVAILABLE"), "{}", route.label());
        } else if let Err(refused) = checked {
            let body = std::str::from_utf8(&refused.body).unwrap();
            assert!(!body.contains("CYX_NOT_YET_AVAILABLE"), "{}", route.label());
        }
    }
    assert!(later > 0);
}

#[test]
fn con_27_3_con_26_7_the_published_contracts_tokens_and_key_set_are_served_from_0_3_0() {
    let table = route_table().unwrap();
    for path in [
        "/.well-known/ceyx-keys",
        "/contracts/0.3.0/schemas/ceyx.error.schema.json",
        "/tokens/0.3.0/ceyx.design_tokens.json",
    ] {
        let RouteFound::Route(route) = table.find("GET", path) else {
            panic!("no route: {path}");
        };
        assert_eq!(route.from, ReleaseVersion::new(0, 3, 0), "{path}");
        let head = RequestHead {
            method: "GET".to_owned(),
            target: path.to_owned(),
            headers: Vec::new(),
        };
        assert!(
            check(&table, &head, OWN_ORIGIN, REQUEST_ID).is_ok(),
            "{path}"
        );
    }
}
