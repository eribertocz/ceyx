//! The web door of the server with a handler for every route of this version that another module
//! serves (CON-27, CON-26.7), the limit of the requests of each person (ADM-5.1, ADM-5.6), the
//! key set of `keys.signing` (SGN-11.1), and around it the count of the requests in course
//! (ADM-8.6) and the maximums of the server (PRF-6).

use std::sync::Arc;
use std::sync::atomic::Ordering;

use ceyx_configuration::brand::BrandColor;
use ceyx_configuration::{Configuration, KeyPath, Secrets};
use ceyx_contracts::error::Failure;
use ceyx_http_server::{Handler, HttpMethod, InboundRequest, ReplyFuture, RequestHead};
use ceyx_images::{Logo, clean_logo};
use ceyx_index::snapshot::Readiness as IndexReadiness;
use ceyx_limits::{RequestLimiter, RequestLimits};
use ceyx_web_door::activity::{ActivityHandler, ActivityReaders, Reader, ReaderFuture};
use ceyx_web_door::capabilities::{CapabilitiesHandler, CapabilitiesValues, NeighborVersions};
use ceyx_web_door::cursor::CursorKeys;
use ceyx_web_door::events::EventsHandler;
use ceyx_web_door::health::{HealthHandler, Readiness};
use ceyx_web_door::published::KeySet;
use ceyx_web_door::sign_out::{BackChannelHandler, SignOutHandler};
use ceyx_web_door::viewing::{VIEWING_ROUTES, ViewingRoutes};
use ceyx_web_door::{Brand, DoorLimit, InstallationValues, WebDoor};

use super::handlers::{FeedRoutes, FeedRoutesKind, ServerPorts, valid_session};
use super::library_state::signing_keys;
use super::overload::{answered_within, is_panel_call};
use super::shared::Shared;

use HttpMethod::{Delete, Get, Patch, Post};

/// The most bytes read of a logo file: its limit of 512 KiB and one more, so that a larger
/// file is still refused by Images (ADM-10.2).
const MOST_LOGO_BYTES: u64 = 512 * 1_024 + 1;

/// The routes of the person (CON-19, CON-44).
const PERSON_ROUTES: [(HttpMethod, &str); 4] = [
    (Get, "/api/v1/me"),
    (Patch, "/api/v1/me"),
    (Get, "/api/v1/me/sessions"),
    (Delete, "/api/v1/me/sessions/{session}"),
];

/// The routes of folders, entries, lists and search (CON-62 to CON-66).
const LIBRARY_ROUTES: [(HttpMethod, &str); 9] = [
    (Get, "/api/v1/folders"),
    (Get, "/api/v1/folders/{folder}"),
    (Post, "/api/v1/folders"),
    (Post, "/api/v1/folders/{folder}/acts"),
    (Get, "/api/v1/entries"),
    (Post, "/api/v1/search"),
    (Post, "/api/v1/entries"),
    (Get, "/api/v1/entries/{entry}"),
    (Post, "/api/v1/entries/{entry}/acts"),
];

/// The routes of Administration (CON-67.1), each path one row of the table of routes.
const ADMINISTRATION_ROUTES: [(HttpMethod, &str); 3] = [
    (Get, "/api/v1/admin/…"),
    (Post, "/api/v1/admin/…"),
    (Delete, "/api/v1/admin/…"),
];

/// The routes of sign-in (SGN-3, REL-5.5).
const SIGN_IN_ROUTES: [(HttpMethod, &str); 3] = [
    (Get, "/signin"),
    (Get, "/signin/return"),
    (Get, "/signin/return/{issuer}"),
];

/// The default of `limits.requests_per_minute` and of `limits.program_requests_per_minute`
/// (CFG-7.1, CFG-7.2), for a configuration that does not hold the key.
const DEFAULT_REQUESTS_PER_MINUTE: u32 = 300;

/// The routes of the health checks (ADM-6.1).
const HEALTH_ROUTES: [(HttpMethod, &str); 2] = [(Get, "/healthz"), (Get, "/readyz")];

/// "Ready" of ADM-6.1, from what the server shares. The configuration, the proof of storage and
/// the layout passed before the server served (ADM-7.13). A server that holds too much work is not
/// ready (PRF-6.13, ADM-6.16), nor one whose Accipiter never answered.
pub(super) struct ServerReadiness(pub(super) &'static Shared);

impl Readiness for ServerReadiness {
    fn is_ready(&self) -> bool {
        let shared = self.0;
        let library = &shared.library;
        let index_current = library.start.readiness() == Ok(IndexReadiness::Ready)
            && library.following.behind(shared.clock.monotonic()).is_ok();
        let has_room = !shared.load.is_crowded();
        let is_current = index_current && has_room && !shared.is_stopping();
        is_current && shared.issuers.is_loaded() && shared.viewing.is_reached()
    }
}

/// The web door, counting each request while it is answered (ADM-8.6) and refusing at once what is
/// over the maximums of the server (PRF-6.4).
pub(crate) struct CountedDoor {
    /// The door.
    door: WebDoor,
    /// What the server shares.
    shared: &'static Shared,
}

/// One request in course, or one write that a query of it began, counted while it lives.
pub(super) struct InCourse(&'static Shared);

impl InCourse {
    /// Counts one more request in course.
    pub(super) fn start(shared: &'static Shared) -> Self {
        shared.in_course.fetch_add(1, Ordering::SeqCst);
        Self(shared)
    }
}

impl Drop for InCourse {
    fn drop(&mut self) {
        self.0.in_course.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Handler for CountedDoor {
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_> {
        let in_course = InCourse::start(self.shared);
        let is_call = is_panel_call(&request.route);
        Box::pin(async move {
            let reply = answered_within(&self.shared.load, &self.door, request).await;
            // The answer of a panel call is written while its asks are answered (CON-32.1).
            if is_call {
                reply.holding(in_course)
            } else {
                drop(in_course);
                reply
            }
        })
    }
}

/// The door of `shared` and `configuration`, with every handler of this version.
///
/// # Errors
///
/// `CYX_INTERNAL` when a route has no place in the table or a value of the configuration is
/// missing; the failure of a brand file that can no longer be read.
pub(crate) fn web_door(
    shared: &'static Shared,
    configuration: &Configuration,
) -> Result<CountedDoor, Failure> {
    let ports = Arc::new(ServerPorts(shared));
    let capabilities = capabilities(shared, configuration, Arc::clone(&ports))?;
    let events = EventsHandler::new(
        Arc::clone(&shared.streams),
        Arc::clone(&ports) as _,
        Arc::new(shared.sealed_steps()),
    );
    let health: Arc<dyn Handler> = Arc::new(HealthHandler::new(Arc::new(ServerReadiness(shared))));
    let installation = InstallationValues::read(configuration)?;
    let limit = door_limit(shared, configuration, Arc::clone(&ports))?;
    let viewing: Arc<dyn Handler> = Arc::new(ViewingRoutes::new(
        Arc::clone(shared.viewing.viewing()?) as _,
        Arc::clone(&ports) as _,
    ));
    let door = WebDoor::new(
        shared.library.application.clone(),
        brand(configuration)?,
        &installation,
    )
    .with_bundles(shared.store)
    .with_limit(limit)
    .with_handler(Get, "/api/v1/capabilities", Arc::new(capabilities))?
    .with_handler(Get, "/api/v1/events", Arc::new(events))?
    .with_handler(
        Post,
        "/signout",
        Arc::new(SignOutHandler::new(
            Arc::clone(&ports) as _,
            shared.values.sign_out.clone(),
        )),
    )?
    .with_handler(
        Post,
        "/backchannel-logout",
        Arc::new(BackChannelHandler::new(ports)),
    )?;
    Ok(CountedDoor {
        door: with_feed_routes(door, shared, [&health, &viewing])?,
        shared,
    })
}

/// `door` with the handlers of the routes that borrow the feed of `shared`, `health` for
/// the health checks and `viewing` for the openings.
///
/// # Errors
///
/// `CYX_INTERNAL` when a route has no place in the table.
fn with_feed_routes(
    mut door: WebDoor,
    shared: &'static Shared,
    [health, viewing]: [&Arc<dyn Handler>; 2],
) -> Result<WebDoor, Failure> {
    let lasting: &'static ServerPorts = Box::leak(Box::new(ServerPorts(shared)));
    let routes_of = |kind| -> Arc<dyn Handler> {
        Arc::new(FeedRoutes {
            shared,
            ports: lasting,
            kind,
        })
    };
    for (handler, routes) in [
        (&routes_of(FeedRoutesKind::Person), &PERSON_ROUTES[..]),
        (&routes_of(FeedRoutesKind::SignIn), &SIGN_IN_ROUTES[..]),
        (&routes_of(FeedRoutesKind::Library), &LIBRARY_ROUTES[..]),
        (
            &routes_of(FeedRoutesKind::Administration),
            &ADMINISTRATION_ROUTES[..],
        ),
        (health, &HEALTH_ROUTES[..]),
        (viewing, &VIEWING_ROUTES[..]),
    ] {
        for (method, pattern) in routes {
            door = door.with_handler(*method, pattern, Arc::clone(handler))?;
        }
    }
    Ok(door)
}

impl CountedDoor {
    /// The same door with the handler of `GET /api/v1/activity` (CON-15.15): who reads from the
    /// session, the log from the store, its cursors under the keys of `keys.sessions` of
    /// `secrets` (CON-31.2).
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when `keys.sessions` has no value or one is not of its form, which the
    /// configuration refuses before a server starts (CFG-3.24).
    pub(crate) fn with_activity(self, secrets: &Secrets) -> Result<Self, Failure> {
        let Self { door, shared } = self;
        let readers = Arc::new(ServerPorts(shared));
        let keys = CursorKeys::from_secrets(secrets)?;
        let handler =
            ActivityHandler::new(readers, shared.store, keys, Arc::clone(&shared.clock_port));
        let door = door.with_handler(Get, "/api/v1/activity", Arc::new(handler))?;
        Ok(Self { door, shared })
    }

    /// The same door, publishing the key set of `keys.signing` of `secrets`, in its order
    /// (SGN-11.1, SGN-11.2); an empty set when the configuration names no key.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when an item is not a signing key, which the configuration refuses before
    /// a server starts (CFG-3.23).
    pub(crate) fn with_key_set(self, secrets: &Secrets) -> Result<Self, Failure> {
        let Self { door, shared } = self;
        let keys = signing_keys(secrets)?;
        let door = door.with_key_set(KeySet::new(&keys));
        Ok(Self { door, shared })
    }
}

/// The limit of the requests of each person of `configuration` (ADM-5.1, CFG-7.1, CFG-7.2), the
/// session checked by `ports` and the servers alive of `shared` (ADM-5.3, ADM-5.6).
///
/// # Errors
///
/// `CYX_INTERNAL` when a limit is outside the numbers of its bounds, which the configuration
/// refuses before a server starts (CFG-7.1).
fn door_limit(
    shared: &'static Shared,
    configuration: &Configuration,
    ports: Arc<ServerPorts>,
) -> Result<DoorLimit, Failure> {
    let per_minute = |name: &str| -> Result<u32, Failure> {
        let key = KeyPath::from_parts("limits", name).ok_or_else(Failure::internal)?;
        configuration
            .integer(&key)
            .map_or(Ok(DEFAULT_REQUESTS_PER_MINUTE), |value| {
                u32::try_from(value).map_err(|_| Failure::internal())
            })
    };
    let limits = RequestLimits {
        person: per_minute("requests_per_minute")?,
        program: per_minute("program_requests_per_minute")?,
    };
    Ok(DoorLimit {
        gate: ports,
        limiter: Arc::new(RequestLimiter::new(limits)),
        alive: Arc::clone(&shared.alive),
        clock: Arc::clone(&shared.clock_port),
        metrics: shared.metrics.clone(),
    })
}

impl ActivityReaders for ServerPorts {
    fn reader_of<'request>(&'request self, head: &'request RequestHead) -> ReaderFuture<'request> {
        Box::pin(async move {
            let session = valid_session(self.0, head).await?;
            let record = session.record();
            Ok(Reader::of(
                &record.entry.person,
                record.role,
                record.entry.kind,
            ))
        })
    }
}

/// The handler of `GET /api/v1/capabilities` (CON-12), its role from `ports`.
///
/// # Errors
///
/// `CYX_INTERNAL` when a value of the document is missing.
fn capabilities(
    shared: &'static Shared,
    configuration: &Configuration,
    ports: Arc<ServerPorts>,
) -> Result<CapabilitiesHandler, Failure> {
    let versions = NeighborVersions {
        accipiter: shared.viewing.configured_version().to_owned(),
        unicode: ceyx_text::UNICODE_VERSION.to_owned(),
    };
    Ok(CapabilitiesHandler::new(
        CapabilitiesValues::read(configuration, versions)?,
        Arc::clone(&shared.clock_port),
        ports,
    ))
}

/// The brand of `configuration`, read at start (ADM-10.1): each logo read again and written
/// again by Images, and the color the configuration accepted.
///
/// # Errors
///
/// `CYX_ADM_BRAND_LOGO` when a logo can no longer be read or no longer passes ADM-10.2.
fn brand(configuration: &Configuration) -> Result<Brand, Failure> {
    let logo = |name: &str| -> Result<Option<Logo>, Failure> {
        let key = KeyPath::from_parts("brand", name).ok_or_else(Failure::internal)?;
        let Some(path) = configuration.path(&key) else {
            return Ok(None);
        };
        let bytes = super::files::read_bounded(path, MOST_LOGO_BYTES)
            .ok_or_else(|| Failure::new(ceyx_contracts::error::ErrorCode::ADM_BRAND_LOGO))?;
        clean_logo(&bytes).map(Some)
    };
    let color = KeyPath::from_parts("brand", "color")
        .and_then(|key| configuration.text(&key))
        .and_then(BrandColor::parse);
    let (light, dark) = (logo("logo_light")?, logo("logo_dark")?);
    Ok(Brand::new(light.as_ref(), dark.as_ref(), color))
}
