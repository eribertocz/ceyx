//! The routes exempt from the anti-forgery header, each with its own check (CON-29.2), against
//! the table of `spec/contracts/http.md`, and what the door does with the cookies of a route
//! whose check reads none.

use std::path::PathBuf;

use ceyx_http_server::{FoundRoute, HttpMethod, Reply, ReplyBody, Route, RouteFound, Status};

use super::support::{Recorder, plain_door, reply_of, request};
use crate::{RouteCheck, route_check, route_table};

/// The check of each row of the table of CON-29.2, in its order.
const ROW_CHECKS: [RouteCheck; 8] = [
    RouteCheck::SignInAttempt,
    RouteCheck::LogoutToken,
    RouteCheck::SessionAndOrigin,
    RouteCheck::PublicReadOnly,
    RouteCheck::Static,
    RouteCheck::MountAddress,
    RouteCheck::OneUseAddress,
    RouteCheck::BearerToken,
];

/// The first cell of each row of the table of CON-29.2, in its order.
fn exempt_rows() -> Vec<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spec/contracts/http.md");
    let text = std::fs::read_to_string(path).unwrap();
    text.lines()
        .skip_while(|line| !line.starts_with("- **CON-29.2.**"))
        .take_while(|line| !line.starts_with("- **CON-29.3.**"))
        .filter(|line| line.starts_with("| `") || line.starts_with("| Every"))
        .map(|line| line.split('|').nth(1).unwrap().trim().to_owned())
        .collect()
}

/// Whether the cell `cell` of CON-29.2 names `route`: by its method and path, or by the
/// start of its path when the cell writes a path alone.
fn names(cell: &str, route: &Route) -> bool {
    let pattern = route.pattern.as_str();
    cell.split('`').skip(1).step_by(2).any(|text| {
        text.split_once(' ').map_or_else(
            || pattern == text || pattern.starts_with(&format!("{text}/")),
            |(method, path)| method == route.method.as_str() && path == pattern,
        )
    })
}

/// The check of `route`.
fn check_of(route: &Route) -> RouteCheck {
    route_check(&FoundRoute::Route(route.clone())).unwrap()
}

#[test]
fn con_26_5_con_29_2_each_exempt_route_has_the_check_of_its_row() {
    let rows = exempt_rows();
    assert_eq!(rows.len(), ROW_CHECKS.len());
    let table = route_table().unwrap();
    let mut exempt = 0;
    for route in table.routes() {
        let found: Vec<RouteCheck> = rows
            .iter()
            .zip(ROW_CHECKS)
            .filter(|(cell, _)| names(cell, route))
            .map(|(_, check)| check)
            .collect();
        if route.pattern.as_str().starts_with("/api/") {
            assert!(found.is_empty(), "{}", route.label());
            continue;
        }
        assert_eq!(found, [check_of(route)], "{}", route.label());
        exempt += 1;
    }
    assert_eq!(exempt, 16 + 51);
}

#[test]
fn con_29_2_the_screen_paths_are_static() {
    let rows = exempt_rows();
    assert!(rows[4].contains("`GET /`, the screen paths"));
    let table = route_table().unwrap();
    for path in ["/", "/library", "/dashboards/abc"] {
        assert_eq!(table.find("GET", path), RouteFound::Screen);
    }
    assert_eq!(route_check(&FoundRoute::Screen), Some(RouteCheck::Static));
}

#[test]
fn con_29_2_no_route_of_the_api_is_exempt_and_the_program_door_takes_the_token() {
    let table = route_table().unwrap();
    for route in table.routes() {
        let pattern = route.pattern.as_str();
        if pattern.starts_with("/api/") {
            assert_eq!(check_of(route), RouteCheck::AntiForgeryHeader, "{pattern}");
        }
        if pattern.starts_with("/program/v1/") {
            assert_eq!(check_of(route), RouteCheck::BearerToken, "{pattern}");
        }
    }
}

#[test]
fn con_29_2_only_the_rows_that_say_so_read_a_cookie() {
    let reading = [
        RouteCheck::AntiForgeryHeader,
        RouteCheck::SignInAttempt,
        RouteCheck::SessionAndOrigin,
        RouteCheck::OneUseAddress,
    ];
    for check in ROW_CHECKS
        .into_iter()
        .chain([RouteCheck::AntiForgeryHeader])
    {
        assert_eq!(check.reads_cookies(), reading.contains(&check), "{check:?}");
    }
}

#[test]
fn con_29_2_a_route_that_reads_no_cookie_receives_none() {
    let recorder = Recorder::shared();
    let door = plain_door()
        .with_handler(HttpMethod::Get, "/healthz", recorder.clone())
        .unwrap()
        .with_handler(HttpMethod::Post, "/backchannel-logout", recorder.clone())
        .unwrap()
        .with_handler(HttpMethod::Get, "/signin", recorder.clone())
        .unwrap();
    let headers = [
        ("Accept", "*/*"),
        ("Cookie", "__Host-Http-ceyx-session=invented"),
        ("cookie", "__Host-ceyx-signin=invented"),
    ];
    let done = Reply::new(Status::NoContent, ReplyBody::Empty);
    assert_eq!(reply_of(&door, request("GET", "/healthz", &headers)), done);
    assert_eq!(
        reply_of(&door, request("POST", "/backchannel-logout", &headers)),
        done
    );
    assert_eq!(reply_of(&door, request("GET", "/signin", &headers)), done);
    let seen = recorder.seen();
    assert_eq!(seen[0], ["Accept"]);
    assert_eq!(seen[1], ["Accept"]);
    assert_eq!(seen[2], ["Accept", "Cookie", "cookie"]);
}

#[test]
fn con_29_2_a_handler_is_given_only_to_a_route_of_the_table_once() {
    let recorder = Recorder::shared();
    let taken = |method, pattern| {
        plain_door()
            .with_handler(method, pattern, recorder.clone())
            .map(|_| ())
            .map_err(|failure| failure.code_text())
    };
    assert_eq!(taken(HttpMethod::Get, "/healthz"), Ok(()));
    assert_eq!(taken(HttpMethod::Post, "/healthz"), Err("CYX_INTERNAL"));
    assert_eq!(taken(HttpMethod::Get, "/unknown"), Err("CYX_INTERNAL"));
    assert_eq!(taken(HttpMethod::Get, "/installation"), Err("CYX_INTERNAL"));
    let twice = plain_door()
        .with_handler(HttpMethod::Get, "/healthz", recorder.clone())
        .unwrap()
        .with_handler(HttpMethod::Get, "/healthz", recorder.clone());
    assert_eq!(
        twice.err().map(|failure| failure.code_text()),
        Some("CYX_INTERNAL")
    );
}

#[test]
fn con_26_5_a_route_without_a_handler_fails_closed() {
    let internal = Reply::failure(ceyx_contracts::error::Failure::internal());
    let headers = [("Ceyx-Request", "act")];
    assert_eq!(
        reply_of(&plain_door(), request("GET", "/api/v1/me", &headers)),
        internal
    );
}
