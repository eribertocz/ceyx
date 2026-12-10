//! The tests of the limits of a request (CON-29.11) and of their place in the order of the
//! checks (CON-26.8).

use super::{REQUEST_ID_TEXT, code, head, header_names, refused, table};

/// A path of `length` characters: `/` and `length - 1` letters `a`.
fn path_of(length: usize) -> String {
    format!("/{}", "a".repeat(length - 1))
}

/// A value that makes the header line `x-a: value` exactly `length` bytes long.
fn value_for_line_of(length: usize) -> String {
    "v".repeat(length - "x-a: ".len())
}

#[test]
fn con_29_11_a_path_over_2048_characters_is_414_without_body() {
    let answer = refused(&table(), &head("GET", &path_of(2049), &[]));
    assert_eq!(answer.status, 414);
    assert!(answer.body.is_empty());
    assert_eq!(header_names(&answer), ["Ceyx-Request-Id", "Cache-Control"]);
    assert_eq!(answer.headers[0].1, REQUEST_ID_TEXT);
    assert_eq!(answer.headers[1].1, "no-store");
}

#[test]
fn con_29_11_a_path_of_2048_characters_passes_the_limit() {
    // CON-27.3 makes this `GET` path a screen, from 0.2.0: the answer is past the limits.
    let answer = refused(&table(), &head("GET", &path_of(2048), &[]));
    assert_eq!(code(&answer), "CYX_NOT_YET_AVAILABLE");
    let answer = refused(
        &table(),
        &head("POST", &format!("{}?q=1", path_of(2048)), &[]),
    );
    assert_eq!(code(&answer), "CYX_HTTP_ROUTE_NOT_FOUND");
}

#[test]
fn con_29_11_the_path_is_counted_in_characters_without_the_query() {
    let path = format!("/{}", "é".repeat(2047));
    let answer = refused(
        &table(),
        &head("POST", &format!("{path}?{}", "q".repeat(3000)), &[]),
    );
    assert_eq!(code(&answer), "CYX_HTTP_ROUTE_NOT_FOUND");
}

#[test]
fn con_29_11_a_header_line_over_8192_bytes_is_431_without_body() {
    let value = value_for_line_of(8193);
    let answer = refused(&table(), &head("GET", "/healthz", &[("x-a", &value)]));
    assert_eq!(answer.status, 431);
    assert!(answer.body.is_empty());
    assert_eq!(header_names(&answer), ["Ceyx-Request-Id", "Cache-Control"]);
}

#[test]
fn con_29_11_a_header_line_of_8192_bytes_passes_the_limit() {
    let value = value_for_line_of(8192);
    let answer = refused(&table(), &head("GET", "/healthz", &[("x-a", &value)]));
    assert_eq!(code(&answer), "CYX_NOT_YET_AVAILABLE");
}

#[test]
fn con_29_11_headers_over_32768_bytes_together_are_431() {
    let value = value_for_line_of(7000);
    let lines = [("x-a", value.as_str()); 5];
    let answer = refused(&table(), &head("GET", "/healthz", &lines));
    assert_eq!(answer.status, 431);
    assert!(answer.body.is_empty());
    let lines = [("x-a", value.as_str()); 4];
    let answer = refused(&table(), &head("GET", "/healthz", &lines));
    assert_eq!(code(&answer), "CYX_NOT_YET_AVAILABLE");
}

#[test]
fn con_29_11_con_26_8_the_path_is_checked_before_the_header_lines() {
    let value = value_for_line_of(9000);
    let answer = refused(&table(), &head("GET", &path_of(2049), &[("x-a", &value)]));
    assert_eq!(answer.status, 414);
}

#[test]
fn con_29_11_con_29_4_a_limit_under_api_carries_the_contract_version() {
    let value = value_for_line_of(8193);
    let answer = refused(
        &table(),
        &head("GET", "/api/v1/folders", &[("x-a", &value)]),
    );
    assert_eq!(answer.status, 431);
    assert_eq!(
        header_names(&answer),
        ["Ceyx-Request-Id", "Cache-Control", "Ceyx-Contract-Version"]
    );
    assert_eq!(answer.headers[2].1, "1");
}
