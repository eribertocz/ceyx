//! The closed table of routes of 0.1.0: the web door (CON-27.1), the public link (CON-27.2),
//! the routes outside `/api` (CON-27.3) and the program door (CON-28), each with the version
//! that brings it (CON-26.7).

use ceyx_contracts::error::Failure;
use ceyx_http_server::{HttpMethod, ReleaseVersion, Route, RouteTable};

use HttpMethod::{Delete, Get, Patch, Post};

/// The version 0.2.0.
const V0_2: ReleaseVersion = ReleaseVersion::new(0, 2, 0);
/// The version 0.3.0.
const V0_3: ReleaseVersion = ReleaseVersion::new(0, 3, 0);
/// The version 0.4.0.
const V0_4: ReleaseVersion = ReleaseVersion::new(0, 4, 0);
/// The version 0.5.0.
const V0_5: ReleaseVersion = ReleaseVersion::new(0, 5, 0);
/// The version 0.7.0.
const V0_7: ReleaseVersion = ReleaseVersion::new(0, 7, 0);
/// The version 0.8.0.
const V0_8: ReleaseVersion = ReleaseVersion::new(0, 8, 0);
/// The version 0.9.0.
const V0_9: ReleaseVersion = ReleaseVersion::new(0, 9, 0);
/// The version 0.10.0.
const V0_10: ReleaseVersion = ReleaseVersion::new(0, 10, 0);
/// The version 0.14.0.
const V0_14: ReleaseVersion = ReleaseVersion::new(0, 14, 0);
/// The version 0.15.0: the program door enters (CON-26.7).
const V0_15: ReleaseVersion = ReleaseVersion::new(0, 15, 0);
/// The version 0.16.0: public links enter (CON-26.7).
const V0_16: ReleaseVersion = ReleaseVersion::new(0, 16, 0);
/// The version 0.17.0.
const V0_17: ReleaseVersion = ReleaseVersion::new(0, 17, 0);

/// The version that serves the entry document on the screen paths (CON-27.3, first row).
const SCREENS_FROM: ReleaseVersion = V0_2;

/// The version from which the routes of the program door are served (CON-26.7).
const PROGRAM_DOOR_FROM: ReleaseVersion = V0_15;

/// One row of the table: a method, the pattern of its paths and its version.
type RouteRow = (HttpMethod, &'static str, ReleaseVersion);

/// The routes of CON-27.1, in its order, each path under `$prefix`.
macro_rules! web_door_routes {
    ($prefix:literal) => {
        [
            (Get, concat!($prefix, "/capabilities"), V0_2),
            (Get, concat!($prefix, "/me"), V0_2),
            (Patch, concat!($prefix, "/me"), V0_2),
            (Get, concat!($prefix, "/me/sessions"), V0_2),
            (Delete, concat!($prefix, "/me/sessions/{session}"), V0_2),
            (Get, concat!($prefix, "/folders"), V0_3),
            (Get, concat!($prefix, "/folders/{folder}"), V0_3),
            (Post, concat!($prefix, "/folders"), V0_3),
            (Post, concat!($prefix, "/folders/{folder}/acts"), V0_3),
            (Get, concat!($prefix, "/entries"), V0_3),
            (Post, concat!($prefix, "/search"), V0_3),
            (Post, concat!($prefix, "/entries"), V0_3),
            (Get, concat!($prefix, "/entries/{entry}"), V0_3),
            (Post, concat!($prefix, "/entries/{entry}/acts"), V0_3),
            (Get, concat!($prefix, "/entries/{entry}/versions"), V0_5),
            (
                Get,
                concat!($prefix, "/entries/{entry}/versions/{version}"),
                V0_5,
            ),
            (Get, concat!($prefix, "/entries/{entry}/draft"), V0_5),
            (Post, concat!($prefix, "/entries/{entry}/edits"), V0_10),
            (Post, concat!($prefix, "/entries/{entry}/images"), V0_10),
            (Post, concat!($prefix, "/entries/{entry}/check"), V0_10),
            (Post, concat!($prefix, "/intents"), V0_15),
            (
                Get,
                concat!(
                    $prefix,
                    "/entries/{entry}/versions/{version}/images/{image}"
                ),
                V0_8,
            ),
            (Get, concat!($prefix, "/entries/{entry}/views"), V0_9),
            (Post, concat!($prefix, "/entries/{entry}/views"), V0_9),
            (Post, concat!($prefix, "/views/{view}/acts"), V0_9),
            (Post, concat!($prefix, "/states"), V0_7),
            (Get, concat!($prefix, "/states/{state}"), V0_7),
            (Post, concat!($prefix, "/opens"), V0_5),
            (Delete, concat!($prefix, "/opens/{open}"), V0_5),
            (Post, concat!($prefix, "/opens/{open}/panels"), V0_5),
            (
                Delete,
                concat!($prefix, "/opens/{open}/calls/{call}/asks/{ask}"),
                V0_5,
            ),
            (Post, concat!($prefix, "/opens/{open}/exports"), V0_8),
            (Get, concat!($prefix, "/exports/{export}"), V0_8),
            (Delete, concat!($prefix, "/exports/{export}"), V0_8),
            (Get, concat!($prefix, "/opens/{open}/receipt"), V0_5),
            (Post, concat!($prefix, "/receipts/verify"), V0_8),
            (Post, concat!($prefix, "/receipts/compare"), V0_8),
            (Get, concat!($prefix, "/events"), V0_2),
            (Get, concat!($prefix, "/model/…"), V0_10),
            (Post, concat!($prefix, "/model/…"), V0_10),
            (Get, concat!($prefix, "/activity"), V0_3),
            (Get, concat!($prefix, "/links"), V0_16),
            (Post, concat!($prefix, "/links"), V0_16),
            (Get, concat!($prefix, "/links/{link}"), V0_16),
            (Post, concat!($prefix, "/links/{link}/acts"), V0_16),
            (Post, concat!($prefix, "/downloads"), V0_8),
            (Get, concat!($prefix, "/maps/{resource}/…"), V0_14),
            (Post, concat!($prefix, "/host/{module}/relay"), V0_17),
            (Post, concat!($prefix, "/host/{module}/mount"), V0_17),
            (Get, concat!($prefix, "/admin/…"), V0_3),
            (Post, concat!($prefix, "/admin/…"), V0_3),
            (Delete, concat!($prefix, "/admin/…"), V0_3),
        ]
    };
}

/// The routes of the web door (CON-27.1).
const WEB_DOOR_ROUTES: [RouteRow; 52] = web_door_routes!("/api/v1");

/// The routes of the program door, before its own version is applied (CON-28, CON-26.7).
const PROGRAM_DOOR_ROUTES: [RouteRow; 52] = web_door_routes!("/program/v1");

/// The routes of a public link, all from 0.16.0 (CON-27.2).
const PUBLIC_LINK_ROUTES: [RouteRow; 14] = [
    (Get, "/api/v1/public/capabilities", V0_16),
    (Post, "/api/v1/public/opens", V0_16),
    (Delete, "/api/v1/public/opens/{open}", V0_16),
    (Post, "/api/v1/public/opens/{open}/panels", V0_16),
    (
        Delete,
        "/api/v1/public/opens/{open}/calls/{call}/asks/{ask}",
        V0_16,
    ),
    (Get, "/api/v1/public/images/{image}", V0_16),
    (Get, "/api/v1/public/maps/{resource}/…", V0_16),
    (Get, "/api/v1/public/opens/{open}/receipt", V0_16),
    (Post, "/api/v1/public/opens/{open}/exports", V0_16),
    (Get, "/api/v1/public/exports/{export}", V0_16),
    (Delete, "/api/v1/public/exports/{export}", V0_16),
    (Post, "/api/v1/public/downloads", V0_16),
    (Post, "/api/v1/public/enter", V0_16),
    (Get, "/api/v1/public/dashboard", V0_16),
];

/// The routes outside `/api` (CON-27.3), besides the screen paths.
const OUTSIDE_API_ROUTES: [RouteRow; 17] = [
    (Get, "/assets/{file}", V0_2),
    (Get, "/public", V0_16),
    (Get, "/signin", V0_2),
    (Get, "/signin/return", V0_2),
    (Get, "/signin/return/{issuer}", V0_4),
    (Post, "/signout", V0_2),
    (Post, "/backchannel-logout", V0_2),
    (Get, "/healthz", V0_2),
    (Get, "/readyz", V0_2),
    (Get, "/installation", V0_2),
    (Get, "/brand/{identity}", V0_2),
    (Get, "/.well-known/oauth-protected-resource", V0_15),
    (Get, "/.well-known/ceyx-keys", V0_3),
    (Get, "/contracts/{version}/…", V0_3),
    (Get, "/tokens/{version}/…", V0_3),
    (Get, "/pieces/{mount}/…", V0_17),
    (Get, "/downloads/{download}", V0_8),
];

/// The closed table of routes (CON-26.5): the web door, the public link, the routes outside
/// `/api`, then the program door, each in the order of its table; the screen paths from
/// 0.2.0.
///
/// # Errors
///
/// `CYX_INTERNAL` when a row is not a route or two rows are the same route; neither happens
/// with these rows, which the tests read.
pub fn route_table() -> Result<RouteTable, Failure> {
    let program_door = PROGRAM_DOOR_ROUTES
        .into_iter()
        .map(|(method, pattern, from)| (method, pattern, from.max(PROGRAM_DOOR_FROM)));
    let routes = WEB_DOOR_ROUTES
        .into_iter()
        .chain(PUBLIC_LINK_ROUTES)
        .chain(OUTSIDE_API_ROUTES)
        .chain(program_door)
        .map(|(method, pattern, from)| Route::new(method, pattern, from))
        .collect::<Result<Vec<_>, _>>()?;
    RouteTable::new(routes, SCREENS_FROM)
}
