//! The tests of the route table and of the checks of a request (CON-26.8), with small
//! invented tables.

mod at_once;
mod checks;
mod connections;
mod cookies;
mod counting;
mod downloads;
mod encoding;
mod frames;
mod import_body;
mod left;
mod limits;
mod pki;
mod places;
mod proxies;
mod replies;
mod routes;
mod security;
mod serving;
mod settings;
mod streams;
mod traces;
mod transport;

use uuid::Uuid;

use super::{Answer, HttpMethod, ReleaseVersion, RequestHead, Route, RouteTable, check};

/// The request identifier of every test.
const REQUEST_ID: Uuid = Uuid::from_u128(0x0193_8f2a_5b6c_7d8e_9f01_2345_6789_abcd);

/// The request identifier, as every answer writes it.
const REQUEST_ID_TEXT: &str = "01938f2a-5b6c-7d8e-9f01-23456789abcd";

/// The origin of the server of every test.
const OWN_ORIGIN: &str = "https://ceyx.example";

/// The route `method pattern` from `from`, which the test knows to be valid.
fn route(method: HttpMethod, pattern: &'static str, from: ReleaseVersion) -> Route {
    Route::new(method, pattern, from).unwrap()
}

/// The table of `routes`, whose screens are served from 0.1.0.
fn table_of(routes: Vec<Route>) -> RouteTable {
    RouteTable::new(routes, ReleaseVersion::new(0, 1, 0)).unwrap()
}

/// An invented table with the routes of the real table the tests name, each of a version
/// after this one: its screens, `/assets/{file}` and `/healthz` from 0.99.0.
fn table() -> RouteTable {
    RouteTable::new(
        vec![
            route(
                HttpMethod::Get,
                "/api/v1/folders",
                ReleaseVersion::new(0, 99, 0),
            ),
            route(
                HttpMethod::Get,
                "/api/v1/public/dashboard",
                ReleaseVersion::new(0, 16, 0),
            ),
            route(
                HttpMethod::Get,
                "/assets/{file}",
                ReleaseVersion::new(0, 99, 0),
            ),
            route(HttpMethod::Get, "/public", ReleaseVersion::new(0, 16, 0)),
            route(HttpMethod::Get, "/healthz", ReleaseVersion::new(0, 99, 0)),
            route(
                HttpMethod::Get,
                "/program/v1/folders",
                ReleaseVersion::new(0, 15, 0),
            ),
            route(
                HttpMethod::Post,
                "/program/v1/intents",
                ReleaseVersion::new(0, 15, 0),
            ),
            route(
                HttpMethod::Get,
                "/api/v1/model/…",
                ReleaseVersion::new(0, 10, 0),
            ),
        ],
        ReleaseVersion::new(0, 99, 0),
    )
    .unwrap()
}

/// The head of a request `method target` with the header lines `headers`.
fn head(method: &str, target: &str, headers: &[(&str, &str)]) -> RequestHead {
    RequestHead {
        method: method.to_owned(),
        target: target.to_owned(),
        headers: headers
            .iter()
            .map(|(name, value)| ((*name).to_owned(), value.as_bytes().to_vec()))
            .collect(),
    }
}

/// The answer of the checks to `head` with `table`, which the test knows to be refused.
fn refused(table: &RouteTable, head: &RequestHead) -> Answer {
    let answer = check(table, head, OWN_ORIGIN, REQUEST_ID).err().unwrap();
    assert_holds_no_request_value(&answer, head);
    answer
}

/// The body of `answer`, as text.
fn body_text(answer: &Answer) -> &str {
    std::str::from_utf8(&answer.body).unwrap()
}

/// The text of the member `name` of the body of `answer`, a string.
fn member(answer: &Answer, name: &str) -> String {
    let body = body_text(answer);
    let start = format!("\"{name}\":\"");
    let from = body.find(&start).unwrap() + start.len();
    let length = body[from..].find('"').unwrap();
    body[from..from + length].to_owned()
}

/// The code of the error answer `answer`.
fn code(answer: &Answer) -> String {
    member(answer, "code")
}

/// The names of the headers of `answer`, in order.
fn header_names(answer: &Answer) -> Vec<&str> {
    answer
        .headers
        .iter()
        .map(|(name, _)| name.as_str())
        .collect()
}

/// The value of the header `name` of `answer`, if it has one.
fn header(answer: &Answer, name: &str) -> Option<String> {
    answer
        .headers
        .iter()
        .find(|(header_name, _)| header_name == name)
        .map(|(_, value)| value.clone())
}

/// Fails when `answer` holds a value of the request: a value the tests send that is not
/// Ceyx's own, or the path (CON-29.5, CON-26.4, ADM-6.3).
fn assert_holds_no_request_value(answer: &Answer, head: &RequestHead) {
    let mut written = String::from_utf8_lossy(&answer.body).into_owned();
    for (name, value) in &answer.headers {
        written.push_str(name);
        written.push_str(value);
    }
    for value in ["other.example", "secret-cookie"] {
        assert!(!written.contains(value), "the answer holds {value}");
    }
    let path = head.target.split('?').next().unwrap();
    if path.len() > 1 {
        assert!(!written.contains(path), "the answer holds the path");
    }
}
