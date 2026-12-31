//! The replies of the routes of the library and of Administration, over the state the server
//! shares (CON-26.7, CON-27.1, CON-67.1).

use ceyx_delivery::CatalogOfPerson;
use ceyx_edits::NoEditYet;
use ceyx_http_server::{Handler, InboundRequest, Reply};
use ceyx_storage::feed::FeedWriter;
use ceyx_web_door::admin::AdminRoutes;
use ceyx_web_door::library::{LibraryRoutes, LibrarySessions};
use tokio::sync::Mutex;

use super::handlers::ServerPorts;
use super::library_events::tell_own_acts;

/// The reply of the routes of the library to `request`, over the feed `feed`.
pub(super) async fn library_reply(
    ports: &'static ServerPorts,
    feed: &'static Mutex<FeedWriter<'static>>,
    request: InboundRequest,
) -> Reply {
    library_reply_for(ports, feed, (ports, ports), request).await
}

/// As [`library_reply`], who asks and their catalog given by `people`.
pub(super) async fn library_reply_for(
    ports: &'static ServerPorts,
    feed: &'static Mutex<FeedWriter<'static>>,
    people: (&'static dyn LibrarySessions, &'static dyn CatalogOfPerson),
    request: InboundRequest,
) -> Reply {
    let shared = ports.0;
    let library = &shared.library;
    let routes = LibraryRoutes {
        writer: &library.writer,
        feed,
        recorder: &shared.recorder,
        forms: &library.forms,
        roles: &shared.grants,
        declared: &library.declared,
        condemned: ports,
        levels: library.settings.levels,
        keep_trash: library.settings.keep_trash,
        index: &library.index,
        freshness: ports,
        slots: &library.slots,
        cursors: &library.cursors,
        metrics: &shared.metrics,
        sessions: people.0,
        catalogs: people.1,
        check: &library.check,
        edits: &NoEditYet,
    };
    let reply = routes.handle(request).await;
    tell_own_acts(shared).await;
    reply
}

/// The reply of the routes of Administration to `request`, over the feed `feed`.
pub(super) async fn admin_reply(
    ports: &'static ServerPorts,
    feed: &'static Mutex<FeedWriter<'static>>,
    request: InboundRequest,
) -> Reply {
    let shared = ports.0;
    let library = &shared.library;
    let routes = AdminRoutes {
        store: shared.store,
        clock: shared.clock,
        randomness: shared.randomness,
        server: shared.server.clone(),
        feed,
        recorder: &shared.recorder,
        sessions: ports,
        library: &library.index,
        freshness: ports,
        forms: &library.forms,
        condemned: ports,
        levels: library.settings.levels,
        keep_trash: library.settings.keep_trash,
        keep_unused: library.settings.keep_unused,
        keep_activity_days: library.settings.turns.keep_activity_days,
        groups: &library.groups,
        cursors: &library.cursors,
        health: ports,
        published_keys: &library.published,
    };
    routes.handle(request).await
}
