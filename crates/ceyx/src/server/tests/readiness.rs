//! "Ready" (ADM-6.1, test case 9 of `administration.md`) and the handlers of the routes of
//! 0.2.0 (ADM-7.13), on a server state built as `ceyx serve` builds it, with a manual clock.

use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, Randomness, WallTime};
use ceyx_configuration::{Configuration, read_secrets};
use ceyx_contracts::error::Failure;
use ceyx_crypto::SystemRandomness;
use ceyx_http_server::{
    CURRENT_VERSION, FoundRoute, Handler, InboundRequest, Reply, ReplyBody, RequestBody,
    RequestHead, Status,
};
use ceyx_web_door::health::Readiness;
use ceyx_web_door::route_table;
use uuid::Uuid;

use super::{built, configuration, folder, free_port, provider, secrets};
use crate::server::door::{ServerReadiness, web_door};
use crate::server::shared::Shared;

/// The instant the manual clock starts at, in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_200_000_000_000;

/// A server state of the store folder `name`, its clock the manual `clock`, and its
/// configuration.
fn state(name: &str, clock: &Arc<ManualClock>) -> (&'static Shared, Configuration) {
    let folder = folder(name);
    let text = std::fs::read_to_string(configuration(&folder, free_port())).unwrap();
    let randomness: &'static dyn Randomness = Box::leak(Box::new(SystemRandomness));
    built(&folder, &text, clock, randomness, provider())
}

/// The manual clock of the tests.
fn manual_clock() -> Arc<ManualClock> {
    Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
        START_NANOSECONDS,
    )))
}

#[test]
fn adm_6_1_test_case_9_not_ready_while_loading_behind_without_keys_or_stopping() {
    let clock = manual_clock();
    let (shared, _) = state("readiness", &clock);
    let readiness = ServerReadiness(shared);
    shared.library.following.completed_at(clock.monotonic());
    assert!(!readiness.is_ready(), "the index loads");
    shared.library.start.loaded().unwrap();
    assert!(!readiness.is_ready(), "the identity keys are not loaded");
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(shared.refresh_issuer(0))
        .unwrap();
    assert!(readiness.is_ready());
    clock.advance(Duration::from_secs(10));
    assert!(readiness.is_ready(), "behind by 10 seconds is not behind");
    clock.advance(Duration::from_secs(1));
    assert!(!readiness.is_ready(), "behind by 11 seconds");
    shared.library.start.loaded().unwrap();
    shared.library.following.completed_at(clock.monotonic());
    assert!(readiness.is_ready());
    shared.begin_stopping();
    assert!(!readiness.is_ready(), "while stopping");
}

/// The request `method target` of `route`, without a cookie.
fn request(route: ceyx_http_server::Route) -> InboundRequest {
    InboundRequest {
        request_id: Uuid::from_u128(1),
        head: RequestHead {
            method: route.method.as_str().to_owned(),
            target: route.pattern.as_str().replace("{session}", "s"),
            headers: Vec::new(),
        },
        route: FoundRoute::Route(route),
        contract_major: None,
        client_address: IpAddr::V4(Ipv4Addr::LOCALHOST),
        body: RequestBody::from_bytes(Vec::new()),
    }
}

/// The routes of 0.5.0 that wait for their handler. The issue that brings one takes it away from
/// here; none is left when 0.5.0 is released.
const WAITING: [(&str, &str); 8] = [
    ("GET", "/api/v1/entries/{entry}/versions"),
    ("GET", "/api/v1/entries/{entry}/versions/{version}"),
    ("GET", "/api/v1/entries/{entry}/draft"),
    ("POST", "/api/v1/opens"),
    ("DELETE", "/api/v1/opens/{open}"),
    ("POST", "/api/v1/opens/{open}/panels"),
    ("DELETE", "/api/v1/opens/{open}/calls/{call}/asks/{ask}"),
    ("GET", "/api/v1/opens/{open}/receipt"),
];

#[test]
fn adm_7_13_con_26_7_every_route_of_this_version_has_its_handler_but_those_that_wait() {
    let clock = manual_clock();
    let (shared, configuration) = state("handlers", &clock);
    let secrets = read_secrets(&configuration, &secrets()).unwrap();
    let door = web_door(shared, &configuration)
        .unwrap()
        .with_activity(&secrets)
        .unwrap();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    shared.library.start.loaded().unwrap();
    shared.library.following.completed_at(clock.monotonic());
    runtime.block_on(shared.refresh_issuer(0)).unwrap();
    let table = route_table().unwrap();
    let served: Vec<_> = table
        .routes()
        .iter()
        .filter(|route| route.from <= CURRENT_VERSION)
        .cloned()
        .collect();
    assert_eq!(served.len(), 32 + WAITING.len());
    for route in served {
        let label = route.label();
        let waits = WAITING.contains(&(route.method.as_str(), route.pattern.as_str()));
        let reply = runtime.block_on(door.handle(request(route)));
        let has_none = reply == Reply::failure(Failure::internal());
        assert_eq!(has_none, waits, "{label}");
    }
}

/// The route `pattern` of the table, asked with `GET`.
fn health_request(pattern: &str) -> InboundRequest {
    let table = route_table().unwrap();
    let route = table
        .routes()
        .iter()
        .find(|route| route.pattern.as_str() == pattern)
        .cloned()
        .unwrap();
    request(route)
}

#[test]
fn adm_6_1_alive_and_ready_answer_200_and_not_ready_503_with_no_body() {
    let clock = manual_clock();
    let (shared, configuration) = state("health", &clock);
    let door = web_door(shared, &configuration).unwrap();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let ok = || Reply::new(Status::Ok, ReplyBody::Empty);
    let not_ready = Reply::new(Status::NotReady, ReplyBody::Empty);
    let ask = |pattern: &str| runtime.block_on(door.handle(health_request(pattern)));
    assert_eq!(ask("/healthz"), ok());
    assert_eq!(ask("/readyz"), not_ready);
    shared.library.start.loaded().unwrap();
    shared.library.following.completed_at(clock.monotonic());
    runtime.block_on(shared.refresh_issuer(0)).unwrap();
    assert_eq!(ask("/readyz"), ok());
    shared.begin_stopping();
    assert_eq!(ask("/readyz"), not_ready);
    assert_eq!(ask("/healthz"), ok());
}
