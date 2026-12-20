//! The web door of the server with a handler for every route of 0.2.0 that another module
//! serves (CON-27, CON-26.7), and the count of the requests in course around it (ADM-8.6).

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use ceyx_configuration::brand::BrandColor;
use ceyx_configuration::{Configuration, KeyPath, SecretValue, Secrets};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{ActivityRecordPersonIdentity, SessionsSessionKind};
use ceyx_http_server::{Handler, HttpMethod, InboundRequest, ReplyFuture, RequestHead};
use ceyx_images::{Logo, clean_logo};
use ceyx_roles::Role;
use ceyx_web_door::activity::{ActivityHandler, ActivityReaders, Reader, ReaderFuture};
use ceyx_web_door::capabilities::{CapabilitiesHandler, CapabilitiesValues, NeighborVersions};
use ceyx_web_door::cursor::CursorKeys;
use ceyx_web_door::events::EventsHandler;
use ceyx_web_door::health::{HealthHandler, Readiness};
use ceyx_web_door::sign_out::{BackChannelHandler, SignOutHandler};
use ceyx_web_door::{Brand, InstallationValues, WebDoor};

use super::application::application;
use super::handlers::{FeedRoutes, FeedRoutesKind, ServerPorts, valid_session};
use super::shared::Shared;

use HttpMethod::{Delete, Get, Patch, Post};

/// How long after the start of the last complete round the index still answers (STO-5.10).
const BEHIND_AFTER: Duration = Duration::from_secs(10);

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

/// The routes of sign-in (SGN-3).
const SIGN_IN_ROUTES: [(HttpMethod, &str); 2] = [(Get, "/signin"), (Get, "/signin/return")];

/// The routes of the health checks (ADM-6.1).
const HEALTH_ROUTES: [(HttpMethod, &str); 2] = [(Get, "/healthz"), (Get, "/readyz")];

/// "Ready" of ADM-6.1, from what the server shares. The configuration, the proof of storage and
/// the layout passed before the server served (ADM-7.13).
pub(super) struct ServerReadiness(pub(super) &'static Shared);

impl Readiness for ServerReadiness {
    fn is_ready(&self) -> bool {
        let shared = self.0;
        let index_current = shared.last_complete_round().is_some_and(|started| {
            shared
                .clock
                .monotonic()
                .duration_since(started)
                .unwrap_or_default()
                <= BEHIND_AFTER
        });
        index_current && shared.issuer.is_loaded() && !shared.is_stopping()
    }
}

/// The web door, counting each request while it is answered (ADM-8.6).
pub(crate) struct CountedDoor {
    /// The door.
    door: WebDoor,
    /// What the server shares.
    shared: &'static Shared,
}

/// One request in course, counted while it lives.
struct InCourse(&'static Shared);

impl InCourse {
    /// Counts one more request in course.
    fn start(shared: &'static Shared) -> Self {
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
        Box::pin(async move {
            let reply = self.door.handle(request).await;
            drop(in_course);
            reply
        })
    }
}

/// The door of `shared` and `configuration`, with every handler of 0.2.0.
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
    let person: Arc<dyn Handler> = Arc::new(FeedRoutes {
        shared,
        kind: FeedRoutesKind::Person,
    });
    let sign_in: Arc<dyn Handler> = Arc::new(FeedRoutes {
        shared,
        kind: FeedRoutesKind::SignIn,
    });
    let installation = InstallationValues::read(configuration)?;
    let mut door = WebDoor::new(application(), brand(configuration)?, &installation)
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
    for (handler, routes) in [
        (&person, &PERSON_ROUTES[..]),
        (&sign_in, &SIGN_IN_ROUTES[..]),
        (&health, &HEALTH_ROUTES[..]),
    ] {
        for (method, pattern) in routes {
            door = door.with_handler(*method, pattern, Arc::clone(handler))?;
        }
    }
    Ok(CountedDoor { door, shared })
}

impl CountedDoor {
    /// The same door with the handler of `GET /api/v1/activity` (CON-15.15), its cursors
    /// under the keys of `keys.sessions` of `secrets` (CON-31.2).
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when `keys.sessions` has no value or one is not of its form, which the
    /// configuration refuses before a server starts (CFG-3.24).
    pub(crate) fn with_activity(self, secrets: &Secrets) -> Result<Self, Failure> {
        let Self { door, shared } = self;
        let handler = activity(shared, secrets, Arc::new(ServerPorts(shared)))?;
        let door = door.with_handler(Get, "/api/v1/activity", Arc::new(handler))?;
        Ok(Self { door, shared })
    }
}

/// The handler of `GET /api/v1/activity` (CON-15.15): who reads from `ports`, the log from the
/// store, its cursors under the keys of `keys.sessions` (CON-31.2).
///
/// # Errors
///
/// `CYX_INTERNAL` when `keys.sessions` has no value or one is not of its form, which the
/// configuration refuses before a server starts (CFG-3.24).
fn activity(
    shared: &'static Shared,
    secrets: &Secrets,
    ports: Arc<ServerPorts>,
) -> Result<ActivityHandler, Failure> {
    let key = KeyPath::from_parts("keys", "sessions").ok_or_else(Failure::internal)?;
    let values = secrets.list(&key).ok_or_else(Failure::internal)?;
    let bytes: Vec<&[u8]> = values.iter().map(SecretValue::expose).collect();
    Ok(ActivityHandler::new(
        ports,
        shared.store,
        CursorKeys::from_configured(&bytes)?,
        Arc::clone(&shared.clock_port),
    ))
}

impl ActivityReaders for ServerPorts {
    fn reader_of<'request>(&'request self, head: &'request RequestHead) -> ReaderFuture<'request> {
        Box::pin(async move {
            let session = valid_session(self.0, head).await?;
            let record = session.record();
            Ok(Reader {
                person: ActivityRecordPersonIdentity {
                    issuer: record.entry.person.issuer().to_owned(),
                    subject: record.entry.person.subject().to_owned(),
                },
                reads_every_record: record.role == Role::Administrator
                    && record.entry.kind != SessionsSessionKind::Screen,
            })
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
        accipiter: ACCIPITER_VERSION.to_owned(),
        unicode: ceyx_text::UNICODE_VERSION.to_owned(),
    };
    Ok(CapabilitiesHandler::new(
        CapabilitiesValues::read(configuration, versions)?,
        Arc::clone(&shared.clock_port),
        ports,
    ))
}

/// The version of Accipiter that `ceyx.capabilities` states (CON-12.12).
const ACCIPITER_VERSION: &str = "0.0.0";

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
