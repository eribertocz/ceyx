//! Development mode on the server: one setting that the installation states (ADM-8.8) and
//! that skips no check (SGN-1.5).

use ceyx_http_server::{HttpMethod, RequestHead, check};
use uuid::Uuid;

use super::support::{DEVELOPMENT_SERVER, PUBLIC_SERVER, Recorder, door, get, reply_of, request};
use crate::{Brand, route_table};

/// The request identifier of every test.
const REQUEST_ID: Uuid = Uuid::from_u128(0x0193_8f2a_5b6c_7d8e_9f01_2345_6789_abcd);

#[test]
fn sgn_1_5_development_mode_serves_no_route_another_way() {
    let development = door(Brand::none(), DEVELOPMENT_SERVER);
    let production = door(Brand::none(), PUBLIC_SERVER);
    let table = route_table().unwrap();
    let act = [("Ceyx-Request", "act")];
    for route in table.routes() {
        let pattern = route.pattern.as_str();
        if pattern == "/installation" {
            continue;
        }
        let target = pattern.replace('…', "x/y").replace(['{', '}'], "");
        let method = route.method.as_str();
        assert_eq!(
            reply_of(&development, request(method, &target, &act)),
            reply_of(&production, request(method, &target, &act)),
            "{method} {pattern}"
        );
    }
    assert_ne!(
        get(&development, "/installation", &[]),
        get(&production, "/installation", &[])
    );
}

#[test]
fn sgn_1_5_development_mode_hands_sign_in_to_the_same_handler() {
    let recorder = Recorder::shared();
    let development = door(Brand::none(), DEVELOPMENT_SERVER)
        .with_handler(HttpMethod::Get, "/signin", recorder.clone())
        .unwrap();
    let _ = get(&development, "/signin", &[]);
    let _ = reply_of(&development, request("GET", "/api/v1/me", &[]));
    assert_eq!(recorder.seen().len(), 1);
}

#[test]
fn sgn_1_5_the_checks_of_a_request_know_no_development_mode() {
    let table = route_table().unwrap();
    let head = RequestHead {
        method: "GET".to_owned(),
        target: "/api/v1/me".to_owned(),
        headers: Vec::new(),
    };
    let answer = check(&table, &head, "https://localhost:8443", REQUEST_ID)
        .err()
        .unwrap();
    let body = String::from_utf8_lossy(&answer.body).into_owned();
    assert!(
        body.contains("\"code\":\"CYX_HTTP_HEADER_MISSING\""),
        "{body}"
    );
}
