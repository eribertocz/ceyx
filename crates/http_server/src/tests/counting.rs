//! How a request is counted in the request metrics of 0.1.0: its door and its route
//! (ADM-6.11).

use super::route;
use crate::exchange::{door_of, unmatched_route};
use crate::{HttpMethod, ReleaseVersion};
use ceyx_telemetry::Door;

#[test]
fn adm_6_11_a_route_is_counted_with_its_method_and_path_as_the_binding_writes_them() {
    let folder = route(
        HttpMethod::Get,
        "/api/v1/folders/{folder}",
        ReleaseVersion::new(0, 3, 0),
    );
    assert_eq!(folder.label(), "GET /api/v1/folders/{folder}");
    for method in [
        "GET", "HEAD", "POST", "PUT", "DELETE", "CONNECT", "OPTIONS", "TRACE", "PATCH",
    ] {
        assert_eq!(unmatched_route(method), method);
    }
    for method in ["get", "BREW", "PROPFIND", ""] {
        assert_eq!(unmatched_route(method), "other");
    }
}

#[test]
fn adm_6_11_the_door_of_a_request() {
    for (path, door) in [
        ("/api/v1/folders", Door::Web),
        ("/", Door::Web),
        ("/signin", Door::Web),
        ("/programs", Door::Web),
        ("/program/v1/folders", Door::Program),
        ("/pieces/a/b.js", Door::Host),
        ("/public", Door::Public),
        ("/api/v1/public/dashboard", Door::Public),
    ] {
        assert_eq!(door_of(path), door, "{path}");
    }
}
